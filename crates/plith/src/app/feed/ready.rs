//! The ready cue: while the pointer has rested on the collapsed island and a click would open
//! it, the pill grows a little. The gate (`app::gate`) says when; this side publishes the shape.

use super::Feed;
use plith_core::scene::{Scene, SceneMailbox};

impl Feed {
    /// Shows or takes back the ready cue. The rest shape is republished only when the flag
    /// changed, so a gate that is ready for many samples costs one publish. A hint never takes
    /// the cue: its shape stays `REST` (see `rest_shape_for`).
    pub fn set_ready(&mut self, on: bool, mailbox: &SceneMailbox) {
        let Some(idle) = self.idle.as_mut() else {
            return;
        };
        if !idle.set_ready(on) {
            return;
        }
        let rest = idle.rest();
        let _ = mailbox.update(|scene| Scene { rest, ..scene });
    }
}
