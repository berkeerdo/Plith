//! Whether the foreground window covers its whole monitor. `ABN_FULLSCREENAPP` is a
//! monitor-wide flag, not a statement about the foreground window; this says whether the
//! window in front is the thing that is fullscreen. It also seeds the flag at start, because
//! the flag reports only changes.

use super::class_of;
use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, GetWindowThreadProcessId, IsZoomed};

/// Classes of the desktop and the taskbar: they cover a monitor but are no fullscreen app.
const SHELL_CLASSES: [&str; 3] = ["Progman", "WorkerW", "Shell_TrayWnd"];

/// Whether `outer` contains `inner` (edges may touch).
fn contains(outer: RECT, inner: RECT) -> bool {
    outer.left <= inner.left
        && outer.top <= inner.top
        && outer.right >= inner.right
        && outer.bottom >= inner.bottom
}

/// Whether a window with visible bounds `window` and class `class` covers `monitor`. The
/// bounds may be larger than the monitor (a borderless game that keeps its resize border
/// overhangs by a few pixels); containing it is enough. An ordinary maximized window (`zoomed`)
/// never counts: it is not fullscreen, whatever its bounds. The desktop, the taskbar and Plith
/// itself (`ours`) never count; an empty monitor rect never matches.
#[must_use]
pub(crate) fn covers_its_monitor(
    window: RECT,
    monitor: RECT,
    class: &str,
    ours: bool,
    zoomed: bool,
) -> bool {
    !ours
        && !zoomed
        && !SHELL_CLASSES.contains(&class)
        && monitor.right > monitor.left
        && monitor.bottom > monitor.top
        && contains(window, monitor)
}

/// The cover answer for the classifier: a measurement that could not be made is unsure, and
/// unsure counts as covering so a flag over an unreadable window stays other fullscreen.
#[must_use]
pub(crate) fn covers_or_unsure(measured: Option<bool>) -> bool {
    measured.unwrap_or(true)
}

/// The bounds the user sees: the DWM frame bounds, or the window rect when DWM fails.
fn visible_bounds(hwnd: HWND) -> Option<RECT> {
    let mut bounds = RECT::default();
    // SAFETY: `bounds` is a writable RECT and the size passed is its size.
    let dwm = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut bounds).cast::<c_void>(),
            u32::try_from(size_of::<RECT>()).unwrap_or(0),
        )
    };
    if dwm.is_ok() {
        return Some(bounds);
    }
    // SAFETY: `bounds` is writable; a stale handle fails the call.
    unsafe { GetWindowRect(hwnd, &raw mut bounds) }
        .is_ok()
        .then_some(bounds)
}

/// Whether `hwnd` covers its monitor now; `None` when a measurement failed (a stale handle).
pub(crate) fn covers_now(hwnd: HWND) -> Option<bool> {
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0_u32;
    // SAFETY: `pid` is writable; a stale handle only leaves it 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    // SAFETY: the call has no arguments.
    let ours = pid == unsafe { GetCurrentProcessId() };
    let window = visible_bounds(hwnd)?;
    // SAFETY: any handle value is accepted; a stale one gives no monitor.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL) };
    if monitor.is_invalid() {
        return None;
    }
    let mut info = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap_or(0),
        ..MONITORINFO::default()
    };
    // SAFETY: `info` is a writable MONITORINFO with its size set; the monitor handle is live.
    if !unsafe { GetMonitorInfoW(monitor, &raw mut info) }.as_bool() {
        return None;
    }
    // SAFETY: any handle value is accepted.
    let zoomed = unsafe { IsZoomed(hwnd) }.as_bool();
    Some(covers_its_monitor(
        window,
        info.rcMonitor,
        &class_of(hwnd),
        ours,
        zoomed,
    ))
}
