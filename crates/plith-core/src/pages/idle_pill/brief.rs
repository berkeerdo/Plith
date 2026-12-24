//! The brief pill: the resting pill grown to `BRIEF` to show one change.
//!
//! Positions come from `level`, `track` and `output` in `docs/design/brief/brief.html`
//! (300 x 32 DIP, 16 DIP side insets). Text nodes use the styles of `hint_pill`; the glyphs are
//! the audio page's line glyphs.

use super::{CAP_RISE, TEXT_H, VALUE_ADVANCE};
use crate::brief::Brief;
use crate::draw::{Align, DisplayList, Ink, Node, TextStyle};
use crate::lang::{Lang, Text, film::time_left, text, upper};
use crate::osd::{OsdLevel, OsdMeter};
use crate::pages::audio::DeviceKind;
use crate::pages::glyphs::{self, GLYPH};
use crate::pages::kit::{rect, text as text_node};
use crate::shapes;
use crate::situation::film::FilmTime;

/// Side inset of every kind.
const INSET: f64 = 16.0;
/// Left edge of the glyph box: the 16 DIP glyph is centred on the comp's 12 DIP slot.
const GLYPH_X: f64 = INSET - 2.0;
/// Left edge of the text after a glyph.
const TEXT_X: f64 = 36.0;
/// Width of the level label.
const LABEL_W: f64 = 96.0;
/// Gap between the label and the bar, and between the output label and the name.
const GAP: f64 = 10.0;
/// Width of the right-aligned level value.
const VALUE_W: f64 = 56.0;
/// Bar height.
const BAR_H: f64 = 4.0;
/// Left edge of the track title, after the play mark.
const TRACK_X: f64 = 34.0;
/// Side of the play mark's box.
const PLAY: f64 = 10.0;
/// Width of one bar of the pause mark.
const PAUSE_W: f64 = 3.0;
/// Height of the pause mark.
const PAUSE_H: f64 = 10.0;
/// Gap between the pause mark's two bars.
const PAUSE_GAP: f64 = 3.0;

/// The display list of `brief`, at the `BRIEF` size.
#[must_use]
pub fn brief_pill(brief: &Brief, lang: Lang) -> DisplayList {
    let nodes = match brief {
        Brief::Level(level) => level_nodes(level),
        Brief::Track { title, artist } => track_nodes(title, artist, lang),
        Brief::Output { name } => output_nodes(name, lang),
        Brief::Paused(time) => paused_nodes(*time, lang),
    };
    DisplayList {
        nodes,
        size: (shapes::BRIEF.width, shapes::BRIEF.height),
    }
}

/// The estimated width of `s` in the 10 DIP mono text. The estimate only sizes the boxes: the
/// renderer lays each text out to its rect width with the node's `Trim` (`Kit::text` in
/// `plith-render/src/list.rs`), so text that runs past its box is cut there, not drawn over a
/// neighbour.
fn run_w(s: &str) -> f64 {
    // Allowed: a few dozen characters at most.
    #[allow(clippy::cast_precision_loss)]
    let n = s.chars().count() as f64;
    n * VALUE_ADVANCE
}

/// The glyph box top that centres it on the pill.
fn glyph_y() -> f64 {
    (shapes::BRIEF.height - GLYPH) / 2.0
}

/// The text box top that puts the capitals on the pill's centre line.
fn text_y() -> f64 {
    (shapes::BRIEF.height - TEXT_H) / 2.0 + CAP_RISE
}

fn level_nodes(level: &OsdLevel) -> Vec<Node> {
    let w = shapes::BRIEF.width;
    let kind = match level.meter {
        OsdMeter::Volume => DeviceKind::Speaker,
        OsdMeter::Brightness => DeviceKind::Display,
    };
    let glyph_ink = if level.muted { Ink::Faint } else { Ink::Muted };
    let mut nodes = glyphs::glyph(kind, GLYPH_X, glyph_y(), glyph_ink);
    nodes.push(text_node(
        rect(TEXT_X, text_y(), LABEL_W, TEXT_H),
        &level.label,
        TextStyle::Value,
        Ink::Muted,
        Align::Start,
    ));
    let bar_x = TEXT_X + LABEL_W + GAP;
    let bar_w = w - bar_x - INSET - VALUE_W;
    let bar_y = (shapes::BRIEF.height - BAR_H) / 2.0;
    let (track, fill) = if level.muted {
        (Ink::FaintTrack, Ink::Track)
    } else {
        (Ink::Track, Ink::Flow)
    };
    nodes.push(Node::Fill {
        rect: rect(bar_x, bar_y, bar_w, BAR_H),
        radius: BAR_H / 2.0,
        ink: track,
    });
    nodes.push(Node::Fill {
        rect: rect(
            bar_x,
            bar_y,
            bar_w * f64::from(level.percent.min(100)) / 100.0,
            BAR_H,
        ),
        radius: BAR_H / 2.0,
        ink: fill,
    });
    let (value, style, ink) = if level.muted {
        (level.muted_word.clone(), TextStyle::Value, Ink::Faint)
    } else {
        (
            level.percent.min(100).to_string(),
            TextStyle::Clock,
            Ink::Ink,
        )
    };
    let y = if level.muted {
        text_y()
    } else {
        text_y() - CAP_RISE
    };
    nodes.push(text_node(
        rect(w - INSET - VALUE_W, y, VALUE_W, TEXT_H),
        &value,
        style,
        ink,
        Align::End,
    ));
    nodes
}

fn track_nodes(title: &str, artist: &str, lang: Lang) -> Vec<Node> {
    let h = shapes::BRIEF.height;
    let avail = shapes::BRIEF.width - TRACK_X - INSET;
    let (x, y) = (INSET, (h - PLAY) / 2.0);
    let mut nodes = vec![Node::Polygon {
        points: vec![(x + 2.0, y + 1.0), (x + 9.0, y + 5.0), (x + 2.0, y + 9.0)],
        ink: Ink::Flow,
    }];
    let artist = upper(artist, lang);
    if title.is_empty() {
        if !artist.is_empty() {
            nodes.push(text_node(
                rect(TRACK_X, text_y(), avail, TEXT_H),
                &artist,
                TextStyle::Value,
                Ink::Faint,
                Align::Start,
            ));
        }
        return nodes;
    }
    let title_w = run_w(title).min(avail);
    nodes.push(text_node(
        rect(TRACK_X, text_y(), title_w, TEXT_H),
        title,
        TextStyle::Value,
        Ink::Ink,
        Align::Start,
    ));
    let rest = avail - title_w;
    if !artist.is_empty() && rest > 0.0 {
        nodes.push(text_node(
            rect(TRACK_X + title_w, text_y(), rest, TEXT_H),
            &format!(" \u{b7} {artist}"),
            TextStyle::Value,
            Ink::Faint,
            Align::Start,
        ));
    }
    nodes
}

fn output_nodes(name: &str, lang: Lang) -> Vec<Node> {
    let label = text(Text::DefaultOutput, lang);
    let avail = shapes::BRIEF.width - TEXT_X - INSET;
    let label_w = run_w(label).min(avail);
    let mut nodes = glyphs::glyph(DeviceKind::Speaker, GLYPH_X, glyph_y(), Ink::Muted);
    nodes.push(text_node(
        rect(TEXT_X, text_y(), label_w, TEXT_H),
        label,
        TextStyle::Value,
        Ink::Faint,
        Align::Start,
    ));
    let name_x = TEXT_X + label_w + GAP;
    let name_w = shapes::BRIEF.width - INSET - name_x;
    if name_w > 0.0 {
        nodes.push(text_node(
            rect(name_x, text_y(), name_w, TEXT_H),
            name,
            TextStyle::Value,
            Ink::Ink,
            Align::Start,
        ));
    }
    nodes
}

/// The pause mark, two bars in the glyph slot, and the time left with the share seen as a bar
/// (ADR 0040). Without a time only the word for paused shows.
fn paused_nodes(time: Option<FilmTime>, lang: Lang) -> Vec<Node> {
    let h = shapes::BRIEF.height;
    let (x, y) = (GLYPH_X + 3.0, (h - PAUSE_H) / 2.0);
    let mut nodes: Vec<Node> = [x, x + PAUSE_W + PAUSE_GAP]
        .into_iter()
        .map(|bar_x| Node::Fill {
            rect: rect(bar_x, y, PAUSE_W, PAUSE_H),
            radius: 1.0,
            ink: Ink::Ink,
        })
        .collect();
    let Some(time) = time else {
        nodes.push(text_node(
            rect(TEXT_X, text_y(), LABEL_W, TEXT_H),
            text(Text::Paused, lang),
            TextStyle::Value,
            Ink::Ink,
            Align::Start,
        ));
        return nodes;
    };
    let label = time_left(time.left_s, lang);
    let label_w = run_w(&label);
    nodes.push(text_node(
        rect(TEXT_X, text_y(), label_w, TEXT_H),
        &label,
        TextStyle::Value,
        Ink::Ink,
        Align::Start,
    ));
    let bar_x = TEXT_X + label_w + GAP;
    let bar_w = shapes::BRIEF.width - INSET - bar_x;
    let bar_y = (h - BAR_H) / 2.0;
    nodes.push(Node::Fill {
        rect: rect(bar_x, bar_y, bar_w, BAR_H),
        radius: BAR_H / 2.0,
        ink: Ink::Track,
    });
    nodes.push(Node::Fill {
        rect: rect(bar_x, bar_y, bar_w * time.seen(), BAR_H),
        radius: BAR_H / 2.0,
        ink: Ink::Flow,
    });
    nodes
}

#[cfg(test)]
mod tests;
