use super::*;
use crate::settings::serialize;

fn only(f: impl FnOnce(&mut Effects)) -> Effects {
    let mut e = Effects::default();
    f(&mut e);
    e
}

#[test]
fn apply_change_effects() {
    let cases = [
        (
            SettingChange::Look(IdleLook::Clock),
            only(|e| e.pill = true),
        ),
        (
            SettingChange::Span(RunSpan::Day),
            only(|e| e.welcome = true),
        ),
        (
            SettingChange::Head(HeadSlot::Empty),
            only(|e| e.welcome = true),
        ),
        (SettingChange::Plays(false), only(|e| e.welcome = true)),
        (
            SettingChange::Unit(TempUnit::F),
            only(|e| {
                e.welcome = true;
                e.pill = true;
            }),
        ),
        (
            SettingChange::OpenOn(OpenOn::LastPage),
            only(|e| e.welcome = true),
        ),
        (SettingChange::Weather(true), only(|e| e.weather = true)),
        (
            SettingChange::Location(LocationMode::Ip),
            only(|e| e.weather = true),
        ),
        (
            SettingChange::City("Ankara".to_string()),
            only(|e| e.weather = true),
        ),
        (
            SettingChange::Lang(LangChoice::Code("tr".to_string())),
            only(|e| e.lang = true),
        ),
        (SettingChange::Osd(false), only(|e| e.osd = true)),
        (
            SettingChange::Theme(ThemeId::parse("york").unwrap()),
            only(|e| e.theme = true),
        ),
        (
            SettingChange::Flyout(FlyoutPref::Hide),
            only(|e| e.osd = true),
        ),
    ];
    for (change, expected) in cases {
        let mut s = Settings::default();
        let label = format!("{change:?}");
        assert_eq!(apply_change(&mut s, change), expected, "{label}");
    }
}

#[test]
fn applying_the_current_value_changes_nothing() {
    let current = Settings::default();
    let same = [
        SettingChange::Look(current.look),
        SettingChange::Span(current.span),
        SettingChange::Head(current.head),
        SettingChange::Plays(current.plays),
        SettingChange::Weather(current.weather),
        SettingChange::Location(current.location),
        SettingChange::City(current.city.clone()),
        SettingChange::Unit(current.unit),
        SettingChange::OpenOn(current.open_on),
        SettingChange::Lang(current.lang.clone()),
        SettingChange::Osd(current.osd),
        SettingChange::Flyout(current.flyout),
        SettingChange::Theme(current.theme.clone()),
        SettingChange::UpdateCheck(current.update_check),
    ];
    for change in same {
        let mut s = Settings::default();
        assert_eq!(apply_change(&mut s, change), Effects::default());
        assert_eq!(s, current);
    }
}

#[test]
fn a_change_is_stored() {
    let mut s = Settings::default();
    apply_change(&mut s, SettingChange::Osd(false));
    apply_change(&mut s, SettingChange::City("Izmir".to_string()));
    assert!(!s.osd);
    assert_eq!(s.city, "Izmir");
}

#[test]
fn update_check_change_flips_the_service() {
    let mut s = Settings::default();
    let effects = apply_change(&mut s, SettingChange::UpdateCheck(false));
    assert_eq!(effects, only(|e| e.update = true));
    assert!(!s.update_check);
}

fn gece() -> ThemeId {
    ThemeId::gece()
}

#[test]
fn accent_change_sets_theme_effect() {
    let mut s = Settings::default();
    let pick = AccentPick::Colour(Rgb([0x7F, 0xD4, 0xFF]));
    let effects = apply_change(&mut s, SettingChange::Accent(gece(), Some(pick)));
    assert_eq!(effects, only(|e| e.theme = true));
    assert_eq!(s.accents.get(&gece()), Some(&pick));
    let effects = apply_change(&mut s, SettingChange::Accent(gece(), Some(pick)));
    assert_eq!(effects, Effects::default());
    let effects = apply_change(&mut s, SettingChange::Floor(gece(), Some(Rgb([1, 2, 3]))));
    assert_eq!(effects, only(|e| e.theme = true));
    assert_eq!(s.floors.get(&gece()), Some(&Rgb([1, 2, 3])));
}

#[test]
fn accent_reset_removes_key() {
    let mut s = Settings::default();
    apply_change(
        &mut s,
        SettingChange::Accent(gece(), Some(AccentPick::Windows)),
    );
    apply_change(&mut s, SettingChange::Floor(gece(), Some(Rgb([1, 2, 3]))));
    assert_eq!(
        apply_change(&mut s, SettingChange::Accent(gece(), None)),
        only(|e| e.theme = true)
    );
    assert_eq!(
        apply_change(&mut s, SettingChange::Floor(gece(), None)),
        only(|e| e.theme = true)
    );
    assert!(s.accents.is_empty() && s.floors.is_empty());
    assert!(!serialize(&s).contains("accent."));
    // Resetting what is not set changes nothing.
    assert_eq!(
        apply_change(&mut s, SettingChange::Accent(gece(), None)),
        Effects::default()
    );
}

fn combo(text: &str) -> Option<Hotkey> {
    Hotkey::parse(text)
}

#[test]
fn hotkey_change_sets_flag() {
    let mut s = Settings::default();
    let change = SettingChange::Hotkey(HotkeyId::Summon, combo("ctrl+alt+i"));
    assert_eq!(apply_change(&mut s, change), only(|e| e.hotkeys = true));
    assert_eq!(s.parity.summon, combo("ctrl+alt+i"));
}

#[test]
fn same_combo_moves_to_newer_row() {
    let mut s = Settings::default();
    let first = SettingChange::Hotkey(HotkeyId::Summon, combo("ctrl+alt+b"));
    apply_change(&mut s, first);
    let second = SettingChange::Hotkey(HotkeyId::Brighter, combo("ctrl+alt+b"));
    assert!(apply_change(&mut s, second).hotkeys);
    assert_eq!(s.parity.summon, None);
    assert_eq!(s.parity.brighter, combo("ctrl+alt+b"));
}

#[test]
fn pin_change_sets_flag() {
    let mut s = Settings::default();
    let change = SettingChange::Pin {
        id: "dev1".to_owned(),
        name: "DAC".to_owned(),
    };
    assert_eq!(apply_change(&mut s, change), only(|e| e.pin = true));
    assert_eq!(s.parity.pin_id, "dev1");
    assert_eq!(s.parity.pin_name, "DAC");
}

#[test]
fn step_change_reports_save_only() {
    let mut s = Settings::default();
    let fx = apply_change(&mut s, SettingChange::Step(BrightnessStep::Five));
    assert_eq!(fx, only(|e| e.step = true));
    assert_eq!(s.parity.step, BrightnessStep::Five);
    let again = apply_change(&mut s, SettingChange::Step(BrightnessStep::Five));
    assert_eq!(again, Effects::default());
}

#[test]
fn unchanged_value_sets_nothing() {
    let mut s = Settings::default();
    let bind = SettingChange::Hotkey(HotkeyId::Dimmer, combo("ctrl+alt+d"));
    apply_change(&mut s, bind.clone());
    assert_eq!(apply_change(&mut s, bind), Effects::default());
    let pin = SettingChange::Pin {
        id: String::new(),
        name: String::new(),
    };
    assert_eq!(apply_change(&mut s, pin), Effects::default());
}

#[test]
fn game_toggle_and_remove() {
    let mut s = Settings::default();
    let on = apply_change(&mut s, SettingChange::GameToggle("Game.exe".into()));
    assert_eq!(on, only(|e| e.games = true));
    assert!(s.games.contains("game.exe"));
    let off = apply_change(&mut s, SettingChange::GameToggle("game.exe".into()));
    assert_eq!(off, only(|e| e.games = true));
    assert!(!s.games.contains("game.exe"));
    apply_change(&mut s, SettingChange::GameToggle("a.exe".into()));
    let gone = apply_change(&mut s, SettingChange::GameRemove("A.EXE".into()));
    assert_eq!(gone, only(|e| e.games = true));
    assert_eq!(s.games.iter().count(), 0);
    let nothing = apply_change(&mut s, SettingChange::GameRemove("a.exe".into()));
    assert_eq!(nothing, Effects::default());
    let unstorable = apply_change(&mut s, SettingChange::GameToggle("a|b".into()));
    assert_eq!(unstorable, Effects::default());
}
