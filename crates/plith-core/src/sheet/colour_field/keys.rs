//! Keys while the colour field is open: Escape gives the old pick back, and the hex box edits and
//! applies on Enter.

use super::{FieldState, HEX_FOCUS, change_of, close_field, pick_of};
use crate::sheet::{KeyOutcome, SheetAction, SheetFacts, SheetKey, SheetView};
use crate::theme::colour::Rgb;
use crate::theme::registry::AccentPick;

/// The most characters the hex box holds: `#RRGGBB`.
const HEX_MAX: usize = 7;

/// A full `#RRGGBB` or `RRGGBB`; anything shorter, longer or not hex is `None`.
fn parse_hex(text: &str) -> Option<Rgb> {
    let digits = text.trim().trim_start_matches('#');
    if digits.chars().count() != 6 {
        return None;
    }
    Rgb::parse(&format!("#{digits}"))
}

fn allowed(c: char) -> bool {
    c.is_ascii_hexdigit() || c == '#'
}

/// Escape: closes the field and puts the pick it found back, when it moved.
fn restore(facts: &SheetFacts, view: &mut SheetView) -> KeyOutcome {
    let Some(state) = view.colour_field.clone() else {
        return KeyOutcome::Nothing;
    };
    close_field(view);
    if pick_of(state.kind, facts) == state.before {
        return KeyOutcome::Redraw;
    }
    KeyOutcome::Act(SheetAction::Change(change_of(
        facts,
        state.kind,
        state.before,
    )))
}

/// Enter in the hex box: a full hex applies, anything else changes nothing.
fn apply(facts: &SheetFacts, view: &mut SheetView) -> KeyOutcome {
    let Some(state) = view.colour_field.as_mut() else {
        return KeyOutcome::Nothing;
    };
    let Some(colour) = parse_hex(&state.hex.text) else {
        return KeyOutcome::Nothing;
    };
    let kind = state.kind;
    // The field follows the pick when `act` syncs it; the text is shown upper case at once.
    state.hex.load(&colour.to_hex());
    KeyOutcome::Act(SheetAction::Change(change_of(
        facts,
        kind,
        Some(AccentPick::Colour(colour)),
    )))
}

/// The key as the hex box takes it, or `None` when it has no use for it.
fn filtered(key: &SheetKey, state: &FieldState) -> Option<SheetKey> {
    match key {
        SheetKey::Char(c) if allowed(*c) => {
            let room = state.hex.all || state.hex.text.chars().count() < HEX_MAX;
            room.then(|| key.clone())
        }
        SheetKey::Paste(text) => {
            let kept: String = text.chars().filter(|c| allowed(*c)).take(HEX_MAX).collect();
            (!kept.is_empty()).then_some(SheetKey::Paste(kept))
        }
        SheetKey::Char(_) | SheetKey::Space => None,
        other => Some(other.clone()),
    }
}

fn edit(view: &mut SheetView, key: &SheetKey) -> KeyOutcome {
    use crate::sheet::FieldOutcome as O;
    let Some(state) = view.colour_field.as_mut() else {
        return KeyOutcome::Nothing;
    };
    let Some(key) = filtered(key, state) else {
        return KeyOutcome::Nothing;
    };
    view.caret_on = true;
    let outcome = state.hex.edit(&key);
    if state.hex.text.chars().count() > HEX_MAX {
        state.hex.text = state.hex.text.chars().take(HEX_MAX).collect();
        state.hex.caret = state.hex.caret.min(HEX_MAX);
    }
    match outcome {
        O::Edited | O::Moved => KeyOutcome::Redraw,
        O::Copy(text) => KeyOutcome::Copy(text),
        O::Commit(_) | O::Cancel | O::Ignored => KeyOutcome::Nothing,
    }
}

/// A key while the field is open: `None` when the usual keys handle it (Tab, the arrows of a
/// focused swatch, Enter on a focused word).
pub(in crate::sheet) fn on_key(
    facts: &SheetFacts,
    view: &mut SheetView,
    key: &SheetKey,
) -> Option<KeyOutcome> {
    view.colour_field.as_ref()?;
    if *key == SheetKey::Escape {
        return Some(restore(facts, view));
    }
    if view.focus != Some(HEX_FOCUS) {
        return None;
    }
    match key {
        SheetKey::Tab | SheetKey::BackTab => None,
        SheetKey::Enter => Some(apply(facts, view)),
        _ => Some(edit(view, key)),
    }
}
