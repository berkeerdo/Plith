//! The shortcuts section: four recorder rows and the brightness step.
//!
//! A recorder row looks like a button row: the combination (or `Atanmadi`, or the prompt while
//! armed) in a box at the right edge, a status line under the label when the last registration
//! was taken by another app or failed.

use super::controls::{Page, button_w, choice_w, rect, word};
use super::layout::{FIRST_ROW, R, ROW};
use super::recorder::BoundRow;
use super::{FocusId, SheetAction, SheetFacts, SheetView};
use crate::draw::{Align, Ink, TextStyle};
use crate::hotkey::HotkeyId;
use crate::lang::sheet::SheetText as S;
use crate::settings::change::SettingChange;
use crate::settings::parity::BrightnessStep;

/// The row index of the step choice; the rows before it are the recorders.
#[allow(clippy::cast_possible_truncation)] // four ids
const STEP_ROW: u8 = HotkeyId::COUNT as u8;

const ROWS: [(HotkeyId, S); HotkeyId::COUNT] = [
    (HotkeyId::Summon, S::RowSummon),
    (HotkeyId::Brighter, S::RowBrighter),
    (HotkeyId::Dimmer, S::RowDimmer),
    (HotkeyId::Game, S::RowGameKey),
];

const STEPS: [(BrightnessStep, &str); 3] = [
    (BrightnessStep::Five, "5"),
    (BrightnessStep::Ten, "10"),
    (BrightnessStep::Twenty, "20"),
];

pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView) {
    let mut t = FIRST_ROW;
    p.rule(t);
    for (i, (id, label)) in (0u8..).zip(ROWS) {
        t += recorder_row(p, facts, view, (i, id, label), t);
        p.rule(t);
    }
    let current = facts.settings.parity.step;
    let words: Vec<_> = STEPS
        .into_iter()
        .map(|(step, text)| word(text, step == current, SettingChange::Step(step)))
        .collect();
    let h = p.head_beside(t, p.word(S::RowStep), None, true, choice_w(&words));
    p.choice(STEP_ROW, t, words, true);
    t += h;
    p.rule(t);
}

fn status(facts: &SheetFacts, id: HotkeyId) -> BoundRow {
    facts
        .bound
        .iter()
        .find(|(i, _)| *i == id)
        .map_or(BoundRow::Ok, |(_, s)| *s)
}

fn recorder_row(
    p: &mut Page,
    facts: &SheetFacts,
    view: &SheetView,
    (row, id, label): (u8, HotkeyId, S),
    top: f64,
) -> f64 {
    let armed = view.recording == Some(id);
    let caption = if armed {
        p.word(S::KeyPress)
    } else if facts.settings.parity.hotkey(id).is_some()
        && !facts.labels[usize::from(row)].is_empty()
    {
        facts.labels[usize::from(row)].as_str()
    } else {
        p.word(S::KeyUnbound)
    };
    let note = match status(facts, id) {
        BoundRow::Taken => Some(p.word(S::KeyTaken)),
        BoundRow::Failed => Some(p.word(S::KeyFailed)),
        BoundRow::Ok | BoundRow::Unbound if id == HotkeyId::Game => Some(p.word(S::SubGameKey)),
        BoundRow::Ok | BoundRow::Unbound => None,
    };
    let width = button_w(caption);
    let height = p.head_beside(top, p.word(label), note, true, width);
    let frame = rect(R - width, top + 13.0, width, 30.0);
    p.bordered(frame, 6.0, true);
    let ink = if armed { Ink::Ink } else { Ink::Muted };
    p.text(
        rect(frame.x + 1.0, top + 20.0, width - 2.0, 16.0),
        caption,
        TextStyle::Name,
        ink,
        Align::Center,
    );
    p.target(frame, FocusId::Row(row, 0), SheetAction::Record(id));
    height.max(ROW)
}
