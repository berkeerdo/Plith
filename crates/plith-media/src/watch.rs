//! Every media session at once: who plays, who is paused and where. The current session alone
//! (`GetCurrentSession`) is not enough to know whether a film is paused: it can be a music
//! player or a game launcher while the film sits in a browser.
//!
//! Only playback and timeline are read here, never a title or a thumbnail.

use std::time::SystemTime;

use crate::timeline::{Timeline, position_at};

#[cfg(windows)]
mod sessions;
#[cfg(windows)]
pub(crate) use sessions::{Note, SessionWatch};

/// What one media session does right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceState {
    /// App user model id of the owning app.
    pub source_id: String,
    /// Whether the session reports Playing.
    pub playing: bool,
    /// Position data; `None` for a live stream or a source without an end time.
    pub timeline: Option<Timeline>,
}

/// Whether a consumer needs `new` after `old`. A playing position moves all the time and is
/// interpolated from its stamp, so on its own it is no news; a paused one is.
pub(crate) fn worth_sending(old: &[SourceState], new: &[SourceState]) -> bool {
    let same = |a: &SourceState, b: &SourceState| {
        let place = |s: &SourceState| {
            s.timeline
                .map(|t| (t.duration, (!s.playing).then_some(t.position)))
        };
        a.source_id == b.source_id && a.playing == b.playing && place(a) == place(b)
    };
    old.len() != new.len() || !old.iter().zip(new).all(|(a, b)| same(a, b))
}

/// The last reading of one session: what it reported and what is published for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reading {
    raw: Option<Timeline>,
    pub(crate) state: SourceState,
}

/// Turns a raw reading into the published one. A source may pause without reporting a new
/// position: the old one is then projected to the moment of the pause and kept until the
/// source says something new.
pub(crate) fn settle(
    previous: Option<&Reading>,
    source_id: &str,
    playing: bool,
    raw: Option<Timeline>,
    now: SystemTime,
) -> Reading {
    let stale = previous.filter(|p| !playing && p.raw == raw);
    let timeline = match stale {
        Some(p) if p.state.playing => raw.map(|t| Timeline {
            position: position_at(&t, true, now),
            stamp: now,
            ..t
        }),
        Some(p) => p.state.timeline,
        None => raw,
    };
    Reading {
        raw,
        state: SourceState {
            source_id: source_id.to_owned(),
            playing,
            timeline,
        },
    }
}

#[cfg(test)]
mod tests;
