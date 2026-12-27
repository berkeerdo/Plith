//! The pause brief's fade: in over a film that paused, out when it plays on or the pause brief's
//! moment ends (ADR 0040). The render thread
//! animates the window's opacity (`Scene.fade`); this side only says which way and hides the
//! window once a fade out has run.

use super::state::App;
use plith_core::presence::Island;
use plith_core::scene::{FADE_OUT_MS, Fade, Scene};
use plith_core::situation::Situation;
use plith_shell::FIRST_APP_TIMER;

/// A one-shot that hides the window when the fade out has run.
pub const FADE_TIMER: usize = FIRST_APP_TIMER + 14;

impl App {
    /// Publishes which way the window fades.
    fn set_fade(&self, fade: Fade) {
        let _ = self.mailbox.update(|scene| Scene { fade, ..scene });
    }

    /// Whether `was` leaves by a fade: the pause pill of a film that plays on.
    fn leaves_by_fade(&self, was: &Island, island: &Island) -> bool {
        *was == Island::Paused
            && *island == Island::Away
            && matches!(self.presence.situation(), Situation::Film { .. })
            && self.feed.is_some()
    }

    /// Says whether `island` is reached by a fade out, which the gate reads, and ends one under
    /// way. True when one was cut short.
    pub(super) fn turn_fade(&mut self, was: &Island, island: &Island) -> bool {
        let cut = self.end_fade_out();
        self.presence.fading = self.leaves_by_fade(was, island);
        cut
    }

    /// Starts the fade out; the window stays up, without input, until the timer.
    fn begin_fade_out(&mut self) {
        if let Some(feed) = &mut self.feed {
            feed.set_leaving(true);
            feed.timers().set(FADE_TIMER, FADE_OUT_MS);
        }
        self.set_fade(Fade::Out);
    }

    /// Ends a fade out under way, whether it ran or was cut short. True when one was.
    fn end_fade_out(&mut self) -> bool {
        let was = std::mem::take(&mut self.presence.fading);
        if was && let Some(feed) = &mut self.feed {
            feed.set_leaving(false);
            feed.timers().kill(FADE_TIMER);
        }
        was
    }

    /// Moves the window to `island`: by a fade for the pause pill, at once for everything else.
    /// `cut` says a fade out was cut short (`turn_fade`).
    pub(super) fn move_window(&mut self, island: &Island, cut: bool) {
        if self.presence.fading {
            self.begin_fade_out();
            return;
        }
        if *island == Island::Away {
            self.hide_window();
            self.set_fade(Fade::None);
            self.prime_fade();
        } else if self.away || cut {
            self.set_fade(if *island == Island::Paused {
                Fade::In
            } else {
                Fade::None
            });
            self.set_window_away(false);
        }
    }

    /// A hidden window over a playing film waits transparent, so the pill of the next pause is
    /// never opaque for the first frame it is shown.
    pub(super) fn prime_fade(&self) {
        if self.away && matches!(self.presence.situation(), Situation::Film { .. }) {
            self.set_fade(Fade::Out);
        }
    }

    /// The fade out ran: the window goes away. A tick after the fade was cut short does nothing.
    pub(super) fn on_fade_tick(&mut self) {
        if self.end_fade_out() {
            self.sync_gate();
            self.hide_window();
        } else if let Some(feed) = &self.feed {
            feed.timers().kill(FADE_TIMER);
        }
    }
}
