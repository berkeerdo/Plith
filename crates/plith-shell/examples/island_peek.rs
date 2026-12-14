//! Dev reader for the island state: polls the current user's mapping every 50 ms and prints a
//! line whenever the sequence number moved. It never waits on the change event (another
//! reader would steal the bar's wakeups). `--probe` reads the probe mapping that demo, idle-check
//! and fixture runs publish to. Runs until Ctrl+C.

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::sleep;
use std::time::Duration;

use plith_core::island_state::wire::SEQ;
use plith_core::island_state::{self, BYTES, IslandState, Read, WORDS};
use plith_ipc::security::current_user_sid;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Memory::{FILE_MAP_READ, MapViewOfFile, OpenFileMappingW};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    WaitForSingleObject,
};
use windows::core::PCWSTR;

const POLL: Duration = Duration::from_millis(50);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn describe(s: &IslandState) -> String {
    let theme = String::from_utf8_lossy(&s.theme_id);
    format!(
        "phase={:?} situation={:?} pid={} hwnd={:#x} monitor={:#x} create_time={} monitor_rect={:?} rest_rect={:?} theme={} accent_wanted={} flow_collapsed={}",
        s.phase,
        s.situation,
        s.pid,
        s.hwnd,
        s.monitor,
        s.create_time,
        s.monitor_rect,
        s.rest_rect,
        theme.trim_end_matches('\0'),
        hex(s.accent_wanted.0),
        hex(s.flow_collapsed.0),
    )
}

/// Opens the publisher process for waiting and returns its handle when its creation time
/// still matches the published one (so a reused pid is not mistaken for it).
fn open_publisher(s: &IslandState) -> Option<HANDLE> {
    // SAFETY: plain access flags and a pid; the handle is closed by the caller.
    let handle = unsafe {
        OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            s.pid,
        )
    }
    .ok()?;
    let (mut created, mut a, mut b, mut c) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: `handle` is valid and all out pointers live for the call.
    let times =
        unsafe { GetProcessTimes(handle, &raw mut created, &raw mut a, &raw mut b, &raw mut c) };
    let create_time = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
    if times.is_ok() && create_time == s.create_time {
        Some(handle)
    } else {
        // SAFETY: closes the handle opened above, once.
        unsafe {
            let _ = CloseHandle(handle);
        }
        None
    }
}

fn main() {
    let sid = current_user_sid().expect("current user sid");
    let probe = std::env::args().any(|a| a == "--probe");
    let name = wide(&if probe {
        island_state::probe_mapping_name(&sid)
    } else {
        island_state::mapping_name(&sid)
    });
    // SAFETY: `name` is NUL-terminated and outlives the call.
    let mapping = unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())) }
        .expect("the mapping is not there: is Plith running?");
    // SAFETY: the handle is a valid mapping handle of at least `BYTES` bytes.
    let view = unsafe { MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, BYTES) };
    assert!(!view.Value.is_null(), "MapViewOfFile failed");
    // SAFETY: the view is page aligned, `BYTES` long and mapped for the life of the process.
    let words: &[AtomicU32; WORDS] = unsafe { &*view.Value.cast::<[AtomicU32; WORDS]>() };

    let mut last_seq = u32::MAX;
    let mut publisher: Option<(u32, HANDLE)> = None;
    let mut reported_exit = false;
    loop {
        let seq = words[SEQ].load(Ordering::Acquire);
        if seq != last_seq {
            let read = island_state::read(words);
            // A successful read returns an even seq. An odd value now means a write started
            // since, so retry on the next poll instead of labelling the line with it.
            let seq = words[SEQ].load(Ordering::Acquire);
            if matches!(read, Read::State(_)) && seq % 2 == 1 {
                sleep(POLL);
                continue;
            }
            last_seq = seq;
            match read {
                Read::State(s) => {
                    println!("seq={seq} {}", describe(&s));
                    if let Some((_, old)) = publisher.take() {
                        // SAFETY: closes the handle opened by `open_publisher`, once.
                        unsafe {
                            let _ = CloseHandle(old);
                        }
                    }
                    publisher = open_publisher(&s).map(|h| (s.pid, h));
                    reported_exit = false;
                }
                Read::Busy => println!("seq={seq} busy"),
                Read::OtherLayout(n) => println!("seq={seq} other layout {n}"),
                Read::Empty => println!("seq={seq} empty"),
            }
        }
        if let Some((pid, handle)) = publisher
            && !reported_exit
            // SAFETY: `handle` is a valid process handle with SYNCHRONIZE access.
            && unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0
        {
            println!("exited pid={pid}");
            reported_exit = true;
        }
        sleep(POLL);
    }
}
