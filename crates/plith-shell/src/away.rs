//! Hides the island window while a fullscreen app owns the screen and shows it again only once
//! the render thread presented a frame of the new scene: the composition visual still holds the
//! frame drawn before the hide, and showing it would flash that stale picture. The frame comes
//! through the existing shape post (`WM_APP_SHAPE`), whose `ShapeFrame::generation` counts the
//! render thread's painted frames. Also the click-through style the hint uses.

use crate::handles::hwnd_of;
use crate::topmost;
use crate::window::Shell;
use crate::window::state::Inner;
use std::rc::{Rc, Weak};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, KillTimer, SW_HIDE, SW_SHOWNOACTIVATE, SetTimer,
    SetWindowLongPtrW, ShowWindow, WS_EX_TRANSPARENT,
};

#[cfg(test)]
use windows::Win32::UI::WindowsAndMessaging::{
    WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

/// Timer id of the show fallback, owned by the visual window (below the app timer range).
pub(crate) const SHOW_TIMER_ID: usize = 2;

/// How long a show waits for its frame before showing anyway. The render thread paints the
/// first frame of an unsuppressed scene within a frame or two; it paints none when it never saw
/// the hide (away on and off between two of its wakes), and then the visual is already current.
const SHOW_FALLBACK_MS: u32 = 400;

/// Whether the window is on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Away {
    /// On screen; the topmost fight raises it.
    #[default]
    Shown,
    /// Hidden for a fullscreen app.
    Hidden,
    /// Asked back; shown on the first frame newer than `after` (the painted frame count at
    /// the request).
    Showing {
        /// The shape cell's generation when the show was asked for.
        after: u64,
    },
}

/// What the shell does after a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    Nothing,
    /// Hide the window and stop raising it.
    Hide,
    /// Arm the fallback and wait for the frame.
    Wait,
    /// Show the window without activating it and raise it.
    Show,
}

impl Away {
    /// The app asked for `away`; `generation` is the newest painted frame posted so far.
    pub(crate) fn on_request(self, away: bool, generation: u64) -> (Self, Act) {
        match (self, away) {
            (Self::Hidden, true) | (Self::Shown | Self::Showing { .. }, false) => {
                (self, Act::Nothing)
            }
            (_, true) => (Self::Hidden, Act::Hide),
            (Self::Hidden, false) => (Self::Showing { after: generation }, Act::Wait),
        }
    }

    /// A frame with `generation` was posted.
    pub(crate) fn on_frame(self, generation: u64) -> (Self, Act) {
        match self {
            Self::Showing { after } if generation > after => (Self::Shown, Act::Show),
            _ => (self, Act::Nothing),
        }
    }

    /// The fallback fired; `blocked` while the screen is locked or off (the render thread
    /// paints nothing then, and the next frame shows the window).
    pub(crate) fn on_fallback(self, blocked: bool) -> (Self, Act) {
        match self {
            Self::Showing { .. } if !blocked => (Self::Shown, Act::Show),
            _ => (self, Act::Nothing),
        }
    }

    /// Whether the topmost fight may raise the window.
    pub(crate) fn raises(self) -> bool {
        self == Self::Shown
    }
}

/// `ex` (an extended window style) with `WS_EX_TRANSPARENT` set or cleared.
pub(crate) fn with_click_through(ex: isize, on: bool) -> isize {
    let bit = isize::try_from(WS_EX_TRANSPARENT.0).unwrap_or(0);
    if on { ex | bit } else { ex & !bit }
}

/// The painted frame count of the newest posted frame, 0 before the first.
fn posted(inner: &Inner) -> u64 {
    inner.shapes.latest().map_or(0, |frame| frame.generation)
}

fn step(inner: &Inner, f: impl FnOnce(Away) -> (Away, Act)) {
    let (next, act) = f(inner.away.get());
    inner.away.set(next);
    run(inner, act);
}

fn kill_show_timer(inner: &Inner) {
    // SAFETY: the visual window belongs to this thread; failing because no timer runs is fine.
    let _ = unsafe { KillTimer(Some(hwnd_of(inner.visual.get())), SHOW_TIMER_ID) };
}

fn run(inner: &Inner, act: Act) {
    let hwnd = hwnd_of(inner.visual.get());
    match act {
        Act::Nothing => {}
        Act::Hide => {
            kill_show_timer(inner);
            topmost::kill_timer(inner);
            // SAFETY: `hwnd` is the visual window of this thread; hiding only changes its state.
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        }
        Act::Wait => {
            // SAFETY: the visual window belongs to this thread; no callback is used, so the
            // timer arrives as WM_TIMER.
            let _ = unsafe { SetTimer(Some(hwnd), SHOW_TIMER_ID, SHOW_FALLBACK_MS, None) };
        }
        Act::Show => {
            kill_show_timer(inner);
            // SAFETY: `hwnd` is the visual window of this thread; the window is not activated.
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
            topmost::raise(inner);
        }
    }
}

/// Hides the window (`away`) or shows it again after the next frame.
pub(crate) fn set_away(inner: &Inner, away: bool) {
    let generation = posted(inner);
    step(inner, |state| state.on_request(away, generation));
}

/// A drawn shape was posted: a waiting show happens now if the frame is new enough.
pub(crate) fn on_shape(inner: &Inner) {
    let generation = posted(inner);
    step(inner, |state| state.on_frame(generation));
}

/// The show fallback fired.
pub(crate) fn on_timer(inner: &Inner) {
    kill_show_timer(inner);
    let s = inner.suppression.get();
    step(inner, |state| state.on_fallback(s.locked || s.display_off));
}

/// Lets clicks pass through the window (`WS_EX_TRANSPARENT`) or takes them again.
pub(crate) fn set_click_through(inner: &Inner, on: bool) {
    let hwnd = hwnd_of(inner.visual.get());
    // SAFETY: `hwnd` is the visual window of this thread; reading its style reads no memory of
    // ours.
    let ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let next = with_click_through(ex, on);
    if next != ex {
        // SAFETY: same window; only the transparent bit of its extended style changes.
        let _ = unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next) };
    }
}

/// Hides and shows the island window from the app; does nothing once the window is gone.
#[derive(Clone)]
pub struct AwayHandle {
    inner: Weak<Inner>,
}

impl AwayHandle {
    /// See [`Shell::set_away`].
    pub fn set_away(&self, away: bool) {
        if let Some(inner) = self.inner.upgrade() {
            set_away(&inner, away);
        }
    }

    /// See [`Shell::set_click_through`].
    pub fn set_click_through(&self, on: bool) {
        if let Some(inner) = self.inner.upgrade() {
            set_click_through(&inner, on);
        }
    }
}

impl Shell {
    /// Hides the window (`SW_HIDE`, no topmost raise while hidden) or shows it again once the
    /// render thread presented a frame posted after this call. Call it before publishing the
    /// scene that ends the suppression.
    pub fn set_away(&self, away: bool) {
        set_away(&self.inner, away);
    }

    /// Lets clicks pass through the window to the one below, or takes them again.
    pub fn set_click_through(&self, on: bool) {
        set_click_through(&self.inner, on);
    }

    /// A handle the app keeps to hide and show the window.
    #[must_use]
    pub fn away_handle(&self) -> AwayHandle {
        AwayHandle {
            inner: Rc::downgrade(&self.inner),
        }
    }
}

#[cfg(test)]
mod tests;
