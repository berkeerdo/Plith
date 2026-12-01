//! The dropdown: a closed box showing the pick and, open, a menu drawn over the rows below.
//!
//! Only one overlay may be open at a time (`SheetView::open_list` now, a colour field later), so
//! opening one clears the state of the others. While the menu is open it is modal: the targets
//! are its items and one scrim over the window that closes it.

use super::controls::{Page, Word, rect};
use super::layout::R;
use super::{
    FocusId, KeyOutcome, SHEET_H, SHEET_W, SheetAction, SheetFacts, SheetKey, SheetTarget,
    SheetView, sheet_build,
};
use crate::draw::{Align, Ink, Node, TextStyle, Trim};
use crate::settings::change::SettingChange;

/// Width of the closed box.
pub(super) const BOX_W: f64 = 168.0;
/// Height of the closed box.
const BOX_H: f64 = 32.0;
/// Width of the open menu.
const MENU_W: f64 = 200.0;
/// Padding inside the menu around its items.
const MENU_PAD: f64 = 4.0;
/// Height of one menu item.
const ITEM_H: f64 = 30.0;
/// Side padding inside the box and the items.
const SIDE: f64 = 10.0;
/// Estimated advance of one character of the picked name.
const NAME_ADVANCE: f64 = 7.4;
/// Estimated advance of one character of the muted note.
const NOTE_ADVANCE: f64 = 6.6;
/// Row index that marks the scrim target.
const SCRIM_ROW: u8 = u8::MAX;

/// The closed box of `row` at `t`: the picked name, a muted note beside it and a chevron. When
/// `open`, the menu of `items` goes into the overlay, drawn after every row.
#[allow(clippy::cast_precision_loss)] // a few characters
pub(super) fn dropdown(
    p: &mut Page,
    row: u8,
    t: f64,
    (shown, note): (&str, &str),
    open: bool,
    items: Vec<Word>,
) {
    let b = rect(R - BOX_W, t + 12.0, BOX_W, BOX_H);
    p.bordered(b, 6.0, true);
    let chevron_x = b.x + b.w - SIDE - 3.0;
    // A long name is cut at the chevron by the text's own trim, not allowed to run past it.
    let name_w = (shown.chars().count() as f64 * NAME_ADVANCE).min(chevron_x - 8.0 - (b.x + SIDE));
    p.text(
        rect(b.x + SIDE, b.y + 7.0, name_w, 18.0),
        shown,
        TextStyle::Name,
        Ink::Ink,
        Align::Start,
    );
    let note_x = b.x + SIDE + name_w + 6.0;
    let note_w = note.chars().count() as f64 * NOTE_ADVANCE;
    if !note.is_empty() && note_x + note_w <= chevron_x - 8.0 {
        p.text(
            rect(note_x, b.y + 9.0, note_w, 16.0),
            note,
            TextStyle::Body,
            Ink::Muted,
            Align::Start,
        );
    }
    let cy = b.y + BOX_H / 2.0;
    p.nodes.push(Node::Stroke {
        points: vec![
            (chevron_x - 3.0, cy - 1.5),
            (chevron_x, cy + 1.5),
            (chevron_x + 3.0, cy - 1.5),
        ],
        width: 1.5,
        ink: Ink::Muted,
        dashed: false,
    });
    p.targets.push(SheetTarget {
        rect: b,
        id: FocusId::Row(row, 0),
        action: SheetAction::OpenList(row),
    });
    if open {
        menu(p, row, (b.x + b.w, b.y + BOX_H + 4.0), items);
    }
}

/// The menu with its right edge at `at.0` and its top at `at.1`, into the overlay.
#[allow(clippy::cast_precision_loss)] // a handful of items
fn menu(p: &mut Page, row: u8, at: (f64, f64), items: Vec<Word>) {
    let h = 2.0 * MENU_PAD + items.len() as f64 * ITEM_H;
    let m = rect(at.0 - MENU_W, at.1, MENU_W, h);
    p.over.push(Node::Fill {
        rect: m,
        radius: 8.0,
        ink: Ink::Track,
    });
    p.over.push(Node::Fill {
        rect: rect(m.x + 1.0, m.y + 1.0, m.w - 2.0, m.h - 2.0),
        radius: 7.0,
        ink: Ink::FloorHigh,
    });
    for (i, item) in items.into_iter().enumerate() {
        let r = rect(
            m.x + MENU_PAD,
            m.y + MENU_PAD + i as f64 * ITEM_H,
            MENU_W - 2.0 * MENU_PAD,
            ITEM_H,
        );
        let ink = if item.on { Ink::Ink } else { Ink::Muted };
        if item.on {
            p.over.push(Node::Fill {
                rect: r,
                radius: 4.0,
                ink: Ink::Border,
            });
            let (cx, cy) = (r.x + r.w - SIDE - 9.0, r.y + ITEM_H / 2.0);
            p.over.push(Node::Stroke {
                points: vec![(cx, cy), (cx + 3.0, cy + 3.0), (cx + 9.0, cy - 4.0)],
                width: 1.5,
                ink: Ink::Ink,
                dashed: false,
            });
        }
        p.over.push(Node::Text {
            rect: rect(r.x + SIDE, r.y + 6.0, r.w - 2.0 * SIDE - 14.0, 18.0),
            text: item.text.as_str().into(),
            style: TextStyle::Name,
            ink,
            align: Align::Start,
            trim: Trim::End,
        });
        p.over_targets.push(SheetTarget {
            rect: r,
            id: FocusId::Row(row, u8::try_from(i).unwrap_or(u8::MAX)),
            action: item.action,
        });
    }
}

/// The targets of an open menu: its items, then a scrim over the window that closes it.
pub(super) fn modal(mut items: Vec<SheetTarget>) -> Vec<SheetTarget> {
    items.push(SheetTarget {
        rect: rect(0.0, 0.0, SHEET_W, SHEET_H),
        id: FocusId::Row(SCRIM_ROW, 0),
        action: SheetAction::CloseList,
    });
    items
}

/// Opens the list of `row` with focus on the picked item. Any other overlay state is cleared
/// here: the colour field closes, its pick stays.
pub fn open_list(facts: &SheetFacts, view: &mut SheetView, row: u8) {
    view.open_list = Some(row);
    view.colour_field = None;
    let targets = sheet_build(facts, view).1;
    view.focus = targets
        .iter()
        .find(|t| is_pick(facts, &t.action) && matches!(t.id, FocusId::Row(r, _) if r == row))
        .map(|t| t.id)
        .or(Some(FocusId::Row(row, 0)));
}

/// Whether `action` picks the entry that the settings select now: the language or the pin.
fn is_pick(facts: &SheetFacts, action: &SheetAction) -> bool {
    match action {
        SheetAction::Change(SettingChange::Lang(l)) => *l == facts.settings.lang,
        SheetAction::Change(c @ SettingChange::Pin { .. }) => super::pin_row::selected(facts, c),
        SheetAction::Change(c @ SettingChange::Monitor { .. }) => {
            super::display_row::selected(facts, c)
        }
        _ => false,
    }
}

/// Closes the open list, if any, and puts focus back on its box.
pub fn close_list(view: &mut SheetView) {
    if let Some(row) = view.open_list.take() {
        view.focus = Some(FocusId::Row(row, 0));
    }
}

/// A key while the list is open: arrows move, Enter or Space picks, Escape closes.
pub(super) fn on_list_key(
    view: &mut SheetView,
    targets: &[SheetTarget],
    key: &SheetKey,
) -> KeyOutcome {
    let items: Vec<&SheetTarget> = targets
        .iter()
        .filter(|t| matches!(t.id, FocusId::Row(r, _) if Some(r) == view.open_list))
        .filter(|t| matches!(t.action, SheetAction::Change(_)))
        .collect();
    let last = items.len().saturating_sub(1);
    let at = items.iter().position(|t| Some(t.id) == view.focus);
    let to = match (key, at) {
        (SheetKey::Escape, _) => return KeyOutcome::Act(SheetAction::CloseList),
        (SheetKey::Enter | SheetKey::Space, Some(i)) => {
            return KeyOutcome::Act(items[i].action.clone());
        }
        (SheetKey::Down, Some(i)) => (i + 1).min(last),
        (SheetKey::Up, Some(i)) => i.saturating_sub(1),
        (SheetKey::Down | SheetKey::Home, _) => 0,
        (SheetKey::Up | SheetKey::End, _) => last,
        _ => return KeyOutcome::Nothing,
    };
    match items.get(to) {
        Some(t) if Some(t.id) != view.focus => {
            view.focus = Some(t.id);
            KeyOutcome::Redraw
        }
        _ => KeyOutcome::Nothing,
    }
}

#[cfg(test)]
mod tests;
