//! The brief on the resting pill: a volume, brightness, track or output change grows the pill
//! to `BRIEF` for `BRIEF_HOLD_MS`, then the timer shrinks it back. `BriefRouter` decides
//! between the brief and the OSD seal (ADR 0029); this side builds its `Stage` from the scene,
//! the idle model and the last drawn frame, and applies the route.

use super::Feed;
use crate::app::idle_facts::Idle;
use crate::services::Facts;
use plith_core::brief::{
    BRIEF_HOLD_MS, Brief, BriefRouter, Route, Stage, TrackId, output_brief, track_brief,
};
use plith_core::geometry::IslandShape;
use plith_core::scene::{Scene, SceneMailbox, ShapeCell, ShapeFrame};
use plith_core::settings::display::OsdHold;
use plith_shell::FIRST_APP_TIMER;
use std::sync::Arc;
use std::time::Instant;

/// A one-shot that ends the brief and shrinks the pill back.
pub const BRIEF_TIMER: usize = FIRST_APP_TIMER + 12;

/// How long after an output brief a level change is the new device's own volume, not the
/// user's key, and shows nowhere.
pub const OUTPUT_SETTLE_MS: u64 = 300;

/// True when a level at `now` falls inside the settle window of an output brief at `output_at`.
#[must_use]
pub fn within_output_settle(output_at: Option<u64>, now: u64) -> bool {
    output_at.is_some_and(|at| now.saturating_sub(at) < OUTPUT_SETTLE_MS)
}

/// The brief state of a feed.
pub struct BriefFeed {
    /// When the last output change was offered, on the router's clock.
    output_at: Option<u64>,
    router: BriefRouter,
    /// The last frame the render thread drew; `None` until the app attaches it.
    shapes: Option<Arc<ShapeCell>>,
    /// The OSD seal's hold (`display.osd_hold_ms`).
    seal_hold_ms: u32,
    /// The monotonic origin of the router's clock.
    origin: Instant,
    /// Track and output changes of the last drain, offered after its levels.
    queued: Vec<Brief>,
}

impl Default for BriefFeed {
    fn default() -> Self {
        Self {
            output_at: None,
            router: BriefRouter::default(),
            shapes: None,
            seal_hold_ms: u32::from(OsdHold::default().ms()),
            origin: Instant::now(),
            queued: Vec::new(),
        }
    }
}

impl BriefFeed {
    /// Milliseconds since the origin.
    fn now_ms(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// True when the drawn frame is on `target`. The springs equal their target exactly only once
/// they have settled (the last step snaps), and a frame of an older motion has another shape.
/// `previous` is not asked: the last frame of a motion still carries the step before the snap.
/// No frame yet is not settled.
#[must_use]
pub fn settled(frame: Option<ShapeFrame>, target: IslandShape) -> bool {
    frame.is_some_and(|f| f.shape == target)
}

/// The playing track's identity, while a media session is up.
fn track_of(facts: &Facts) -> Option<TrackId> {
    let media = &facts.media;
    media.has_session.then(|| TrackId {
        source: media.source_name.clone(),
        title: media.title.clone(),
        artist: media.artist.clone(),
    })
}

/// The track and output changes from `prev` to `next`.
fn changes_between(prev: &Facts, next: &Facts) -> Vec<Brief> {
    let audio = &next.audio;
    let name = audio
        .default_id
        .as_ref()
        .and_then(|id| audio.endpoints.iter().find(|e| &e.id == id))
        .map_or(next.pill.output.as_str(), |e| e.name.as_str());
    let output = output_brief(
        prev.audio.default_id.as_deref(),
        audio.default_id.as_deref(),
        name,
    );
    let track = track_brief(track_of(prev).as_ref(), track_of(next).as_ref());
    track.into_iter().chain(output).collect()
}

impl Feed {
    /// Lets the brief read the frames the render thread draws.
    pub fn set_shapes(&mut self, shapes: Arc<ShapeCell>) {
        self.brief.shapes = Some(shapes);
    }

    /// The OSD seal's hold changed; a level inside it stays on the seal.
    pub fn set_seal_hold(&mut self, ms: u32) {
        self.brief.seal_hold_ms = ms;
    }

    /// Notes the track and output changes from the facts held to `next`, for
    /// [`Self::offer_queued`].
    pub(super) fn queue_briefs(&mut self, next: &Facts) {
        let found = changes_between(&self.facts, next);
        self.brief.queued.extend(found);
    }

    /// Offers the queued track and output changes; one the island cannot show is dropped.
    pub(super) fn offer_queued(&mut self, mailbox: &SceneMailbox) {
        for change in std::mem::take(&mut self.brief.queued) {
            let scene = mailbox.latest().scene;
            self.offer_brief(change, &scene, mailbox);
        }
    }

    /// True while a level change is the new output device's initial volume.
    pub(super) fn level_follows_output(&self) -> bool {
        within_output_settle(self.brief.output_at, self.brief.now_ms())
    }

    /// What the island is doing, for the router.
    fn stage(&self, scene: &Scene) -> Stage {
        let frame = self.brief.shapes.as_deref().and_then(ShapeCell::latest);
        Stage {
            collapsed: !scene.expanded,
            // A pill fading out takes no brief either: the seal shows the change.
            suppressed: scene.suppression.any() || self.film.leaving,
            no_idle: self.idle.is_none(),
            hint: self.idle.as_ref().is_some_and(Idle::has_hint),
            settled: settled(frame, scene.target()),
        }
    }

    /// Routes `change`. On the island it becomes the brief: the rest shape is republished only
    /// when it changes (a held key keeps the brief without a new grow), the pill is rebuilt and
    /// the timer starts again. The caller shows a `Seal` route; a `Drop` shows nothing. Without
    /// a sink no seal shows, so a `Seal` route starts no hold (a demo run, or the OSD off).
    pub fn offer_brief(&mut self, change: Brief, scene: &Scene, mailbox: &SceneMailbox) -> Route {
        let stage = self.stage(scene);
        self.route_brief(change, stage, mailbox)
    }

    /// Routes `change` as [`Self::offer_brief`] does, for a pill known to rest on its shape.
    pub(super) fn offer_settled(
        &mut self,
        change: Brief,
        scene: &Scene,
        mailbox: &SceneMailbox,
    ) -> Route {
        let stage = Stage {
            settled: true,
            ..self.stage(scene)
        };
        self.route_brief(change, stage, mailbox)
    }

    /// Routes `change` from `stage` and shows it when it goes to the island.
    fn route_brief(&mut self, change: Brief, stage: Stage, mailbox: &SceneMailbox) -> Route {
        let now = self.brief.now_ms();
        if matches!(change, Brief::Output { .. }) {
            // Even with the media briefs off: the new device's own volume still settles silently.
            self.brief.output_at = Some(now);
        }
        let media = matches!(change, Brief::Track { .. } | Brief::Output { .. });
        if media && !self.idle.as_ref().is_some_and(Idle::brief_media) {
            return Route::Drop;
        }
        let hold = if self.osd.has_sink() {
            self.brief.seal_hold_ms
        } else {
            0
        };
        let route = self.brief.router.route(change.clone(), stage, now, hold);
        if route == Route::Island {
            self.show_brief(Some(change), mailbox);
        }
        route
    }

    /// The brief timer ticked: the brief ends and the pill shrinks back. A tick after the brief
    /// was dropped only stops the timer.
    pub fn on_brief_tick(&mut self, mailbox: &SceneMailbox) {
        self.timers.kill(BRIEF_TIMER);
        if self.brief.router.expire() {
            self.show_brief(None, mailbox);
        }
    }

    /// The island opened or was suppressed: the brief ends at once, and so does the right of a
    /// brief that is shrinking back to return. Nothing shown, nothing published.
    pub fn drop_brief(&mut self, mailbox: &SceneMailbox) {
        let shown = self.brief.router.shown().is_some();
        self.brief.router.drop_shown();
        if !shown {
            return;
        }
        self.show_brief(None, mailbox);
    }

    /// The scene changed: an open or suppressed island drops its brief.
    pub(super) fn brief_on_scene(&mut self, scene: &Scene, mailbox: &SceneMailbox) {
        if scene.expanded || scene.suppression.any() {
            self.drop_brief(mailbox);
        }
    }

    /// Forgets the brief without a publish, before a new idle model or look takes over.
    pub(super) fn forget_brief(&mut self) {
        if self.brief.router.shown().is_some() {
            self.timers.kill(BRIEF_TIMER);
        }
        self.brief.router.drop_shown();
        if let Some(idle) = self.idle.as_mut() {
            idle.set_brief(None);
        }
    }

    /// Puts `brief` on the idle model (or takes it off), republishes the rest shape when it
    /// changed, sets or stops the timer and rebuilds the pill.
    fn show_brief(&mut self, brief: Option<Brief>, mailbox: &SceneMailbox) {
        let Some(idle) = self.idle.as_mut() else {
            return;
        };
        let shown = brief.is_some();
        idle.set_brief(brief);
        let rest = idle.rest();
        let _ = mailbox.update(|scene| Scene { rest, ..scene });
        if shown {
            self.timers.set(BRIEF_TIMER, BRIEF_HOLD_MS);
        } else {
            self.timers.kill(BRIEF_TIMER);
        }
        let dirty = self.refresh_idle();
        self.apply(dirty, mailbox);
    }
}

#[cfg(test)]
mod tests;
