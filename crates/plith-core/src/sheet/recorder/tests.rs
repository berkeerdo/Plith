use super::*;
use crate::draw::{Ink, Node};
use crate::hotkey::{Hotkey, Mods};
use crate::settings::parity::BrightnessStep;
use crate::sheet::tests::{facts, target_for, texts, view};
use crate::sheet::{FocusId, KeyOutcome, Section, SheetAction, on_key, sheet_build};

fn chord(mods: Mods, vk: u16) -> SheetKey {
    SheetKey::Chord { mods, vk }
}

fn armed(id: HotkeyId) -> SheetView {
    let mut v = view(Section::Keys);
    arm(&mut v, id);
    v
}

fn bound(mods: Mods, vk: u16) -> Hotkey {
    Hotkey::new(mods, vk).unwrap()
}

#[test]
fn chord_with_mod_commits() {
    let key = chord(Mods::CTRL | Mods::ALT, 0x42);
    assert_eq!(
        super::on_key(HotkeyId::Summon, &key),
        RecorderOutcome::Commit(SettingChange::Hotkey(
            HotkeyId::Summon,
            Some(bound(Mods::CTRL | Mods::ALT, 0x42))
        ))
    );
}

#[test]
fn bare_key_ignored() {
    let f = facts();
    let mut v = armed(HotkeyId::Summon);
    let out = on_key(&f, &mut v, chord(Mods::default(), 0x42));
    assert_eq!(out, KeyOutcome::Nothing);
    assert_eq!(v.recording, Some(HotkeyId::Summon));
}

#[test]
fn modifier_only_ignored() {
    let f = facts();
    let mut v = armed(HotkeyId::Brighter);
    let out = on_key(&f, &mut v, chord(Mods::CTRL, 0x11));
    assert_eq!(out, KeyOutcome::Nothing);
    assert_eq!(v.recording, Some(HotkeyId::Brighter));
}

#[test]
fn escape_cancels() {
    let f = facts();
    let mut v = armed(HotkeyId::Dimmer);
    assert_eq!(
        on_key(&f, &mut v, SheetKey::Escape),
        KeyOutcome::Recorded(None)
    );
    assert_eq!(v.recording, None);
}

#[test]
fn delete_and_backspace_clear() {
    for key in [SheetKey::Delete, SheetKey::Backspace] {
        let f = facts();
        let mut v = armed(HotkeyId::Brighter);
        let clear = SettingChange::Hotkey(HotkeyId::Brighter, None);
        assert_eq!(on_key(&f, &mut v, key), KeyOutcome::Recorded(Some(clear)));
        assert_eq!(v.recording, None);
    }
}

#[test]
fn arming_suspends_hotkeys() {
    let f = facts();
    let (_, targets) = sheet_build(&f, &view(Section::Keys));
    let click = target_for(&targets, &SheetAction::Record(HotkeyId::Summon));
    assert_eq!(click.id, FocusId::Row(0, 0));
    let mut v = view(Section::Keys);
    v.focus = Some(click.id);
    assert_eq!(
        on_key(&f, &mut v, SheetKey::Enter),
        KeyOutcome::Act(SheetAction::Record(HotkeyId::Summon))
    );
    arm(&mut v, HotkeyId::Summon);
    assert_eq!(v.recording, Some(HotkeyId::Summon));
}

#[test]
fn commit_ends_recording() {
    let f = facts();
    let mut v = armed(HotkeyId::Summon);
    let out = on_key(&f, &mut v, chord(Mods::CTRL | Mods::ALT, 0x42));
    let want = SettingChange::Hotkey(HotkeyId::Summon, Some(bound(Mods::CTRL | Mods::ALT, 0x42)));
    assert_eq!(out, KeyOutcome::Recorded(Some(want)));
    assert_eq!(v.recording, None);
}

#[test]
fn focus_loss_cancels() {
    let mut v = armed(HotkeyId::Dimmer);
    disarm(&mut v);
    assert_eq!(v.recording, None);
}

#[test]
fn tab_ignored_while_recording() {
    let f = facts();
    let mut v = armed(HotkeyId::Summon);
    assert_eq!(on_key(&f, &mut v, SheetKey::Tab), KeyOutcome::Nothing);
    assert_eq!(v.recording, Some(HotkeyId::Summon));
}

#[test]
fn armed_row_reads_press() {
    let f = facts();
    let (list, _) = sheet_build(&f, &armed(HotkeyId::Brighter));
    let all = texts(&list);
    assert!(all.iter().any(|t| t == "Tu\u{15f} kombinasyonuna bas"));
}

#[test]
fn unbound_and_bound_captions() {
    let mut f = facts();
    let (list, _) = sheet_build(&f, &view(Section::Keys));
    let unbound = texts(&list)
        .iter()
        .filter(|t| *t == "Atanmad\u{131}")
        .count();
    assert_eq!(unbound, HotkeyId::COUNT);
    f.settings.parity.summon = Some(bound(Mods::CTRL | Mods::ALT, 0x42));
    f.labels[0] = "Ctrl + Alt + B".into();
    let (list, _) = sheet_build(&f, &view(Section::Keys));
    assert!(texts(&list).iter().any(|t| t == "Ctrl + Alt + B"));
}

#[test]
fn taken_row_shows_status() {
    let mut f = facts();
    f.bound[1].1 = BoundRow::Taken;
    f.bound[2].1 = BoundRow::Failed;
    let (list, _) = sheet_build(&f, &view(Section::Keys));
    let all = texts(&list);
    let taken = "Ba\u{15f}ka bir uygulama kullan\u{131}yor";
    assert_eq!(all.iter().filter(|t| *t == taken).count(), 1);
    assert!(all.iter().any(|t| t == "Kaydedilemedi"));
}

#[test]
fn step_choice_offers_three() {
    let f = facts();
    let (list, targets) = sheet_build(&f, &view(Section::Keys));
    let steps = [
        (BrightnessStep::Five, "5"),
        (BrightnessStep::Ten, "10"),
        (BrightnessStep::Twenty, "20"),
    ];
    let marked = |rect| {
        list.nodes
            .iter()
            .any(|n| matches!(n, Node::Fill { rect: r, ink: Ink::Ink, .. } if *r == rect))
    };
    for (step, word) in steps {
        let t = target_for(&targets, &SheetAction::Change(SettingChange::Step(step)));
        assert!(texts(&list).iter().any(|s| s == word));
        assert_eq!(marked(t.rect), step == BrightnessStep::Ten, "{word}");
    }
}
