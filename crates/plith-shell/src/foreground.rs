//! The raw foreground facts the app classifies: who is in front, on which monitor, and what
//! `SHQueryUserNotificationState` says. Nothing here decides; `plith_core::situation` does.

use crate::handles::hwnd_of;
use crate::window::Shell;
use crate::window::state::Inner;
use plith_core::situation::Quns;
use std::rc::{Rc, Weak};
use std::time::Instant;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Graphics::Gdi::{
    MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MonitorFromWindow,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId,
};
use windows::core::PWSTR;

/// Classes of the desktop windows `explorer.exe` owns; the desktop in front is no game.
const DESKTOP_CLASSES: [&str; 2] = ["Progman", "WorkerW"];
/// Longest image path read.
const PATH_MAX: usize = 32_768;
/// Stack buffer tried first; almost every image path fits.
const SMALL_PATH: usize = 1024;

/// What the shell measured about the foreground window.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForegroundFacts {
    /// The process image base name, lower case; `None` for Plith itself, the desktop or an
    /// unreadable process.
    pub exe: Option<String>,
    /// The app user model id behind a window that covers its monitor, when it has one; not
    /// read for any other window.
    pub aumid: Option<String>,
    /// The foreground window is on the island's monitor.
    pub same_monitor: bool,
    /// The foreground window itself covers its monitor (not the desktop, the taskbar or Plith).
    /// The monitor-wide fullscreen signals say something is fullscreen somewhere, not that this
    /// window is it.
    pub covers: bool,
    /// The notification state of the user.
    pub quns: Quns,
    /// Microseconds the shell spent measuring these facts.
    pub report_us: u32,
}

/// The lower-case file name of `path` (either slash), or `None` when there is none.
pub(crate) fn base_name_from_full_path(path: &str) -> Option<String> {
    let name = path.rsplit(['\\', '/']).next()?.trim();
    (!name.is_empty()).then(|| name.to_lowercase())
}

/// The full image path of `process` written into `buffer`, or `None` when it does not fit.
fn query_image(process: HANDLE, buffer: &mut [u16]) -> Option<String> {
    let mut len = u32::try_from(buffer.len()).unwrap_or(0);
    // SAFETY: the buffer and `len` match; the handle is live for the call.
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &raw mut len,
        )
    }
    .ok()?;
    Some(String::from_utf16_lossy(
        &buffer[..usize::try_from(len).unwrap_or(0)],
    ))
}

/// The image base name (lower case) of process `pid`, or `None` when it cannot be opened.
#[must_use]
pub(crate) fn exe_name(pid: u32) -> Option<String> {
    // SAFETY: a plain id and access mask; the handle is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut small = [0_u16; SMALL_PATH];
    // A long path (insufficient buffer) is retried once with the large heap buffer.
    let path = query_image(process, &mut small).or_else(|| {
        let mut large = vec![0_u16; PATH_MAX];
        query_image(process, &mut large)
    });
    // SAFETY: the handle came from OpenProcess above and is closed once.
    let _ = unsafe { CloseHandle(process) };
    base_name_from_full_path(&path?)
}

/// The notification state of the user right now. A failed query is [`Quns::Failed`].
#[must_use]
pub fn quns_now() -> Quns {
    // SAFETY: the call has no arguments and returns the state by value.
    let Ok(state) = (unsafe { SHQueryUserNotificationState() }) else {
        return Quns::Failed;
    };
    match state {
        s if s == QUNS_RUNNING_D3D_FULL_SCREEN => Quns::D3dFullscreen,
        s if s == QUNS_BUSY => Quns::Busy,
        s if s == QUNS_PRESENTATION_MODE => Quns::Presentation,
        _ => Quns::Clear,
    }
}

pub(crate) fn class_of(hwnd: HWND) -> String {
    let mut buffer = [0_u16; 256];
    // SAFETY: the buffer is writable and its length comes from the slice.
    let len = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..usize::try_from(len).unwrap_or(0)])
}

/// The exe of the process owning `hwnd`; `None` for our own process, the desktop or a failure.
fn exe_of_window(hwnd: HWND) -> Option<String> {
    let mut pid = 0_u32;
    // SAFETY: `pid` is writable; a stale handle only leaves it 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    // SAFETY: the call has no arguments.
    if pid == 0 || pid == unsafe { GetCurrentProcessId() } {
        return None;
    }
    let exe = exe_name(pid)?;
    if exe == "explorer.exe" && DESKTOP_CLASSES.contains(&class_of(hwnd).as_str()) {
        return None;
    }
    Some(exe)
}

/// Whether the foreground counts as on the island's monitor. Only a window whose monitor is
/// positively another one is elsewhere; an unknown monitor (no window, a stale handle) is
/// unsure, and unsure stays on the island's monitor so the classifier's unsure rule applies.
pub(crate) fn on_island_monitor(monitor_known: bool, same: bool) -> bool {
    !monitor_known || same
}

/// The facts when there is no foreground window to measure: unsure, so on the island's monitor
/// and covering. Under the fullscreen flag that stays other fullscreen instead of flashing the
/// island.
pub(crate) fn unsure_facts(quns: Quns) -> ForegroundFacts {
    ForegroundFacts {
        same_monitor: on_island_monitor(false, false),
        covers: cover::covers_or_unsure(None),
        quns,
        ..ForegroundFacts::default()
    }
}

/// The facts for `foreground` as seen from the island window.
pub(crate) fn facts_for(inner: &Inner, foreground: HWND) -> ForegroundFacts {
    let started = Instant::now();
    let quns = quns_now();
    let mut facts = unsure_facts(quns);
    if !foreground.0.is_null() {
        // SAFETY: both calls accept any handle value; a stale one gives no monitor.
        let (theirs, ours) = unsafe {
            (
                MonitorFromWindow(foreground, MONITOR_DEFAULTTONULL),
                MonitorFromWindow(hwnd_of(inner.visual.get()), MONITOR_DEFAULTTONEAREST),
            )
        };
        facts.exe = exe_of_window(foreground);
        facts.same_monitor = on_island_monitor(!theirs.is_invalid(), theirs == ours);
        // A window that cannot be measured is unsure too, and unsure covers.
        facts.covers = cover::covers_or_unsure(cover::covers_now(foreground));
        if facts.covers && facts.exe.is_some() {
            facts.aumid = identity::aumid_of_window(foreground);
        }
    }
    facts.report_us = u32::try_from(started.elapsed().as_micros()).unwrap_or(u32::MAX);
    facts
}

/// Measures the foreground now and emits it as [`crate::ShellEvent::Foreground`].
pub(crate) fn report(inner: &Inner, foreground: HWND) {
    inner.emit(crate::ShellEvent::Foreground(facts_for(inner, foreground)));
}

/// Measures the foreground from the app; reads nothing once the window is gone.
#[derive(Clone)]
pub struct ForegroundHandle {
    inner: Weak<Inner>,
}

impl ForegroundHandle {
    /// Measures the foreground window now; the default facts (no app) once the window is gone.
    #[must_use]
    pub fn now(&self) -> ForegroundFacts {
        self.inner
            .upgrade()
            .map_or_else(ForegroundFacts::default, |inner| {
                // SAFETY: the call has no arguments.
                facts_for(&inner, unsafe { GetForegroundWindow() })
            })
    }

    /// Whether the foreground window covers its whole monitor now (not the desktop, the
    /// taskbar or Plith): the fullscreen flag at start. `false` when unsure, so a start over a
    /// window that cannot be read never hides the island on a guess.
    #[must_use]
    pub fn covers_its_monitor(&self) -> bool {
        // SAFETY: the call has no arguments.
        let foreground = unsafe { GetForegroundWindow() };
        self.inner.upgrade().is_some() && cover::covers_now(foreground).unwrap_or(false)
    }
}

impl Shell {
    /// A handle the app keeps to measure the foreground at start and when a hotkey fires.
    #[must_use]
    pub fn foreground_handle(&self) -> ForegroundHandle {
        ForegroundHandle {
            inner: Rc::downgrade(&self.inner),
        }
    }
}

mod cover;
mod identity;

#[cfg(test)]
mod tests;
