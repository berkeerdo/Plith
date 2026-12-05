//! The OSD side of the feed: each volume and brightness change is routed to the island's brief
//! or to the sink (the OSD seal), never to both.

use super::{Feed, is_open};
use crate::osd::OsdSink;
use plith_core::brief::{Brief, Route};
use plith_core::osd::{OsdReading, changes, reading};
use plith_core::pages::PageId;
use plith_core::scene::SceneMailbox;

/// The OSD state of a feed: the sink and the reading it last saw.
#[derive(Default)]
pub struct OsdFeed {
    sink: Option<OsdSink>,
    seen: Option<OsdReading>,
}

impl OsdFeed {
    /// True when a sink shows the seal.
    #[must_use]
    pub(super) fn has_sink(&self) -> bool {
        self.sink.is_some()
    }
}

impl Feed {
    /// Hands the volume and brightness changes routed to the seal to `sink` from now on. The
    /// next drain takes the first reading without showing anything.
    pub fn set_osd(&mut self, sink: OsdSink) {
        self.osd.sink = Some(sink);
        self.osd.seen = None;
    }

    /// The OSD side is off: no seal can show, so a level no longer waits out a seal hold.
    pub fn clear_osd(&mut self) {
        self.osd.sink = None;
    }

    /// Compares the facts with the last OSD reading and routes each change: the brief, the sink
    /// when there is one, or nothing. The reading is taken with or without a sink (a demo run
    /// still shows briefs); a wake that reported no change after the baseline reads nothing.
    /// The page that shows a meter keeps that meter quiet.
    pub(super) fn feed_osd(&mut self, changed: bool, mailbox: &SceneMailbox) {
        if !changed && self.osd.seen.is_some() {
            return;
        }
        let next = reading(&self.facts.audio, &self.facts.system, self.lang);
        let scene = mailbox.latest().scene;
        let open = if is_open(&scene) {
            PageId::from_index(scene.page)
        } else {
            None
        };
        let levels = if let Some(prev) = &self.osd.seen {
            changes(prev, &next, open)
        } else {
            Vec::new()
        };
        self.osd.seen = Some(next);
        for level in levels {
            if self.level_follows_output() {
                continue;
            }
            let scene = mailbox.latest().scene;
            let route = self.offer_brief(Brief::Level(level.clone()), &scene, mailbox);
            if route == Route::Seal
                && let Some(sink) = self.osd.sink.as_mut()
            {
                sink(level);
            }
        }
    }
}
