//! The controls of an adjustable colour row: the pack default, the swatches and the boxed words,
//! right-aligned at the content edge (`docs/design/settings/r2/gorunum.md`, "Vurgu and Zemin
//! rows").

use super::ColourKind;
use crate::draw::{Align, Ink, Node, Rect, TextStyle};
use crate::lang::sheet::{SheetText as S, sheet_text};
use crate::settings::change::SettingChange;
use crate::sheet::controls::{Page, rect};
use crate::sheet::layout::{R, ROW};
use crate::sheet::{FocusId, SheetAction, SheetFacts};
use crate::theme::colour::Rgb;
use crate::theme::registry::{AccentPick, ThemeId};

/// Side of a colour square.
const SQUARE: f64 = 18.0;
/// Corner radius of a colour square.
const SQUARE_RADIUS: f64 = 4.0;
/// Gap between the items of the row.
const GAP: f64 = 6.0;
/// Width and height of the separator after the pack default.
const SEPARATOR: (f64, f64) = (1.0, 18.0);
/// Gap on each side of the separator: the ring of a selected square beside it (4 DIP out) keeps
/// 4 DIP clear.
const SEPARATOR_GAP: f64 = 8.0;
/// How far the ring of the current pick stands outside its item.
const RING_OUT: f64 = 4.0;
/// How much rounder the ring is than its item: a 4 DIP square gets a radius 6 ring.
const RING_CURVE: f64 = 2.0;
/// Thickness of that ring.
const RING_W: f64 = 1.5;
/// Height of a boxed word.
const WORD_H: f64 = 22.0;
/// Corner radius of a boxed word.
const WORD_RADIUS: f64 = 5.0;
/// Side padding of a boxed word, inside its border.
const WORD_PAD: f64 = 7.0;
/// Estimated advance of one mono 10.5 character with its tracking, above the real one.
const WORD_ADVANCE: f64 = 7.4;
/// Extra room around a square that still counts as a click on it.
const SQUARE_SLACK: f64 = 2.0;
/// Share of white blended into a square's inner line.
const INNER_LINE: f64 = 0.12;

/// What the user has picked in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Current {
    /// Nothing: the pack's own colour.
    Pack,
    /// A colour.
    Colour(Rgb),
    /// The Windows accent.
    Windows,
}

fn current(kind: ColourKind, facts: &SheetFacts) -> Current {
    match kind {
        ColourKind::Accent => match facts.picks.0 {
            None => Current::Pack,
            Some(AccentPick::Colour(c)) => Current::Colour(c),
            Some(AccentPick::Windows) => Current::Windows,
        },
        ColourKind::Floor => facts.picks.1.map_or(Current::Pack, Current::Colour),
    }
}

fn change(kind: ColourKind, id: &ThemeId, to: Option<Rgb>, windows: bool) -> SheetAction {
    SheetAction::Change(match kind {
        ColourKind::Accent => {
            let pick = if windows {
                Some(AccentPick::Windows)
            } else {
                to.map(AccentPick::Colour)
            };
            SettingChange::Accent(id.clone(), pick)
        }
        ColourKind::Floor => SettingChange::Floor(id.clone(), to),
    })
}

/// The width of a boxed word.
#[allow(clippy::cast_precision_loss)] // a few characters
fn word_w(word: &str) -> f64 {
    word.chars().count() as f64 * WORD_ADVANCE + 2.0 * WORD_PAD + 2.0
}

fn grown(r: Rect, by: f64) -> Rect {
    rect(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by)
}

/// `c` with a share of white blended in: the inner line of a square.
fn lit(c: Rgb) -> Rgb {
    Rgb(c.0.map(|v| {
        let v = f64::from(v);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..=255
        let out = (v + (255.0 - v) * INNER_LINE).round() as u8;
        out
    }))
}

/// The ring of the current pick around `r`: an `Ink` band over the floor.
fn ring(p: &mut Page, r: Rect, radius: f64) {
    p.nodes.push(Node::Fill {
        rect: grown(r, RING_OUT),
        radius: radius + RING_CURVE,
        ink: Ink::Ink,
    });
    p.nodes.push(Node::Fill {
        rect: grown(r, RING_OUT - RING_W),
        radius: radius + RING_CURVE - RING_W,
        ink: Ink::Floor,
    });
}

/// A colour square with the inner line, and its ring when `on`.
fn square(p: &mut Page, r: Rect, c: Rgb, on: bool) {
    if on {
        ring(p, r, SQUARE_RADIUS);
    }
    p.nodes.push(Node::Fill {
        rect: r,
        radius: SQUARE_RADIUS,
        ink: Ink::Fixed(lit(c).0),
    });
    p.nodes.push(Node::Fill {
        rect: rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0),
        radius: SQUARE_RADIUS - 1.0,
        ink: Ink::Fixed(c.0),
    });
}

/// A boxed word: a `Track` border, or `Ink` filled when `filled`, with a ring when `on`.
fn boxed(p: &mut Page, r: Rect, word: &str, look: (bool, bool, Ink)) {
    let (filled, on, ink) = look;
    if on {
        ring(p, r, WORD_RADIUS);
    }
    let text_ink = if filled {
        p.nodes.push(Node::Fill {
            rect: r,
            radius: WORD_RADIUS,
            ink: Ink::Ink,
        });
        Ink::Floor
    } else {
        p.bordered(r, WORD_RADIUS, true);
        ink
    };
    p.text(
        rect(r.x, r.y + 4.0, r.w, 14.0),
        word,
        TextStyle::Label,
        text_ink,
        Align::Center,
    );
}

/// A control to place: its box and what a click does.
struct Item {
    action: SheetAction,
    at: Rect,
}

/// Where the next control goes and what was placed so far.
struct Line {
    x: f64,
    t: f64,
    items: Vec<Item>,
}

impl Line {
    /// Draws a colour square of `c` at the cursor.
    fn square(&mut self, p: &mut Page, c: Rgb, on: bool, action: SheetAction) {
        let at = rect(self.x, self.t + (ROW - SQUARE) / 2.0, SQUARE, SQUARE);
        square(p, at, c, on);
        self.items.push(Item {
            action,
            at: grown(at, SQUARE_SLACK),
        });
        self.x += SQUARE + GAP;
    }

    /// Draws a boxed word at the cursor.
    fn word(&mut self, p: &mut Page, word: &str, look: (bool, bool, Ink), action: SheetAction) {
        let at = rect(self.x, self.t + (ROW - WORD_H) / 2.0, word_w(word), WORD_H);
        boxed(p, at, word, look);
        self.items.push(Item { action, at });
        self.x += at.w + GAP;
    }

    /// Draws the separator after the pack default.
    fn separator(&mut self, p: &mut Page) {
        self.x += SEPARATOR_GAP - GAP;
        let at = rect(
            self.x,
            self.t + (ROW - SEPARATOR.1) / 2.0,
            SEPARATOR.0,
            SEPARATOR.1,
        );
        p.nodes.push(Node::Fill {
            rect: at,
            radius: 0.0,
            ink: Ink::Border,
        });
        self.x += SEPARATOR.0 + SEPARATOR_GAP;
    }
}

/// What a boxed word is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    Windows,
    Custom,
    Reset,
}

/// The words after the swatches, in order, with what a click on each does.
fn words(kind: ColourKind, id: &ThemeId, set: bool) -> Vec<(Word, SheetAction)> {
    let mut out = Vec::new();
    if kind == ColourKind::Accent {
        out.push((Word::Windows, change(kind, id, None, true)));
    }
    out.push((Word::Custom, SheetAction::OpenField(kind)));
    if set {
        out.push((Word::Reset, change(kind, id, None, false)));
    }
    out
}

/// Draws the controls of the row at `t` and returns the width they take from the right edge.
#[allow(clippy::cast_precision_loss)] // a few items
pub(super) fn draw(p: &mut Page, row: u8, t: f64, kind: ColourKind, facts: &SheetFacts) -> f64 {
    let id = &facts.settings.theme;
    let now = current(kind, facts);
    let (default, offered): (Rgb, &[Rgb]) = match kind {
        ColourKind::Accent => (facts.pack.flow_default, &facts.pack.swatches),
        ColourKind::Floor => (facts.pack.floor_default, &[]),
    };
    // The default square already stands for the pack colour: a swatch of it would repeat it.
    let swatches: Vec<Rgb> = offered.iter().copied().filter(|c| *c != default).collect();
    let words = words(kind, id, now != Current::Pack);
    let lang = p.lang;
    let caption = move |w: Word| {
        sheet_text(
            match w {
                Word::Windows => S::WordWindows,
                Word::Custom => S::WordCustom,
                Word::Reset => S::WordReset,
            },
            lang,
        )
    };
    let squares = swatches.len() + 1;
    let total = squares as f64 * SQUARE
        + SEPARATOR.0
        + (squares + words.len()) as f64 * GAP
        + 2.0 * (SEPARATOR_GAP - GAP)
        + words.iter().map(|(w, _)| word_w(caption(*w))).sum::<f64>();
    let mut line = Line {
        x: R - total,
        t,
        items: Vec::new(),
    };
    let default_action = change(kind, id, None, false);
    let on_default = now == Current::Pack || now == Current::Colour(default);
    line.square(p, default, on_default, default_action);
    line.separator(p);
    for &c in &swatches {
        let action = change(kind, id, Some(c), false);
        line.square(p, c, now == Current::Colour(c), action);
    }
    let in_swatches = matches!(now, Current::Colour(c) if c == default || swatches.contains(&c));
    for (word, action) in words {
        let filled = word == Word::Custom && matches!(now, Current::Colour(_)) && !in_swatches;
        let ring = word == Word::Windows && now == Current::Windows;
        let ink = if word == Word::Reset {
            Ink::Ink
        } else {
            Ink::Muted
        };
        line.word(p, caption(word), (filled, ring, ink), action);
    }
    for (k, item) in line.items.into_iter().enumerate() {
        let focus = FocusId::Row(row, u8::try_from(k).unwrap_or(u8::MAX));
        p.target(item.at, focus, item.action);
    }
    total
}
