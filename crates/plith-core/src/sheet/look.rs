//! The Look section: the colour theme of the island and this window.

use super::colour_field;
use super::colour_row::{ACCENT_ROW, ColourKind, FLOOR_ROW, colour_row};
use super::controls::Page;
use super::layout::FIRST_ROW;
use super::{SheetFacts, SheetView};

pub(super) mod cards;

/// Space above the cards, under the first rule.
const CARDS_TOP: f64 = 14.0;
/// Space under the cards, above the next rule.
const CARDS_BELOW: f64 = 14.0;

pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView) {
    p.rule(FIRST_ROW);
    let top = FIRST_ROW + CARDS_TOP;
    let h = cards::build(p, facts, top);
    let mut y = top + h + CARDS_BELOW;
    for (row, kind) in [
        (ACCENT_ROW, ColourKind::Accent),
        (FLOOR_ROW, ColourKind::Floor),
    ] {
        p.rule(y);
        y += colour_row(p, row, y, kind, facts);
        if view.colour_field.as_ref().is_some_and(|f| f.kind == kind) {
            y += colour_field::build(p, facts, view, y);
        }
    }
}

#[cfg(test)]
mod tests;
