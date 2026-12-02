use super::super::tests::app_with;
use super::*;
use plith_core::hotkey::HotkeyId;
use plith_core::presence::{Hint, Island};
use plith_core::settings::parity::BrightnessStep;
use plith_shell::ShellEvent;

fn windowed(exe: &str) -> ForegroundFacts {
    ForegroundFacts {
        exe: Some(exe.to_owned()),
        same_monitor: true,
        report_us: 1,
        ..ForegroundFacts::default()
    }
}

fn press(app: &mut App) {
    app.on_event(ShellEvent::Hotkey(HotkeyId::Game));
}

fn log_of(app: App, path: &str) -> String {
    // The log writes on its own thread: closing it flushes every line.
    drop(app);
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn the_key_lists_the_app_in_front_and_it_goes_away() {
    let (mut app, _, log) = app_with(Some(31), BrightnessStep::Ten);
    app.attach_foreground(|| windowed("Game.exe"));
    app.on_event(ShellEvent::Foreground(windowed("Game.exe")));
    assert!(!app.mailbox.latest().scene.suppression.away);
    press(&mut app);
    assert!(app.settings.games.contains("game.exe"));
    // The toggle shows its line first, then the hint timer settles the island away.
    assert!(matches!(app.island_now(), Island::Hint(_)));
    app.on_hint_tick();
    assert_eq!(*app.island_now(), Island::Away);
    assert!(app.mailbox.latest().scene.suppression.away);
    assert!(log_of(app, &log).contains("hotkey: game Game.exe listed"));
}

#[test]
fn the_key_again_removes_it_and_the_island_returns() {
    let (mut app, _, _) = app_with(Some(32), BrightnessStep::Ten);
    app.attach_foreground(|| windowed("game.exe"));
    app.on_event(ShellEvent::Foreground(windowed("game.exe")));
    press(&mut app);
    app.on_hint_tick();
    press(&mut app);
    assert!(!app.settings.games.contains("game.exe"));
    app.on_hint_tick();
    assert_eq!(*app.island_now(), Island::Shown);
    assert!(!app.mailbox.latest().scene.suppression.away);
}

#[test]
fn removing_from_settings_in_front_classifies_again() {
    let (mut app, _, _) = app_with(Some(33), BrightnessStep::Ten);
    app.settings.games.toggle("game.exe");
    app.on_event(ShellEvent::Foreground(windowed("game.exe")));
    assert!(app.mailbox.latest().scene.suppression.away);
    app.change(SettingChange::GameRemove("game.exe".into()));
    assert_eq!(*app.island_now(), Island::Shown);
    assert!(!app.mailbox.latest().scene.suppression.away);
}

#[test]
fn no_app_in_front_does_nothing() {
    let (mut app, _, log) = app_with(Some(34), BrightnessStep::Ten);
    app.attach_foreground(ForegroundFacts::default);
    press(&mut app);
    assert_eq!(app.settings.games.iter().count(), 0);
    assert!(log_of(app, &log).contains("hotkey: game (no app)"));
}

#[test]
fn the_shell_is_never_listed() {
    let (mut app, _, log) = app_with(Some(35), BrightnessStep::Ten);
    for exe in ["explorer.exe", "plith.exe", "Plith-Osd.exe"] {
        app.attach_foreground(move || windowed(exe));
        press(&mut app);
    }
    assert_eq!(app.settings.games.iter().count(), 0);
    assert_eq!(log_of(app, &log).matches("hotkey: game (shell)").count(), 3);
}

#[test]
fn a_toggle_does_not_use_up_the_open_hint() {
    let (mut app, _, _) = app_with(Some(36), BrightnessStep::Ten);
    app.bind_summon_for_test();
    app.attach_foreground(|| windowed("game.exe"));
    app.on_event(ShellEvent::Foreground(windowed("game.exe")));
    press(&mut app);
    assert!(matches!(app.island_now(), Island::Hint(Hint::Added(_))));
    app.on_hint_tick();
    app.on_event(ShellEvent::Foreground(ForegroundFacts::default()));
    app.on_event(ShellEvent::Foreground(windowed("game.exe")));
    assert_eq!(*app.island_now(), Island::Hint(Hint::Open));
}
