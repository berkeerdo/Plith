use std::sync::atomic::{AtomicU32, Ordering};

use plith_core::island_state::{self, BYTES, IslandState, Phase, Read, SituationCode, WORDS};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
};
use windows::Win32::System::Threading::{
    OpenEventW, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject,
};
use windows::core::PCWSTR;

use super::IslandPublisher;
use crate::process::creation_time;

fn names(test: &str) -> (String, String) {
    let base = format!("Plith.Test.{test}.{}", std::process::id());
    let event = format!("{base}.Changed");
    (base, event)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn sample() -> IslandState {
    IslandState {
        pid: 4242,
        phase: Phase::Expanded,
        situation: SituationCode::Game,
        create_time: 99,
        hwnd: 0x1234,
        monitor_rect: [0, 0, 2560, 1440],
        rest_rect: [1000, 0, 1560, 40],
        ..IslandState::default()
    }
}

/// A second, read-only view of the mapping, as a reader process would open it.
struct Reader {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
}

impl Reader {
    fn open(name: &str) -> Self {
        let w = wide(name);
        // SAFETY: `w` is NUL-terminated and outlives the call.
        let handle = unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(w.as_ptr())) }
            .expect("open mapping");
        // SAFETY: the handle is a valid mapping handle of at least `BYTES` bytes.
        let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, BYTES) };
        assert!(!view.Value.is_null());
        Self { handle, view }
    }

    fn words(&self) -> &[AtomicU32; WORDS] {
        // SAFETY: the view is page aligned, `BYTES` long and lives as long as `self`.
        unsafe { &*self.view.Value.cast::<[AtomicU32; WORDS]>() }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: the view and the handle were created in `open` and are released once.
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

#[test]
fn write_then_read_back() {
    let (m, e) = names("write_then_read_back");
    let publisher = IslandPublisher::create_named(&m, &e).expect("create");
    publisher.write(&sample());
    let reader = Reader::open(&m);
    assert_eq!(island_state::read(reader.words()), Read::State(sample()));
}

#[test]
fn write_signals_the_event() {
    let (m, e) = names("write_signals_the_event");
    let publisher = IslandPublisher::create_named(&m, &e).expect("create");
    publisher.write(&sample());
    let w = wide(&e);
    // SAFETY: `w` is NUL-terminated and outlives the call.
    let event = unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, PCWSTR(w.as_ptr())) }
        .expect("open");
    // SAFETY: `event` is a valid handle opened above.
    let waited = unsafe { WaitForSingleObject(event, 0) };
    // SAFETY: closes the handle opened above, once.
    unsafe {
        let _ = CloseHandle(event);
    }
    assert_eq!(waited, WAIT_OBJECT_0);
}

#[test]
fn adopts_existing_mapping() {
    let (m, e) = names("adopts_existing_mapping");
    let first = IslandPublisher::create_named(&m, &e).expect("create");
    first
        .words()
        .get(1)
        .expect("seq word")
        .store(7, Ordering::Relaxed);
    let second = IslandPublisher::create_named(&m, &e).expect("adopt");
    second.write(&sample());
    let reader = Reader::open(&m);
    assert_eq!(reader.words()[1].load(Ordering::Relaxed), 10);
    drop(first);
}

#[test]
fn creation_time_is_nonzero_and_stable() {
    let a = creation_time();
    assert_ne!(a, 0);
    assert_eq!(a, creation_time());
}
