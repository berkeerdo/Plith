//! The hint line on the resting pill: set for `HINT_MS`. The app's presence owns the timeout
//! (`ShellEvent::Timer(HINT_TIMER)`) and clears the line; the feed has no second route.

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
        // The hint wins over a brief: the pill takes the hint shape at once.
        if line.is_some() {
            self.forget_brief();
        }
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
}

#[cfg(test)]
mod tests;
