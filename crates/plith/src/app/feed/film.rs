//! What film mode changes in the feed: the pause brief, and the seal a level shows on while a
//! film is in front.

use super::Feed;
use plith_core::brief::{Brief, Route};
use plith_core::scene::SceneMailbox;

/// The film flags of a feed.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilmFeed {
    /// The pause brief's window is fading out: it takes no brief.
    pub(super) leaving: bool,
    /// A film is in front: a level on the seal shows on the slim one.
    pub(super) slim: bool,
}

impl Feed {
    /// Offers the pause brief of a film that just paused (ADR 0040). The window was hidden until
    /// now, so the render thread snapped to the rest shape: the pill counts as settled.
    pub fn offer_pause(&mut self, brief: Brief, mailbox: &SceneMailbox) -> Route {
        let scene = mailbox.latest().scene;
        self.offer_settled(brief, &scene, mailbox)
    }

    /// The pause brief's window starts or ends its fade out.
    pub fn set_leaving(&mut self, leaving: bool) {
        self.film.leaving = leaving;
    }

    /// A film is in front, or no longer.
    pub fn set_film_seal(&mut self, slim: bool) {
        self.film.slim = slim;
    }
}
