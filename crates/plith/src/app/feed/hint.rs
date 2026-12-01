//! The hint line on the resting pill: set for `HINT_MS`, then cleared by its own timer.

use super::{Dirty, Feed};
use plith_core::presence::HINT_MS;
use plith_core::scene::{Scene, SceneMailbox};
use plith_shell::FIRST_APP_TIMER;

/// A one-shot that ends the hint line (the app's presence also hears it).
pub const HINT_TIMER: usize = FIRST_APP_TIMER + 11;

impl Feed {
    /// Shows `line` on the pill in place of the resting look, or clears it with `None`. The
    /// island takes the resting size while a line shows, and a new line arms the timer again.
    pub fn set_hint(&mut self, line: Option<String>, mailbox: &SceneMailbox) {
        let Some(idle) = self.idle.as_mut() else {
            return;
        };
        let shown = line.is_some();
        idle.set_hint(line);
        let rest = idle.rest();
        let _ = mailbox.update(|scene| Scene { rest, ..scene });
        if shown {
            self.timers.set(HINT_TIMER, HINT_MS);
        } else {
            self.timers.kill(HINT_TIMER);
        }
        let dirty = Dirty {
            pill: true,
            ..Dirty::default()
        }
        .union(self.refresh_idle());
        self.apply(dirty, mailbox);
    }

    /// The hint timer fired without the app clearing the line first: clears it.
    pub(super) fn on_hint_timer(&mut self, mailbox: &SceneMailbox) {
        self.set_hint(None, mailbox);
    }
}

#[cfg(test)]
mod tests;
