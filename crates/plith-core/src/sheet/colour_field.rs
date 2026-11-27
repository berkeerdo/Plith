//! The custom colour field under a Vurgu or Zemin row (`docs/design/settings/r2/gorunum.md`,
//! "Özel field"): the saturation and lightness square, the hue strip, the hex box and the hint.
//!
//! The field applies live: a press or drag on the square or the strip is a `SettingChange` the
//! window applies at once. Escape closes it and puts the pick it found back. The art of the
//! square and the strip is delivered by the app (`art`); the display list only names it.

use super::colour_row::ColourKind;
use super::controls::{BODY_ADVANCE, Page, rect, wrap_with};
use super::field::TextField;
use super::layout::{R, X};
use super::{FocusId, SheetAction, SheetFacts, SheetTarget, SheetView};
use crate::draw::{Align, Ink, Node, Rect, TextStyle};
use crate::lang::sheet::SheetText as S;
use crate::settings::change::SettingChange;
use crate::theme::colour::{Backdrop, Rgb};
use crate::theme::field::{HUE_STRIP_ART, hsl_of, pick_at, sl_art_id};
use crate::theme::registry::AccentPick;

pub mod art;
mod draw;
pub(super) mod keys;

/// Row index of the field's controls in `FocusId::Row`: the square, the strip, the hex box.
pub(super) const FIELD_ROW: u8 = 3;
/// The focus of the hex box.
pub(super) const HEX_FOCUS: FocusId = FocusId::Row(FIELD_ROW, 2);
/// Size of the square in DIP.
pub const SQUARE: (f64, f64) = (200.0, 100.0);
/// Size of the hue strip in DIP.
pub const STRIP: (f64, f64) = (200.0, 12.0);
/// Space above the content, under the rule.
const PAD_TOP: f64 = 12.0;
/// Space under the content.
const PAD_BOTTOM: f64 = 14.0;
/// Gap between the two columns.
const COLUMN_GAP: f64 = 18.0;
/// Gap between the items of a column.
const GAP: f64 = 8.0;
/// Size of the hex box.
const HEX_BOX: (f64, f64) = (120.0, 28.0);
/// Distance between wrapped hint lines.
const LINE_STEP: f64 = 15.0;

/// What a press on the field's art drags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldPart {
    /// The saturation and lightness square.
    Square,
    /// The hue strip.
    Strip,
}

/// The open custom colour field.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldState {
    /// Which row it belongs to.
    pub kind: ColourKind,
    /// The hue in degrees, kept apart from the colour so that a grey keeps its hue.
    pub hue: f64,
    /// HSL saturation, 0 to 1.
    pub s: f64,
    /// HSL lightness, 0 to 1.
    pub l: f64,
    /// The hex box: the text being typed, `#RRGGBB` when it shows the colour.
    pub hex: TextField,
    /// The pick the row had when the field opened; Escape puts it back.
    pub before: Option<AccentPick>,
    /// The part being dragged, between a press and the release.
    pub drag: Option<FieldPart>,
}

impl FieldState {
    /// The colour the field shows now.
    #[must_use]
    pub fn colour(&self) -> Rgb {
        pick_at(self.hue, self.s, self.l)
    }

    /// Moves the field to `colour`; a grey keeps the hue it had.
    fn show(&mut self, colour: Rgb) {
        let (hue, s, l) = hsl_of(colour);
        if s > 0.0 && l > 0.0 && l < 1.0 {
            self.hue = hue;
        }
        (self.s, self.l) = (s, l);
        self.hex.load(&colour.to_hex());
    }
}

/// The pick of `kind` in `facts` as the field stores it.
fn pick_of(kind: ColourKind, facts: &SheetFacts) -> Option<AccentPick> {
    match kind {
        ColourKind::Accent => facts.picks.0,
        ColourKind::Floor => facts.picks.1.map(AccentPick::Colour),
    }
}

/// The colour a row shows when nothing is picked: the pack's own.
fn default_of(kind: ColourKind, facts: &SheetFacts) -> Rgb {
    match kind {
        ColourKind::Accent => facts.pack.flow_default,
        ColourKind::Floor => facts.pack.floor_default,
    }
}

/// The setting change that makes `pick` the pick of `kind` on the active theme.
pub(super) fn change_of(
    facts: &SheetFacts,
    kind: ColourKind,
    pick: Option<AccentPick>,
) -> SettingChange {
    let id = facts.settings.theme.clone();
    match kind {
        ColourKind::Accent => SettingChange::Accent(id, pick),
        ColourKind::Floor => SettingChange::Floor(
            id,
            match pick {
                Some(AccentPick::Colour(c)) => Some(c),
                _ => None,
            },
        ),
    }
}

/// What the greying of the square is measured against: the pack's floor for an accent, nothing
/// for a floor (a floor has no backdrop to be read on).
pub(super) fn backdrop_of(kind: ColourKind, facts: &SheetFacts) -> Backdrop {
    match kind {
        ColourKind::Accent => facts.pack.backdrop.clone(),
        ColourKind::Floor => Backdrop::Flat { lums: Vec::new() },
    }
}

/// Opens the field of `kind`, closing the list (only one overlay is open at a time). Opening the
/// field that is open closes it.
pub fn open_field(facts: &SheetFacts, view: &mut SheetView, kind: ColourKind) {
    view.open_list = None;
    if view.colour_field.as_ref().is_some_and(|f| f.kind == kind) {
        close_field(view);
        return;
    }
    let before = pick_of(kind, facts);
    let shown = match before {
        Some(AccentPick::Colour(c)) => c,
        _ => default_of(kind, facts),
    };
    let mut state = FieldState {
        kind,
        hue: 0.0,
        s: 0.0,
        l: 0.0,
        hex: TextField::default(),
        before,
        drag: None,
    };
    state.show(shown);
    view.colour_field = Some(state);
    view.focus = None;
}

/// Closes the field, if open. The pick stays as it is.
pub fn close_field(view: &mut SheetView) {
    if view.colour_field.take().is_some() {
        view.focus = None;
    }
}

/// Makes the open field follow a pick made elsewhere (a swatch, Windows, SIFIRLA, the hex box),
/// and closes it when the theme changes.
pub fn sync_field(facts: &SheetFacts, view: &mut SheetView, change: &SettingChange) {
    let Some(state) = view.colour_field.as_mut() else {
        return;
    };
    let shown = match (change, state.kind) {
        (SettingChange::Accent(_, Some(AccentPick::Colour(c))), ColourKind::Accent)
        | (SettingChange::Floor(_, Some(c)), ColourKind::Floor) => *c,
        (SettingChange::Accent(..), ColourKind::Accent)
        | (SettingChange::Floor(..), ColourKind::Floor) => default_of(state.kind, facts),
        (SettingChange::Theme(_), _) => return close_field(view),
        _ => return,
    };
    state.show(shown);
}

/// Where a drag of `part` is measured: the target of that part.
fn part_rect(targets: &[SheetTarget], part: FieldPart) -> Option<Rect> {
    targets
        .iter()
        .find(|t| t.action == SheetAction::Drag(part))
        .map(|t| t.rect)
}

/// Moves the field to the pointer at `(x, y)` while `part` is dragged and returns the live
/// change.
fn drag_to(
    facts: &SheetFacts,
    view: &mut SheetView,
    targets: &[SheetTarget],
    part: FieldPart,
    at: (f64, f64),
) -> Option<SettingChange> {
    let r = part_rect(targets, part)?;
    let state = view.colour_field.as_mut()?;
    let across = ((at.0 - r.x) / r.w).clamp(0.0, 1.0);
    match part {
        FieldPart::Square => {
            state.s = across;
            state.l = 1.0 - ((at.1 - r.y) / r.h).clamp(0.0, 1.0);
        }
        FieldPart::Strip => state.hue = (across * 360.0).min(359.99),
    }
    let colour = state.colour();
    state.hex.load(&colour.to_hex());
    let kind = state.kind;
    Some(change_of(facts, kind, Some(AccentPick::Colour(colour))))
}

/// The left button went down at `at`: starts a drag when it hit the square or the strip and
/// returns the live change.
pub fn pointer_down(
    facts: &SheetFacts,
    view: &mut SheetView,
    targets: &[SheetTarget],
    at: (f64, f64),
) -> Option<SettingChange> {
    view.colour_field.as_ref()?;
    let part = [FieldPart::Square, FieldPart::Strip]
        .into_iter()
        .find(|part| {
            part_rect(targets, *part)
                .is_some_and(|r| at.0 >= r.x && at.0 < r.x + r.w && at.1 >= r.y && at.1 < r.y + r.h)
        })?;
    view.focus = None;
    let change = drag_to(facts, view, targets, part, at)?;
    if let Some(state) = view.colour_field.as_mut() {
        state.drag = Some(part);
    }
    Some(change)
}

/// The pointer moved to `at`: the live change while a drag is on.
pub fn pointer_move(
    facts: &SheetFacts,
    view: &mut SheetView,
    targets: &[SheetTarget],
    at: (f64, f64),
) -> Option<SettingChange> {
    let part = view.colour_field.as_ref()?.drag?;
    drag_to(facts, view, targets, part, at)
}

/// Whether a drag is on.
#[must_use]
pub fn dragging(view: &SheetView) -> bool {
    view.colour_field.as_ref().is_some_and(|f| f.drag.is_some())
}

/// The left button was released: the drag ends. True when one was on.
pub fn pointer_up(view: &mut SheetView) -> bool {
    view.colour_field
        .as_mut()
        .is_some_and(|f| f.drag.take().is_some())
}

/// Loads the hex box with the colour shown and puts the caret at its end. Call it when the box
/// gets focus from a click; the keys do it themselves.
pub fn focus_hex(view: &mut SheetView) {
    if let Some(state) = view.colour_field.as_mut() {
        let text = state.colour().to_hex();
        state.hex.load(&text);
        view.caret_on = true;
    }
}

/// Builds the field with its top rule at `t` and returns its height.
pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView, t: f64) -> f64 {
    let Some(state) = view.colour_field.as_ref() else {
        return 0.0;
    };
    p.rule(t);
    let top = t + PAD_TOP;
    let square = rect(X, top, SQUARE.0, SQUARE.1);
    let strip = rect(X, top + SQUARE.1 + GAP, STRIP.0, STRIP.1);
    let backdrop = backdrop_of(state.kind, facts);
    p.nodes.push(Node::Image {
        rect: square,
        art: sl_art_id(state.hue, &backdrop),
    });
    p.nodes.push(Node::Image {
        rect: strip,
        art: HUE_STRIP_ART,
    });
    draw::knobs(p, state, (square, strip));
    p.target(
        square,
        FocusId::Row(FIELD_ROW, 0),
        SheetAction::Drag(FieldPart::Square),
    );
    p.target(
        strip,
        FocusId::Row(FIELD_ROW, 1),
        SheetAction::Drag(FieldPart::Strip),
    );
    let right_x = X + SQUARE.0 + COLUMN_GAP;
    let right_h = right_column(p, view, state, (right_x, top));
    let left_h = SQUARE.1 + GAP + STRIP.1;
    PAD_TOP + left_h.max(right_h) + PAD_BOTTOM
}

/// The hex box, the hint and the keys line; returns their height.
fn right_column(p: &mut Page, view: &SheetView, state: &FieldState, at: (f64, f64)) -> f64 {
    let (x, top) = at;
    let box_at = rect(x, top, HEX_BOX.0, HEX_BOX.1);
    draw::hex_box(p, view, state, box_at);
    p.target(box_at, HEX_FOCUS, SheetAction::FocusHex);
    let room = R - x;
    let hint = p.word(S::FieldHint);
    let mut y = top + HEX_BOX.1 + GAP;
    for line in wrap_with(hint, room, BODY_ADVANCE) {
        p.text(
            rect(x, y, room, 16.0),
            &line,
            TextStyle::Body,
            Ink::Muted,
            Align::Start,
        );
        y += LINE_STEP;
    }
    y += GAP - (LINE_STEP - 12.0);
    let keys = p.word(S::FieldKeys);
    p.text(
        rect(x, y, room, 14.0),
        keys,
        TextStyle::Label,
        Ink::Faint,
        Align::Start,
    );
    y + 12.0 - top
}

#[cfg(test)]
mod tests;
