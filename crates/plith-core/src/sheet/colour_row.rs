//! The Vurgu and Zemin rows of the Look section (`docs/design/settings/r2/gorunum.md`, "Vurgu
//! and Zemin rows"): the pack default, the swatches and the boxed words on the right, the label
//! and one line on the left. A colour the pack fixes keeps its row, dimmed, with the reason.

use super::SheetFacts;
use super::controls::{BODY_ADVANCE, HEAD_GAP, Page, rect, wrap_with};
use super::layout::{R, ROW, X};
use crate::draw::{Align, Ink, TextStyle};
use crate::lang::sheet::SheetText as S;
use crate::theme::solve::Shift;

pub mod facts;
mod pick;

/// Which colour a row picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColourKind {
    /// The accent of the flow and the marks.
    Accent,
    /// The floor of the island.
    Floor,
}

/// Row index of the Vurgu row in `FocusId::Row`; the cards are row 0.
pub(super) const ACCENT_ROW: u8 = 1;
/// Row index of the Zemin row in `FocusId::Row`.
pub(super) const FLOOR_ROW: u8 = 2;

/// Room of the label.
const LABEL_ROOM: f64 = 300.0;
/// Distance between wrapped lines of the sub line.
const LINE_STEP: f64 = 15.0;

/// The line under the label and how it is inked: the shift line or the refusal replaces the
/// plain sub line.
fn line(kind: ColourKind, facts: &SheetFacts) -> (S, Ink) {
    match kind {
        ColourKind::Accent => match facts.resolved.accent_shift {
            Shift::Kept => (S::SubAccent, Ink::Muted),
            Shift::Lighter => (S::ShiftLighter, Ink::Faint),
            Shift::Darker => (S::ShiftDarker, Ink::Faint),
            Shift::Fallback => (S::ShiftFallback, Ink::Faint),
        },
        ColourKind::Floor if facts.resolved.floor_refused => (S::FloorRefused, Ink::Faint),
        ColourKind::Floor => (S::SubFloor, Ink::Muted),
    }
}

/// One colour row at `t` (its top rule is the caller's): returns its height.
pub(super) fn colour_row(
    p: &mut Page,
    row: u8,
    t: f64,
    kind: ColourKind,
    facts: &SheetFacts,
) -> f64 {
    let (label, adjustable) = match kind {
        ColourKind::Accent => (S::RowAccent, facts.pack.flow_adjustable),
        ColourKind::Floor => (S::RowFloor, facts.pack.floor_adjustable),
    };
    if !adjustable {
        let reason = match kind {
            ColourKind::Accent => S::AccentFixed,
            ColourKind::Floor => S::FloorFixed,
        };
        return head(p, t, (label, Ink::Muted), (reason, Ink::Faint), 0.0);
    }
    let taken = pick::draw(p, row, t, kind, facts);
    head(p, t, (label, Ink::Ink), line(kind, facts), taken)
}

/// The label and the line of the row at `t`, the line wrapped clear of the `taken` DIP the
/// controls need at the right. Returns the row height.
fn head(p: &mut Page, t: f64, label: (S, Ink), line: (S, Ink), taken: f64) -> f64 {
    let room = if taken > 0.0 {
        R - taken - HEAD_GAP - X
    } else {
        R - X
    };
    let name = p.word(label.0);
    p.text(
        rect(X, t + 10.0, LABEL_ROOM.min(room), 18.0),
        name,
        TextStyle::Name,
        label.1,
        Align::Start,
    );
    let lines = wrap_with(p.word(line.0), room, BODY_ADVANCE);
    for (n, text) in lines.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // a few lines
        let dy = n as f64 * LINE_STEP;
        p.text(
            rect(X, t + 29.0 + dy, room, 16.0),
            text,
            TextStyle::Body,
            line.1,
            Align::Start,
        );
    }
    #[allow(clippy::cast_precision_loss)] // a few lines
    let need = 49.0 + (lines.len().saturating_sub(1)) as f64 * LINE_STEP;
    ROW.max(need)
}

#[cfg(test)]
mod tests;
