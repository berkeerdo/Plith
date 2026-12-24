//! Which indicator shows a change: the island's brief or the OSD seal.
//! Pure logic: the app feeds it the change and the stage, and applies the route.

use crate::osd::OsdLevel;
use crate::situation::film::FilmTime;

/// How long a brief stays on the island, in milliseconds.
pub const BRIEF_HOLD_MS: u32 = 1500;

/// A change worth a short moment on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Brief {
    /// A volume or brightness reading.
    Level(OsdLevel),
    /// The playing track changed.
    Track {
        /// The track title.
        title: String,
        /// The artist, possibly empty.
        artist: String,
    },
    /// The default output device changed.
    Output {
        /// The new device name.
        name: String,
    },
    /// The film in front paused (ADR 0040); `None` when its source gives no timeline or it is
    /// at the very end.
    Paused(Option<FilmTime>),
}

/// The brief for a film that paused at `time`: the very end shows no time.
#[must_use]
pub fn paused_brief(time: Option<FilmTime>) -> Brief {
    Brief::Paused(time.filter(|t| t.left_s > 0))
}

/// What the island is doing when a change arrives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent facts, not a state machine"
)]
pub struct Stage {
    /// The island is collapsed (not open or opening).
    pub collapsed: bool,
    /// The island is suppressed (away over a game or fullscreen).
    pub suppressed: bool,
    /// No idle model yet: the pill has nothing to grow from.
    pub no_idle: bool,
    /// A hint is on screen.
    pub hint: bool,
    /// The collapsed shape has finished growing.
    pub settled: bool,
}

/// Where a change goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The island shows it as a brief.
    Island,
    /// The OSD seal shows it.
    Seal,
    /// Nothing shows it.
    Drop,
}

/// Routes changes and remembers what the island currently shows.
#[derive(Debug, Default)]
pub struct BriefRouter {
    shown: Option<Brief>,
    seal_until_ms: Option<u64>,
    /// The brief ran out and the pill is shrinking back: a change may still return to it.
    leaving: bool,
}

impl BriefRouter {
    /// Routes one change. A level inside a seal's hold stays on the seal, so one gesture never
    /// flips between two indicators. A pill still shrinking back from its own brief is free
    /// (ADR 0031): the change grows it again. `now_ms` is a monotonic clock; `seal_hold_ms` is
    /// the OSD hold.
    pub fn route(&mut self, change: Brief, stage: Stage, now_ms: u64, seal_hold_ms: u32) -> Route {
        let is_level = matches!(change, Brief::Level(_));
        if is_level && self.seal_until_ms.is_some_and(|until| now_ms < until) {
            self.seal_until_ms = Some(now_ms + u64::from(seal_hold_ms));
            return Route::Seal;
        }
        let free = stage.collapsed
            && !stage.suppressed
            && !stage.no_idle
            && !stage.hint
            && (stage.settled || self.shown.is_some() || self.leaving);
        self.leaving = false;
        if free {
            self.shown = Some(change);
            return Route::Island;
        }
        if is_level {
            self.seal_until_ms = Some(now_ms + u64::from(seal_hold_ms));
            Route::Seal
        } else {
            Route::Drop
        }
    }

    /// The brief's timer ran out. True when one was shown; the pill then shrinks back, and
    /// until it is asked again a change may return to it.
    pub fn expire(&mut self) -> bool {
        self.leaving = self.shown.take().is_some();
        self.leaving
    }

    /// The island opened, was suppressed, or the look changed: the brief is gone.
    pub fn drop_shown(&mut self) {
        self.shown = None;
        self.leaving = false;
    }

    /// The brief the island currently shows.
    #[must_use]
    pub fn shown(&self) -> Option<&Brief> {
        self.shown.as_ref()
    }
}

/// A playing track's identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackId {
    /// The media source (app id).
    pub source: String,
    /// The title.
    pub title: String,
    /// The artist.
    pub artist: String,
}

/// A brief for a track change within one source. The first track after start (no baseline), a
/// previous track without a title (a session still loading its properties), another source
/// taking over the session, an unchanged track and a track without a title give nothing.
#[must_use]
pub fn track_brief(prev: Option<&TrackId>, next: Option<&TrackId>) -> Option<Brief> {
    let (prev, next) = (prev?, next?);
    if prev == next || prev.title.is_empty() || prev.source != next.source || next.title.is_empty()
    {
        return None;
    }
    Some(Brief::Track {
        title: next.title.clone(),
        artist: next.artist.clone(),
    })
}

/// A brief for a switch of the default output. Needs a previous device: the first reading is a
/// baseline, and the same device is no change.
#[must_use]
pub fn output_brief(
    prev_id: Option<&str>,
    next_id: Option<&str>,
    next_name: &str,
) -> Option<Brief> {
    let (prev, next) = (prev_id?, next_id?);
    if prev == next {
        return None;
    }
    Some(Brief::Output {
        name: next_name.to_owned(),
    })
}

#[cfg(test)]
mod tests;
