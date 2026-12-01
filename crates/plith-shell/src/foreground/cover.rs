//! Whether the foreground window covers its whole monitor. `ABN_FULLSCREENAPP` reports only
//! changes, so a run started over a borderless game would otherwise stay on top of it until
//! the next flip; this seeds the fullscreen flag at start.

use super::class_of;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, GetWindowThreadProcessId};

/// Classes of the desktop and the taskbar: they cover a monitor but are no fullscreen app.
const SHELL_CLASSES: [&str; 3] = ["Progman", "WorkerW", "Shell_TrayWnd"];

/// Whether a window with rect `window` and class `class` covers `monitor` exactly. The desktop,
/// the taskbar and Plith itself (`ours`) never count; an empty monitor rect never matches. A
/// maximized ordinary window is larger than its monitor by its frame, so it does not match.
#[must_use]
pub(crate) fn covers_its_monitor(window: RECT, monitor: RECT, class: &str, ours: bool) -> bool {
    !ours
        && !SHELL_CLASSES.contains(&class)
        && monitor.right > monitor.left
        && monitor.bottom > monitor.top
        && window == monitor
}

/// Whether `hwnd` covers its monitor now. Any failed measurement says no: the island then
/// stays as it was before this seed existed, never hidden by a guess.
pub(crate) fn covers_now(hwnd: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    let mut pid = 0_u32;
    // SAFETY: `pid` is writable; a stale handle only leaves it 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    // SAFETY: the call has no arguments.
    let ours = pid == unsafe { GetCurrentProcessId() };
    let mut window = RECT::default();
    // SAFETY: `window` is writable; a stale handle fails the call.
    if unsafe { GetWindowRect(hwnd, &raw mut window) }.is_err() {
        return false;
    }
    // SAFETY: any handle value is accepted; a stale one gives no monitor.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL) };
    if monitor.is_invalid() {
        return false;
    }
    let mut info = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(0),
        ..MONITORINFO::default()
    };
    // SAFETY: `info` is a writable MONITORINFO with its size set; the monitor handle is live.
    if !unsafe { GetMonitorInfoW(monitor, &raw mut info) }.as_bool() {
        return false;
    }
    covers_its_monitor(window, info.rcMonitor, &class_of(hwnd), ours)
}
