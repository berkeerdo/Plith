//! The theme cards of the Look section (`docs/design/settings/r2/gorunum.md`, "Cards"): one card
//! per pack of the registry, laid out in slots of five. A card is the pack's whole open floor in
//! miniature, its name in mono and its blurb below.

use crate::draw::{Align, Ink, Node, Rect, TextStyle};
use crate::settings::change::SettingChange;
use crate::sheet::controls::{Page, rect, wrap_with};
use crate::sheet::layout::{R, X};
use crate::sheet::{FocusId, SheetAction, SheetFacts, ThemeCard};

pub mod art;
mod outline;

/// Cards per row.
const SLOTS: usize = 5;
/// Gap between slots, and between rows of cards.
const GAP: f64 = 8.0;
/// Width of one slot: five of them and four gaps fill the content column.
const SLOT_W: f64 = (R - X - 4.0 * GAP) / 5.0;
/// Padding of a card, bottom excepted.
const PAD: f64 = 6.0;
/// Padding under the blurb.
const PAD_BOTTOM: f64 = 8.0;
/// Corner radius of a card.
const RADIUS: f64 = 8.0;
/// Gap between the thumbnail and the name, and between the name and the blurb.
const STACK_GAP: f64 = 7.0;
/// Height of the name's text box.
const NAME_H: f64 = 14.0;
/// Distance between blurb lines: 11 DIP at a line height of 1.35.
const LINE_H: f64 = 14.85;
/// Estimated advance of one blurb character (sans 11), above the real average so that an
/// estimated line is never shorter than the drawn one.
const BLURB_ADVANCE: f64 = 5.6;

/// Width of the thumbnail in DIP: the card without its padding.
pub const CARD_THUMB_W: f64 = 87.2;
/// Height of the thumbnail in DIP: its width at the aspect 1240 : 694 of the open island.
pub const CARD_THUMB_H: f64 = 48.8;
/// Radius of the thumbnail's bottom corners in DIP: the island's corner at card scale. The top
/// corners are square.
pub const CARD_CORNER: f64 = 9.0;

/// The blurb broken into lines of the thumbnail's width. A word wider than the room keeps a line
/// of its own, and a long blurb wraps to a third line rather than being shortened.
#[must_use]
pub fn blurb_lines(blurb: &str) -> Vec<String> {
    wrap_with(blurb, CARD_THUMB_W, BLURB_ADVANCE)
}

/// Height of a card whose blurb takes `lines` lines.
#[allow(clippy::cast_precision_loss)] // a few lines
fn card_h(lines: usize) -> f64 {
    PAD + CARD_THUMB_H + STACK_GAP + NAME_H + STACK_GAP + lines as f64 * LINE_H + PAD_BOTTOM
}

/// The cards of `facts`, from `top`. Returns the height they take, rows of cards included.
#[allow(clippy::cast_precision_loss)] // a few cards
pub(super) fn build(p: &mut Page, facts: &SheetFacts, top: f64) -> f64 {
    let lines: Vec<Vec<String>> = facts.themes.iter().map(|c| blurb_lines(&c.blurb)).collect();
    let h = card_h(lines.iter().map(Vec::len).max().unwrap_or(0));
    let mut index = 0usize;
    for (row, cards) in facts.themes.chunks(SLOTS).enumerate() {
        let y = top + row as f64 * (h + GAP);
        for (slot, card) in cards.iter().enumerate() {
            let x = X + slot as f64 * (SLOT_W + GAP);
            let on = facts.settings.theme == card.id;
            card_at(p, card, &lines[index], rect(x, y, SLOT_W, h), on);
            let id = FocusId::Row(0, u8::try_from(index).unwrap_or(u8::MAX));
            let action = SheetAction::Change(SettingChange::Theme(card.id.clone()));
            p.target(rect(x, y, SLOT_W, h), id, action);
            index += 1;
        }
    }
    let rows = facts.themes.len().div_ceil(SLOTS);
    if rows == 0 {
        return 0.0;
    }
    rows as f64 * h + (rows - 1) as f64 * GAP
}

/// One card: the frame, the thumbnail, the name and the blurb.
fn card_at(p: &mut Page, card: &ThemeCard, blurb: &[String], at: Rect, on: bool) {
    let (frame, fill) = if on {
        (Ink::Ink, Ink::FloorHigh)
    } else {
        (Ink::Border, Ink::Floor)
    };
    p.nodes.push(Node::Fill {
        rect: at,
        radius: RADIUS,
        ink: frame,
    });
    p.nodes.push(Node::Fill {
        rect: rect(at.x + 1.0, at.y + 1.0, at.w - 2.0, at.h - 2.0),
        radius: RADIUS - 1.0,
        ink: fill,
    });
    let (x, mut y) = (at.x + PAD, at.y + PAD);
    let thumb = rect(x, y, CARD_THUMB_W, CARD_THUMB_H);
    p.nodes.push(Node::Image {
        rect: thumb,
        art: card.art,
    });
    p.nodes.push(outline::thumb_outline(thumb));
    y += CARD_THUMB_H + STACK_GAP;
    let name_ink = if on { Ink::Ink } else { Ink::Muted };
    p.text(
        rect(x, y, CARD_THUMB_W, NAME_H),
        &card.name,
        TextStyle::CardName,
        name_ink,
        Align::Start,
    );
    y += NAME_H + STACK_GAP;
    for line in blurb {
        p.text(
            rect(x, y, CARD_THUMB_W, LINE_H),
            line,
            TextStyle::CardBlurb,
            Ink::Faint,
            Align::Start,
        );
        y += LINE_H;
    }
}

#[cfg(test)]
mod tests;
