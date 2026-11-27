//! The Look section: the colour theme of the island and this window.

use super::SheetFacts;
use super::controls::Page;
use super::layout::FIRST_ROW;

pub(super) mod cards;

/// Space above the cards, under the first rule.
const CARDS_TOP: f64 = 14.0;
/// Space under the cards, above the next rule.
const CARDS_BELOW: f64 = 14.0;

pub(super) fn build(p: &mut Page, facts: &SheetFacts) {
    p.rule(FIRST_ROW);
    let top = FIRST_ROW + CARDS_TOP;
    let h = cards::build(p, facts, top);
    p.rule(top + h + CARDS_BELOW);
}

#[cfg(test)]
mod tests;
