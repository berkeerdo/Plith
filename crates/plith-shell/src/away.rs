//! Hides the island window while a fullscreen app owns the screen and shows it again only once
//! the render thread presented a frame of the new scene: the composition visual still holds the
//! frame drawn before the hide, and showing it would flash that stale picture. The frame comes
//! through the existing shape post (`WM_APP_SHAPE`), whose `ShapeFrame::generation` counts the
//! render thread's painted frames. Also the click-through style the hint uses.

use crate::handles::hwnd_of;
use crate::topmost;
use crate::window::state::Inner;
use crate::window::{Shell, ShellEvent};
use std::rc::{Rc, Weak};
use windows::Win32::Foundation::COLORREF;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, KillTimer, LWA_ALPHA, SW_HIDE, SW_SHOWNOACTIVATE,
    SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, ShowWindow, WS_EX_LAYERED,
    WS_EX_TRANSPARENT,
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
        /// When the show was asked for, in milliseconds of the shell's clock.
        at_ms: u64,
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
    Show {
        /// The frame that showed it; `None` for the fallback.
        frame: Option<u64>,
        /// Milliseconds since the show was asked for.
        ms: u64,
    },
}

impl Away {
    /// The app asked for `away` at `now_ms`; `generation` is the newest painted frame posted so
    /// far.
    pub(crate) fn on_request(self, away: bool, generation: u64, now_ms: u64) -> (Self, Act) {
        match (self, away) {
            (Self::Hidden, true) | (Self::Shown | Self::Showing { .. }, false) => {
                (self, Act::Nothing)
            }
            (_, true) => (Self::Hidden, Act::Hide),
            (Self::Hidden, false) => (
                Self::Showing {
                    after: generation,
                    at_ms: now_ms,
                },
                Act::Wait,
            ),
        }
    }

    /// A frame with `generation` was posted at `now_ms`.
    pub(crate) fn on_frame(self, generation: u64, now_ms: u64) -> (Self, Act) {
        match self {
            Self::Showing { after, at_ms } if generation > after => (
                Self::Shown,
                Act::Show {
                    frame: Some(generation),
                    ms: now_ms.saturating_sub(at_ms),
                },
            ),
            _ => (self, Act::Nothing),
        }
    }

    /// The fallback fired at `now_ms`; `blocked` while the screen is locked or off (the render
    /// thread paints nothing then, and the next frame shows the window).
    pub(crate) fn on_fallback(self, blocked: bool, now_ms: u64) -> (Self, Act) {
        match self {
            Self::Showing { at_ms, .. } if !blocked => (
                Self::Shown,
                Act::Show {
                    frame: None,
                    ms: now_ms.saturating_sub(at_ms),
                },
            ),
            _ => (self, Act::Nothing),
        }
    }

    /// Whether the topmost fight may raise the window.
    pub(crate) fn raises(self) -> bool {
        self == Self::Shown
    }
}

/// Whether the hint's click-through also makes the window layered. A top-level window is
/// skipped by mouse hit testing only when it is `WS_EX_LAYERED | WS_EX_TRANSPARENT`;
/// `WS_EX_TRANSPARENT` alone still takes the click. The DirectComposition docs allow a layered
/// target window but say nothing about one that is also `WS_EX_NOREDIRECTIONBITMAP`: if the
/// console shows the hint vanishing while it is up, switch this off.
pub const CLICK_THROUGH_LAYERED: bool = true;

/// `ex` (an extended window style) with the click-through bits set or cleared:
/// `WS_EX_TRANSPARENT`, plus `WS_EX_LAYERED` when `layered`.
pub(crate) fn with_click_through(ex: isize, on: bool, layered: bool) -> isize {
    let mut bits = WS_EX_TRANSPARENT.0;
    if layered {
        bits |= WS_EX_LAYERED.0;
    }
    let bits = isize::try_from(bits).unwrap_or(0);
    if on { ex | bits } else { ex & !bits }
}

/// The painted frame count of the newest posted frame, 0 before the first.
fn posted(inner: &Inner) -> u64 {
    inner.shapes.latest().map_or(0, |frame| frame.generation)
}

fn step(inner: &Inner, f: impl FnOnce(Away) -> (Away, Act)) {
    let (next, act) = f(inner.away.get());
    inner.away.set(next);
    run(inner, act);
    topmost::guard::sync(inner);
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
        Act::Show { frame, ms } => {
            kill_show_timer(inner);
            // SAFETY: `hwnd` is the visual window of this thread; the window is not activated.
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
            topmost::raise(inner);
            inner.emit(ShellEvent::AwayShown { frame, ms });
        }
    }
}

/// Milliseconds of the shell's monotonic clock.
fn now_ms(inner: &Inner) -> u64 {
    u64::try_from(inner.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Hides the window (`away`) or shows it again after the next frame.
pub(crate) fn set_away(inner: &Inner, away: bool) {
    let (generation, now) = (posted(inner), now_ms(inner));
    step(inner, |state| state.on_request(away, generation, now));
}

/// A drawn shape was posted: a waiting show happens now if the frame is new enough.
pub(crate) fn on_shape(inner: &Inner) {
    let (generation, now) = (posted(inner), now_ms(inner));
    step(inner, |state| state.on_frame(generation, now));
}

/// The show fallback fired.
pub(crate) fn on_timer(inner: &Inner) {
    kill_show_timer(inner);
    let s = inner.suppression.get();
    let now = now_ms(inner);
    step(inner, |state| {
        state.on_fallback(s.locked || s.display_off, now)
    });
}

/// Lets clicks pass through the window (`WS_EX_TRANSPARENT`, layered when
/// [`CLICK_THROUGH_LAYERED`]) or takes them again.
pub(crate) fn set_click_through(inner: &Inner, on: bool) {
    let hwnd = hwnd_of(inner.visual.get());
    // SAFETY: `hwnd` is the visual window of this thread; reading its style reads no memory of
    // ours.
    let ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let next = with_click_through(ex, on, CLICK_THROUGH_LAYERED);
    if next == ex {
        return;
    }
    // SAFETY: same window; only the click-through bits of its extended style change.
    let _ = unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next) };
    if on && CLICK_THROUGH_LAYERED {
        // A window that just became layered shows nothing until a layered call ran; full
        // opacity keeps the composition content as it was.
        // SAFETY: same window, now layered; the call reads only its arguments.
        let _ = unsafe { SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA) };
    }
}

/// Hides and shows the island window from the app; does nothing once the window is gone.
#[derive(Clone)]
pub struct AwayHandle {
    inner: Weak<Inner>,
}

impl AwayHandle {
    /// Hides the window (`SW_HIDE`, no topmost raise while hidden) or shows it again once the
    /// render thread presented a frame posted after this call. Call it before publishing the
    /// scene that ends the suppression.
    pub fn set_away(&self, away: bool) {
        if let Some(inner) = self.inner.upgrade() {
            set_away(&inner, away);
        }
    }

    /// Starts (`true`) or stops the pointer sampler, which reports `ShellEvent::Pointer`.
    /// Returns `false` when the timer could not start; a later call retries.
    #[must_use]
    pub fn set_sampling(&self, on: bool) -> bool {
        self.inner
            .upgrade()
            .is_none_or(|inner| crate::sampler::set_sampling(&inner, on))
    }

    /// Lets clicks pass through the window to the one below, or takes them again.
    pub fn set_click_through(&self, on: bool) {
        if let Some(inner) = self.inner.upgrade() {
            set_click_through(&inner, on);
        }
    }
}

impl Shell {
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
