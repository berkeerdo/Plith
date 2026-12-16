//! What film mode changes in the feed: the time left on the pause pill, and the seal a level
//! shows on while a film is in front.

use super::Feed;
use plith_core::scene::SceneMailbox;

/// The film flags of a feed.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilmFeed {
    /// The pause pill is fading out: it takes no brief.
    pub(super) leaving: bool,
    /// A film is in front: a level on the seal shows on the slim one.
    pub(super) slim: bool,
}

impl Feed {
    /// Shows `line` on the pill in place of the look, or takes it off. A brief wins over it and
    /// the line is back when the brief ends.
    pub fn set_film_line(&mut self, line: Option<String>, mailbox: &SceneMailbox) {
        if self.idle.as_mut().is_some_and(|idle| idle.set_film(line)) {
            let dirty = self.refresh_idle();
            self.apply(dirty, mailbox);
        }
    }

    /// The pause pill starts or ends its fade out.
    pub fn set_leaving(&mut self, leaving: bool) {
        self.film.leaving = leaving;
    }

    /// A film is in front, or no longer.
    pub fn set_film_seal(&mut self, slim: bool) {
        self.film.slim = slim;
    }
}
