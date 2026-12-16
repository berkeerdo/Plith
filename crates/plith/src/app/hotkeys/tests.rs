use super::*;
use crate::app::feed::{Feed, Timers};
use crate::services::fixture::{Calls, FixtureServices};
use plith_core::hotkey::{Hotkey, Mods};
use plith_core::lang::Lang;
use plith_core::launch::Fixture;
use plith_core::scene::{Scene, SceneMailbox, ShapeCell, Suppression};
use plith_core::settings::change::SettingChange;
use plith_core::settings::parity::BrightnessStep;
use plith_core::settings::{Settings, parity::Parity};
use plith_host::log::{LogFile, Stamp};
use plith_shell::ShellEvent;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

struct NoTimers;

impl Timers for NoTimers {
    fn set(&self, _id: usize, _ms: u32) {}
    fn kill(&self, _id: usize) {}
}

fn stamp() -> Stamp {
    Stamp {
        year: 2026,
        month: 11,
        day: 29,
        hour: 10,
        minute: 0,
        second: 0,
        millis: 0,
    }
}

/// An app on the banana fixture with `level` brightness and a step; the calls the fixture saw.
pub(super) fn app_with(
    level: Option<u8>,
    step: BrightnessStep,
) -> (App, Rc<RefCell<Calls>>, String) {
    let dir = std::env::temp_dir().join(format!(
        "plith-hotkeys-{}-{}",
        std::process::id(),
        level.map_or(-1, i32::from)
    ));
    let log = LogFile::open_at(&dir.join("plith.log")).unwrap();
    let mailbox = Arc::new(SceneMailbox::new(Scene::default(), Arc::default()));
    let mut app = App::new(
        mailbox,
        Arc::new(ShapeCell::default()),
        Arc::new(log),
        Arc::new(AtomicBool::new(false)),
    );
    let calls = Rc::new(RefCell::new(Calls::default()));
    let services = FixtureServices::new(Fixture::Banana)
        .with_brightness(level)
        .with_calls(Rc::clone(&calls));
    let feed = Feed::new(
        Box::new(services),
        Box::new(NoTimers),
        Box::new(stamp),
        Lang::Tr,
        &app.mailbox,
    );
    app.attach_feed(feed);
    app.set_settings(Settings {
        parity: Parity {
            step,
            ..Parity::default()
        },
        ..Settings::default()
    });
    (app, calls, dir.join("plith.log").display().to_string())
}

fn app(level: Option<u8>) -> (App, Rc<RefCell<Calls>>) {
    let (app, calls, _) = app_with(level, BrightnessStep::Ten);
    (app, calls)
}

fn suppress(app: &App, suppression: Suppression) {
    let _ = app.mailbox.update(|scene| Scene {
        suppression,
        ..scene
    });
}

#[test]
fn summon_opens_from_rest() {
    let (mut app, _) = app(Some(50));
    app.on_event(ShellEvent::Hotkey(HotkeyId::Summon));
    assert!(app.mailbox.latest().scene.expanded);
}

#[test]
fn summon_collapses_when_open() {
    let (mut app, _) = app(Some(50));
    app.on_event(ShellEvent::Hotkey(HotkeyId::Summon));
    app.on_event(ShellEvent::Hotkey(HotkeyId::Summon));
    assert!(!app.mailbox.latest().scene.expanded);
}

#[test]
fn summon_refused_in_an_exclusive_game() {
    let (mut app, _, log) = app_with(Some(51), BrightnessStep::Ten);
    app.on_event(ShellEvent::Foreground(plith_shell::ForegroundFacts {
        exe: Some(String::from("game.exe")),
        aumid: None,
        same_monitor: true,
        covers: false,
        quns: plith_core::situation::Quns::D3dFullscreen,
        report_us: 1,
    }));
    assert!(app.mailbox.latest().scene.suppression.away);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Summon));
    let scene = app.mailbox.latest().scene;
    assert!(!scene.expanded && scene.suppression.away);
    // The log writes on its own thread: closing it flushes every line.
    drop(app);
    let text = std::fs::read_to_string(log).unwrap();
    assert_eq!(text.matches("hotkey: summon (exclusive game)").count(), 1);
}

#[test]
fn summon_rereads_exclusive_state() {
    let (mut app, _, log) = app_with(Some(52), BrightnessStep::Ten);
    app.settings.games.toggle("game.exe");
    // The last report saw the listed game in a window; it went exclusive since.
    app.on_event(ShellEvent::Foreground(plith_shell::ForegroundFacts {
        exe: Some(String::from("game.exe")),
        aumid: None,
        same_monitor: true,
        covers: false,
        quns: plith_core::situation::Quns::Clear,
        report_us: 1,
    }));
    app.attach_quns(|| plith_core::situation::Quns::D3dFullscreen);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Summon));
    let scene = app.mailbox.latest().scene;
    assert!(!scene.expanded && scene.suppression.away);
    drop(app);
    let text = std::fs::read_to_string(log).unwrap();
    assert!(text.contains("quns=d3d"), "{text}");
    assert_eq!(text.matches("hotkey: summon (exclusive game)").count(), 1);
}

#[test]
fn a_suppressed_summon_leaves_a_log_line() {
    let (mut app, _, log) = app_with(Some(77), BrightnessStep::Ten);
    suppress(
        &app,
        Suppression {
            locked: true,
            ..Suppression::default()
        },
    );
    app.on_event(ShellEvent::Hotkey(HotkeyId::Summon));
    assert!(!app.mailbox.latest().scene.expanded);
    // The log writes on its own thread: closing it flushes every line.
    drop(app);
    let text = std::fs::read_to_string(log).unwrap();
    assert_eq!(text.matches("hotkey: summon (suppressed)").count(), 1);
}

#[test]
fn brighter_steps_by_setting() {
    let (mut app, calls, _) = app_with(Some(40), BrightnessStep::Ten);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    assert_eq!(calls.borrow().brightness, vec![50]);
}

#[test]
fn step_follows_the_setting() {
    let (mut app, calls, _) = app_with(Some(40), BrightnessStep::Twenty);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Dimmer));
    assert_eq!(calls.borrow().brightness, vec![20]);
}

#[test]
fn dimmer_saturates_at_zero() {
    let (mut app, calls) = app(Some(5));
    app.on_event(ShellEvent::Hotkey(HotkeyId::Dimmer));
    assert_eq!(calls.borrow().brightness, vec![0]);
}

#[test]
fn brighter_at_full_writes_nothing() {
    let (mut app, calls) = app(Some(100));
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    assert!(calls.borrow().brightness.is_empty());
}

#[test]
fn no_brightness_device_writes_nothing() {
    let (mut app, calls, log) = app_with(None, BrightnessStep::Ten);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    app.on_event(ShellEvent::Hotkey(HotkeyId::Dimmer));
    assert!(calls.borrow().brightness.is_empty());
    // The log writes on its own thread: closing it flushes every line.
    drop(app);
    let text = std::fs::read_to_string(log).unwrap();
    assert_eq!(text.matches("hotkey: no brightness device").count(), 1);
}

#[test]
fn pin_reaches_service_on_change() {
    let (mut app, calls) = app(Some(50));
    app.change(SettingChange::Pin {
        id: String::from("{0.0.0}.speakers"),
        name: String::from("Speakers"),
    });
    app.change(SettingChange::Pin {
        id: String::new(),
        name: String::new(),
    });
    assert_eq!(
        calls.borrow().pins,
        vec![Some(String::from("{0.0.0}.speakers")), None]
    );
}

#[test]
fn pin_kept_while_device_absent() {
    let (mut app, calls) = app(Some(50));
    app.change(SettingChange::Pin {
        id: String::from("gone-device"),
        name: String::from("Gone"),
    });
    // The fixture's endpoint list does not hold the pinned id.
    app.feed.as_mut().unwrap().on_wake(&app.mailbox);
    assert_eq!(app.settings.parity.pin_id, "gone-device");
    assert_eq!(calls.borrow().pins.len(), 1);
}

#[test]
fn bound_reads_unbound_without_a_window() {
    let (mut app, _) = app(Some(50));
    let key = Hotkey::new(Mods::CTRL, 0x42);
    app.change(SettingChange::Hotkey(HotkeyId::Summon, key));
    assert!(app.bound().iter().all(|(_, b)| *b == Bound::Unbound));
}

/// An app whose clock is the returned cell, on a fixture that records but does not apply writes.
fn held_app() -> (App, Rc<RefCell<Calls>>, Rc<std::cell::Cell<f64>>) {
    let (app, calls) = app(Some(40));
    calls.borrow_mut().hold = true;
    let time = Rc::new(std::cell::Cell::new(0.0));
    let clock = Rc::clone(&time);
    (app.with_clock(Box::new(move || clock.get())), calls, time)
}

#[test]
fn held_key_steps_from_the_pending_level() {
    let (mut app, calls, time) = held_app();
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    time.set(0.1);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    assert_eq!(calls.borrow().brightness, vec![50, 60]);
}

#[test]
fn idle_press_steps_from_the_reported_level_again() {
    let (mut app, calls, time) = held_app();
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    time.set(0.6);
    app.on_event(ShellEvent::Hotkey(HotkeyId::Brighter));
    assert_eq!(calls.borrow().brightness, vec![50, 50]);
}

#[test]
fn initial_pin_reaches_the_service_from_start_parity() {
    let (mut app, calls) = app(Some(50));
    app.settings.parity.pin_id = String::from("{0.0.0}.speakers");
    app.start_parity(0);
    assert_eq!(
        calls.borrow().pins,
        vec![Some(String::from("{0.0.0}.speakers"))]
    );
}
