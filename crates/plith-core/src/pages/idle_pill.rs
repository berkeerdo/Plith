//! The resting pill looks: Karot, Clock, Playing, Seal, Plain and Hidden.
//!
//! Positions come from `pill(kind)` in `docs/design/r7/karot.html` (200 x 32 DIP). Strings
//! arrive preformatted from the app, so nothing here reads the text table.

use super::audio::DeviceKind;
use super::glyphs;
use super::kit::{rect, station, text};
use super::pill::{PillFacts, pill};
use crate::brief::Brief;
use crate::draw::{Align, DisplayList, Ink, LiveNode, Node, StationMark, TextStyle};
use crate::geometry::IslandShape;
use crate::lang::{Lang, percent};
use crate::scroll::scroll_run_s;
use crate::settings::IdleLook;
use crate::shapes;
use std::sync::Arc;
use std::time::SystemTime;

mod brief;
mod hint;
mod preview;
mod weather;
pub use brief::brief_pill;
pub use preview::preview_pill;
pub use weather::{WeatherWords, weather_words};

/// What the resting looks can show.
#[derive(Debug, Clone, PartialEq)]
pub struct IdleFacts {
    /// The time of day, for example `14:05`.
    pub time: String,
    /// The next weather turn, for example `YAĞMUR 15:30`.
    pub turn: Option<String>,
    /// The weather now, for example `9° BULUTLU`.
    pub now_sky: Option<String>,
    /// The playing track as (title, artist).
    pub playing: Option<(String, String)>,
    /// The facts of the R3 seal.
    pub seal: PillFacts,
    /// The default output in short, for example `%62 · KULAKLIK` or `KAPALI`.
    pub sound: Option<SoundWords>,
    /// The interface language.
    pub lang: Lang,
    /// When the playing title's one-shot scroll began; `None` while none runs.
    pub scroll_start: Option<SystemTime>,
    /// The game hint line; while it is `Some` it replaces every look for its few seconds.
    pub hint: Option<String>,
    /// A change worth a short moment; while it is `Some` it replaces every look.
    pub brief: Option<Brief>,
    /// The time left of a paused film; it replaces the look, and a brief replaces it.
    pub film: Option<String>,
}

/// Left padding of the time.
const PAD_LEFT: f64 = 16.0;
/// Right edge of the right-hand text.
const RIGHT_EDGE: f64 = 184.0;
/// Station x and the text start of the Playing look.
const STATION_X: f64 = 18.0;
const TRACK_X: f64 = 30.0;
/// Text box height.
const TEXT_H: f64 = 14.0;
/// Width of the time box in Karot.
const TIME_W: f64 = 56.0;
/// Width of the right-hand text in Karot.
pub(crate) const TURN_W: f64 = 112.0;
/// Martian Mono at 10 DIP with the tracking: a conservative advance per character.
const VALUE_ADVANCE: f64 = 7.6;

/// Gap between the speaker glyph and the text.
const GLYPH_GAP: f64 = 4.0;
/// How far the capitals of Martian Mono at 10 DIP sit above the centre of the text box: the
/// box holds the descender too. Measured on screen 2026-11-19: caps on rows 11 to 18 of a box
/// centred on 16, so a glyph centred on the box sat 1 DIP low.
const CAP_RISE: f64 = 1.0;
/// Room the speaker glyph takes from the right-hand box.
pub(crate) const GLYPH_ROOM: f64 = glyphs::GLYPH + GLYPH_GAP;

/// The default output in short for the Karot right side, and whether it is the off word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundWords {
    /// `%62 · kind`, `%62`, or the off word.
    pub text: String,
    /// True when `text` is the off word: it gets no speaker glyph.
    pub muted: bool,
}

/// The default output in short for the Karot right side: `off` when muted, else `%62 · kind`,
/// or only `%62` when the kind is empty or would not leave room for the glyph. `None` without a
/// volume.
#[must_use]
pub fn sound_words(
    value: Option<u8>,
    muted: bool,
    kind: &str,
    off: &str,
    lang: Lang,
) -> Option<SoundWords> {
    if muted {
        return Some(SoundWords {
            text: off.to_string(),
            muted: true,
        });
    }
    let short = percent(value?, lang);
    let full = format!("{short} · {kind}");
    // Allowed: a few dozen characters at most.
    #[allow(clippy::cast_precision_loss)]
    let needed = full.chars().count() as f64 * VALUE_ADVANCE;
    let text = if kind.is_empty() || needed > TURN_W - GLYPH_ROOM {
        short
    } else {
        full
    };
    Some(SoundWords { text, muted: false })
}

/// The display list of the resting pill for `look`.
#[must_use]
pub fn idle_pill(look: IdleLook, f: &IdleFacts) -> DisplayList {
    if let Some(line) = &f.hint {
        return hint::hint_pill(line);
    }
    if let Some(brief) = &f.brief {
        return brief_pill(brief, f.lang);
    }
    if let Some(line) = &f.film {
        return hint::hint_pill(line);
    }
    let (w, h) = (shapes::REST.width, shapes::REST.height);
    let y = h / 2.0 - TEXT_H / 2.0;
    let nodes = match look {
        IdleLook::Karot => karot(f, y),
        IdleLook::Clock => vec![clock(f, y, w)],
        IdleLook::Playing => playing(f, y, w),
        IdleLook::Seal => return pill(&f.seal, f.lang),
        IdleLook::Plain => Vec::new(),
        IdleLook::Hidden => {
            return DisplayList {
                nodes: Vec::new(),
                size: (shapes::REST_HIDDEN.width, shapes::REST_HIDDEN.height),
            };
        }
    };
    DisplayList {
        nodes,
        size: (w, h),
    }
}

/// The island shape the app rests in for `look`.
#[must_use]
pub fn rest_shape(look: IdleLook) -> IslandShape {
    rest_shape_for(look, false, false, false)
}

/// The island shape for `look`: a hint is drawn at `REST` size, so it wins over the brief and
/// is never ready-shaped; a brief is `BRIEF` in every look, Hidden included (the sliver grows
/// into it). Otherwise Hidden stays a sliver and every other look is `REST`. `ready` picks the
/// slightly larger twin of the shape (the ready cue).
#[must_use]
pub fn rest_shape_for(look: IdleLook, hint: bool, brief: bool, ready: bool) -> IslandShape {
    let (plain, cue) = if hint {
        return shapes::REST;
    } else if brief {
        (shapes::BRIEF, shapes::BRIEF_READY)
    } else if look == IdleLook::Hidden {
        (shapes::REST_HIDDEN, shapes::REST_HIDDEN_READY)
    } else {
        (shapes::REST, shapes::REST_READY)
    };
    if ready { cue } else { plain }
}

/// The Karot right-hand text, like the welcome head's `Auto` slot: the weather now when it is
/// on (a turn only without it: a second clock time beside the time reads as one string), else
/// the playing title, else the default output (the only one that wears the speaker glyph,
/// unless it is the off word).
fn karot_right(f: &IdleFacts) -> Option<Right<'_>> {
    let plain = |text, title| {
        Some(Right {
            text,
            glyph: false,
            title,
        })
    };
    if let Some(s) = f.now_sky.as_ref().or(f.turn.as_ref()) {
        return plain(s, false);
    }
    if let Some((title, _)) = &f.playing {
        return plain(title, true);
    }
    f.sound.as_ref().map(|s| Right {
        text: &s.text,
        glyph: !s.muted,
        title: false,
    })
}

/// The Karot right-hand text, and what wraps it.
struct Right<'a> {
    text: &'a String,
    /// Wears the speaker glyph.
    glyph: bool,
    /// Is the playing title, the only text that may scroll.
    title: bool,
}

/// How far the right-hand `text` overflows its box, `None` when it fits.
fn title_overflow(text: &str) -> Option<f64> {
    // Allowed: a few dozen characters at most.
    #[allow(clippy::cast_precision_loss)]
    let overflow = text.chars().count() as f64 * VALUE_ADVANCE - TURN_W;
    (overflow > 0.0).then_some(overflow)
}

/// The seconds a scroll of the playing `title` takes, `None` when it fits its box and never
/// scrolls.
#[must_use]
pub fn title_run_s(title: &str) -> Option<f64> {
    title_overflow(title).map(scroll_run_s)
}

/// The right-hand title as a one-shot scroll when it is too long for its box and a scroll was
/// started; `None` when it fits or no scroll runs (plain text, cut at the end).
fn title_scroll(text: &str, y: f64, start: Option<SystemTime>) -> Option<Node> {
    let overflow = title_overflow(text)?;
    Some(Node::Live(LiveNode::Scroll {
        rect: rect(RIGHT_EDGE - TURN_W, y, TURN_W, TEXT_H),
        text: Arc::from(text),
        style: TextStyle::Value,
        ink: Ink::Muted,
        start: start?,
        run_s: scroll_run_s(overflow),
    }))
}

/// The speaker glyph left of the right-aligned `text`, centred on its capitals.
fn speaker_before(text: &str, y: f64) -> Vec<Node> {
    // Allowed: a few dozen characters at most.
    #[allow(clippy::cast_precision_loss)]
    let width = text.chars().count() as f64 * VALUE_ADVANCE;
    let x = RIGHT_EDGE - width - GLYPH_ROOM;
    glyphs::glyph(
        DeviceKind::Speaker,
        x,
        y + TEXT_H / 2.0 - CAP_RISE - glyphs::GLYPH / 2.0,
        Ink::Muted,
    )
}

fn karot(f: &IdleFacts, y: f64) -> Vec<Node> {
    let mut nodes = vec![text(
        rect(PAD_LEFT, y, TIME_W, TEXT_H),
        &f.time,
        TextStyle::Clock,
        Ink::Ink,
        Align::Start,
    )];
    let Some(right) = karot_right(f) else {
        return nodes;
    };
    // The 10 DIP capitals sit CAP_RISE above their box centre: drop the box so they sit on the
    // pill's centre line, level with the time.
    let y = y + CAP_RISE;
    let scroll = right
        .title
        .then(|| title_scroll(right.text, y, f.scroll_start))
        .flatten();
    nodes.push(scroll.unwrap_or_else(|| {
        text(
            rect(RIGHT_EDGE - TURN_W, y, TURN_W, TEXT_H),
            right.text,
            TextStyle::Value,
            Ink::Muted,
            Align::End,
        )
    }));
    if right.glyph {
        nodes.extend(speaker_before(right.text, y));
    }
    nodes
}

fn clock(f: &IdleFacts, y: f64, w: f64) -> Node {
    text(
        rect(0.0, y, w, TEXT_H),
        &f.time,
        TextStyle::Clock,
        Ink::Ink,
        Align::Center,
    )
}

fn playing(f: &IdleFacts, y: f64, w: f64) -> Vec<Node> {
    let Some((title, artist)) = &f.playing else {
        return vec![clock(f, y, w)];
    };
    let line = if artist.is_empty() {
        title.clone()
    } else {
        format!("{title} \u{b7} {artist}")
    };
    vec![
        station(
            STATION_X,
            shapes::REST.height / 2.0,
            StationMark::Filled,
            Ink::Flow,
        ),
        text(
            rect(TRACK_X, y, RIGHT_EDGE - TRACK_X, TEXT_H),
            &line,
            TextStyle::Body,
            Ink::Muted,
            Align::Start,
        ),
    ]
}

#[cfg(test)]
mod tests;
