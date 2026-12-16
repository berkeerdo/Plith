//! The OSD side of the feed: each volume and brightness change is routed to the island's brief
//! or to the sink (the OSD seal), never to both.

use super::{Feed, is_open};
use crate::osd::OsdSink;
use crate::services::Facts;
use plith_core::brief::{Brief, Route};
use plith_core::lang::Lang;
use plith_core::osd::{OsdLevel, OsdReading, changes, reading};
use plith_core::pages::PageId;
use plith_core::scene::SceneMailbox;

/// The OSD state of a feed: the sink and the reading it last saw.
pub struct OsdFeed {
    sink: Option<OsdSink>,
    seen: OsdReading,
}

impl OsdFeed {
    /// Starts from the reading of the facts the feed was built with. Real services start empty,
    /// and a meter that appears is not a change, so their first values show nothing; a fixture
    /// holds its values from the start, so its first change shows.
    #[must_use]
    pub(super) fn new(facts: &Facts, lang: Lang) -> Self {
        Self {
            sink: None,
            seen: reading(&facts.audio, &facts.system, lang),
        }
    }

    /// True when a sink shows the seal.
    #[must_use]
    pub(super) fn has_sink(&self) -> bool {
        self.sink.is_some()
    }
}

impl Feed {
    /// Hands the volume and brightness changes routed to the seal to `sink` from now on. The
    /// reading is kept: the first key after the link connects still shows.
    pub fn set_osd(&mut self, sink: OsdSink) {
        self.osd.sink = Some(sink);
    }

    /// The OSD side is off: no seal can show, so a level no longer waits out a seal hold.
    pub fn clear_osd(&mut self) {
        self.osd.sink = None;
    }

    /// Compares the facts with the last OSD reading and routes each change: the brief, the sink
    /// when there is one, or nothing. The reading is taken with or without a sink (a demo run
    /// still shows briefs); a wake that reported no change reads nothing. The page that shows a
    /// meter keeps that meter quiet.
    pub(super) fn feed_osd(&mut self, changed: bool, mailbox: &SceneMailbox) {
        if !changed {
            return;
        }
        let next = reading(&self.facts.audio, &self.facts.system, self.lang);
        let scene = mailbox.latest().scene;
        let open = if is_open(&scene) {
            PageId::from_index(scene.page)
        } else {
            None
        };
        let levels = changes(&self.osd.seen, &next, open);
        self.osd.seen = next;
        for level in levels {
            if self.level_follows_output() {
                continue;
            }
            let scene = mailbox.latest().scene;
            let route = self.offer_brief(Brief::Level(level.clone()), &scene, mailbox);
            if route == Route::Seal
                && let Some(sink) = self.osd.sink.as_mut()
            {
                sink(OsdLevel {
                    slim: self.film.slim,
                    ..level
                });
            }
        }
    }
}
