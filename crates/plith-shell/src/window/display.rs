//! Display changes: the notch window follows the chosen monitor (the primary when none is
//! chosen, it is gone or the session is remote).
//!
//! `WM_DISPLAYCHANGE` and `WM_DPICHANGED` arrive in bursts (an RDP connect sends several) and
//! can be sent messages, so they only post one `WM_APP_RELAYOUT`. Its handler re-reads the
//! monitor, moves the window, rebuilds the hit region and tells the app, once per real change.

use super::ShellEvent;
use super::place;
use super::state::Inner;
use crate::handles::hwnd_of;
use crate::hit::apply::apply_latest;
use plith_core::display::Display;
use plith_core::layout::SurfaceLayout;
use plith_core::monitor_choice::Resolved;
use plith_monitor::{MonitorInfo, is_remote_session, monitor_for};
use std::rc::Weak;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Posted to the notch window once per burst of display messages.
pub(crate) const WM_APP_RELAYOUT: u32 = WM_APP + 4;

/// The display the notch is laid out for on `monitor`.
#[must_use]
pub(crate) fn display_for(monitor: MonitorInfo, remote: bool) -> Display {
    Display {
        layout: SurfaceLayout::new(monitor.rect, monitor.scale),
        monitor: monitor.handle,
        monitor_rect: monitor.rect,
        hz: monitor.hz,
        remote,
    }
}

/// The display for `monitor`, or `None` when it equals `current`.
#[must_use]
pub(crate) fn next_display(
    current: Display,
    monitor: MonitorInfo,
    remote: bool,
) -> Option<Display> {
    let next = display_for(monitor, remote);
    (next != current).then_some(next)
}

/// Runs `post` unless a relayout is already queued.
pub(crate) fn request(inner: &Inner, post: impl FnOnce() -> bool) {
    let _ = inner.relayout.post_with(post);
}

/// `WM_DISPLAYCHANGE` or `WM_DPICHANGED` on the notch window: queue one relayout.
pub(crate) fn on_message(inner: &Inner, hwnd: HWND) {
    request(inner, || {
        // SAFETY: posting to a live window of this thread dereferences nothing.
        unsafe { PostMessageW(Some(hwnd), WM_APP_RELAYOUT, WPARAM(0), LPARAM(0)) }.is_ok()
    });
}

/// `WM_APP_RELAYOUT`: lays the notch out for the chosen monitor as it is now.
pub(crate) fn on_relayout(inner: &Inner) {
    // Cloned: the event handlers below may store a new choice.
    let choice = inner.monitor_choice.borrow().clone();
    let (monitor, resolved) = monitor_for(&choice);
    relayout_to(inner, monitor, is_remote_session());
    note_resolved(inner, resolved);
}

/// Emits `DisplayResolved` when `resolved` differs from the last one.
pub(crate) fn note_resolved(inner: &Inner, resolved: Resolved) {
    if inner.resolved.replace(Some(resolved)) != Some(resolved) {
        inner.emit(ShellEvent::DisplayResolved(resolved));
    }
}

/// Stores `path` (empty for the primary) as the choice and queues one relayout. The next
/// resolve is always reported.
pub(crate) fn choose(inner: &Inner, path: String) {
    *inner.monitor_choice.borrow_mut() = path;
    inner.resolved.set(None);
    let visual = inner.visual.get();
    if visual != 0 {
        on_message(inner, hwnd_of(visual));
    }
}

/// Moves the notch to another monitor from the UI thread, once the [`crate::Shell`] handle is
/// out of reach. Does nothing after the shell is gone.
#[derive(Clone)]
pub struct DisplayChooser {
    pub(crate) inner: Weak<Inner>,
}

impl DisplayChooser {
    /// Chooses the monitor with device path `path` (empty for the primary).
    pub fn choose(&self, path: String) {
        if let Some(inner) = self.inner.upgrade() {
            choose(&inner, path);
        }
    }
}

/// Moves the window to the display for `monitor`, rebuilds the hit region and emits
/// `DisplayChanged`; nothing when the display is unchanged.
pub(crate) fn relayout_to(inner: &Inner, monitor: MonitorInfo, remote: bool) {
    inner.relayout.clear();
    let Some(next) = next_display(inner.display.get(), monitor, remote) else {
        return;
    };
    inner.display.set(next);
    let visual = inner.visual.get();
    if visual != 0 {
        // A failed move leaves the window where it was; the next display change retries.
        let _ = place(hwnd_of(visual), next.layout.surface);
    }
    // The cached shape was applied at the old scale and position.
    inner.applied.set(None);
    apply_latest(inner);
    inner.emit(ShellEvent::DisplayChanged(next));
}

/// A local 60 Hz display for `layout`, for tests that build an `Inner` without a monitor.
#[cfg(test)]
pub(crate) fn test_display(layout: SurfaceLayout) -> Display {
    Display {
        layout,
        monitor: 0,
        monitor_rect: layout.surface,
        hz: 60.0,
        remote: false,
    }
}

#[cfg(test)]
mod tests;
