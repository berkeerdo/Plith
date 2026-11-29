//! Arming a recorder row suspends the hotkeys; every way it ends resumes them.

use super::field::target;
use super::*;
use plith_core::hotkey::{Hotkey, HotkeyId, Mods};

fn keys_view() -> (SheetFacts, SheetView, Vec<SheetTarget>) {
    let facts = facts(Settings::default());
    let view = SheetView {
        section: Section::Keys,
        ..SheetView::default()
    };
    let targets = sheet_build(&facts, &view).1;
    (facts, view, targets)
}

fn armed() -> (SheetFacts, SheetView, Vec<SheetTarget>) {
    let (facts, mut view, targets) = keys_view();
    let row = target(&targets, &SheetAction::Record(HotkeyId::Summon));
    let steps = route(click(&row), &facts, &mut view, &targets);
    assert_eq!(steps, vec![Step::Suspend, Step::Redraw]);
    assert_eq!(view.recording, Some(HotkeyId::Summon));
    let targets = sheet_build(&facts, &view).1;
    (facts, view, targets)
}

fn chord(mods: Mods, vk: u16) -> SheetEvent {
    SheetEvent::Key(SheetKey::Chord { mods, vk })
}

#[test]
fn a_commit_applies_the_change_then_resumes() {
    let (facts, mut view, targets) = armed();
    let steps = route(chord(Mods::CTRL, 0x42), &facts, &mut view, &targets);
    let key = Hotkey::new(Mods::CTRL, 0x42);
    assert_eq!(
        steps,
        vec![
            Step::Change(SettingChange::Hotkey(HotkeyId::Summon, key)),
            Step::Resume,
            Step::Redraw
        ]
    );
    assert_eq!(view.recording, None);
}

#[test]
fn a_cancel_resumes_without_a_change() {
    let (facts, mut view, targets) = armed();
    let steps = route(
        SheetEvent::Key(SheetKey::Escape),
        &facts,
        &mut view,
        &targets,
    );
    assert_eq!(steps, vec![Step::Resume, Step::Redraw]);
    assert_eq!(view.recording, None);
}

#[test]
fn a_click_on_another_row_disarms_and_resumes() {
    let (facts, mut view, targets) = armed();
    let other = target(&targets, &SheetAction::Record(HotkeyId::Dimmer));
    let steps = route(click(&other), &facts, &mut view, &targets);
    assert_eq!(steps.first(), Some(&Step::Resume));
    assert!(steps.contains(&Step::Suspend), "the new row arms");
    assert_eq!(view.recording, Some(HotkeyId::Dimmer));
}

#[test]
fn a_click_on_a_section_disarms_and_resumes() {
    let (facts, mut view, targets) = armed();
    let general = target(&targets, &SheetAction::Section(Section::General));
    let steps = route(click(&general), &facts, &mut view, &targets);
    assert_eq!(steps.first(), Some(&Step::Resume));
    assert_eq!(view.recording, None);
    assert_eq!(view.section, Section::General);
}

#[test]
fn a_click_on_empty_space_disarms_and_resumes() {
    let (facts, mut view, targets) = armed();
    let steps = route(SheetEvent::Click(1.0, 1.0), &facts, &mut view, &targets);
    assert_eq!(steps.first(), Some(&Step::Resume));
    assert_eq!(view.recording, None);
}

#[test]
fn losing_activation_disarms_and_resumes() {
    let (facts, mut view, targets) = armed();
    let steps = route(SheetEvent::Deactivated, &facts, &mut view, &targets);
    assert_eq!(steps, vec![Step::Resume, Step::Redraw]);
    assert_eq!(view.recording, None);
}

#[test]
fn closing_disarms_and_resumes_before_it_closes() {
    let (facts, mut view, targets) = armed();
    let steps = route(SheetEvent::Closed, &facts, &mut view, &targets);
    assert_eq!(steps, vec![Step::Resume, Step::Close]);
    assert_eq!(view.recording, None);
}

#[test]
fn deactivation_with_nothing_armed_stays_quiet() {
    let (facts, mut view, targets) = keys_view();
    let steps = route(SheetEvent::Deactivated, &facts, &mut view, &targets);
    assert!(steps.is_empty());
}
