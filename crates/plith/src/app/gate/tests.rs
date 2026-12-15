//! The gate through the app: what the window is told and which clicks open the island.

use crate::app::presence::IslandWindow;
use crate::app::tests::{FakeWindow, Rig, flip, inside_pill, rest_on_pill, rig};
use plith_core::gate::{GateState, REST_MS, Sample, Why};
use plith_core::geometry::IslandShape;
use plith_core::presence::Island;
use plith_core::scene::SceneMailbox;
use plith_core::settings::{IdleLook, OpenOn};
use plith_core::shapes::{REST, REST_READY};
use plith_shell::ShellEvent;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

const CLICK: ShellEvent = ShellEvent::Click { x: 5.0, y: 296.0 };

/// A rig with a fake window attached whose start calls are kept, and a clock the test drives
/// (seconds).
fn gated(name: &str) -> (Rig, FakeWindow, Rc<Cell<f64>>) {
    let mut rig = rig(name, IdleLook::Karot, OpenOn::Welcome);
    let seconds = Rc::new(Cell::new(1.0));
    let clock = Rc::clone(&seconds);
    rig.app.now = Box::new(move || clock.get());
    let window = FakeWindow::default();
    rig.app.attach_window(window.clone());
    (rig, window, seconds)
}

fn through_calls(window: &FakeWindow) -> Vec<String> {
    window
        .0
        .borrow()
        .iter()
        .filter(|call| call.starts_with("through"))
        .cloned()
        .collect()
}

fn sampling_calls(window: &FakeWindow) -> Vec<bool> {
    window.1.borrow().clone()
}

/// A reading at the app's current time, delivered as the shell does.
fn point(rig: &mut Rig, seconds: &Cell<f64>, sample: Sample, advance_ms: u64) {
    // Allowed: a few hundred milliseconds in a test.
    #[allow(clippy::cast_precision_loss)]
    seconds.set(seconds.get() + advance_ms as f64 / 1000.0);
    rig.app.on_event(ShellEvent::Pointer(sample));
}

fn outside() -> Sample {
    Sample {
        at: None,
        ..inside_pill()
    }
}

#[test]
fn collapsed_island_starts_through_and_sampling() {
    let (_rig, window, _) = gated("gate-start");
    assert_eq!(through_calls(&window), vec!["through true"]);
    assert_eq!(sampling_calls(&window), vec![true]);
}

#[test]
fn a_rest_takes_input() {
    let (mut rig, window, seconds) = gated("gate-rest");
    point(&mut rig, &seconds, inside_pill(), 0);
    assert_eq!(through_calls(&window), vec!["through true"]);
    point(&mut rig, &seconds, inside_pill(), REST_MS);
    assert_eq!(
        through_calls(&window),
        vec!["through true", "through false"]
    );
}

#[test]
fn leaving_goes_through_again() {
    let (mut rig, window, seconds) = gated("gate-leave");
    point(&mut rig, &seconds, inside_pill(), 0);
    point(&mut rig, &seconds, inside_pill(), REST_MS);
    point(&mut rig, &seconds, outside(), 10);
    assert_eq!(
        through_calls(&window),
        vec!["through true", "through false", "through true"]
    );
}

#[test]
fn expand_stops_sampling_and_takes_input() {
    let (mut rig, window, seconds) = gated("gate-expand");
    point(&mut rig, &seconds, inside_pill(), 0);
    point(&mut rig, &seconds, inside_pill(), REST_MS);
    rig.app.on_event(CLICK);
    assert!(rig.app.mailbox.latest().scene.expanded);
    assert_eq!(sampling_calls(&window), vec![true, false]);
    assert_eq!(
        through_calls(&window).last().map(String::as_str),
        Some("through false")
    );
}

#[test]
fn collapse_starts_through_at_once() {
    let (mut rig, window, _) = gated("gate-collapse");
    crate::app::tests::rest_on_pill(&mut rig.app);
    rig.app.on_event(CLICK);
    assert!(rig.app.mailbox.latest().scene.expanded);
    rig.app.collapse_now();
    assert!(!rig.app.mailbox.latest().scene.expanded);
    assert_eq!(
        through_calls(&window).last().map(String::as_str),
        Some("through true")
    );
    assert_eq!(sampling_calls(&window), vec![true, false, true]);
    // The pointer is still inside, but a click right after is dropped.
    rig.app.on_event(CLICK);
    assert!(!rig.app.mailbox.latest().scene.expanded);
}

#[test]
fn a_click_on_a_pill_that_never_rested_is_dropped() {
    let (mut rig, _window, _) = gated("gate-drop");
    rig.app.on_event(CLICK);
    assert!(!rig.app.mailbox.latest().scene.expanded);
}

#[test]
fn a_hint_stays_through_when_the_gate_is_ready() {
    let (mut rig, window, seconds) = gated("gate-hint");
    point(&mut rig, &seconds, inside_pill(), 0);
    point(&mut rig, &seconds, inside_pill(), REST_MS);
    assert_eq!(
        through_calls(&window).last().map(String::as_str),
        Some("through false")
    );
    rig.app.presence_toggled("doom.exe", true);
    assert!(matches!(
        rig.app.applied_island(),
        plith_core::presence::Island::Hint(_)
    ));
    assert_eq!(
        through_calls(&window).last().map(String::as_str),
        Some("through true")
    );
}

#[test]
fn away_resets_the_gate_and_stops_sampling() {
    let (mut rig, window, seconds) = gated("gate-away");
    point(&mut rig, &seconds, inside_pill(), 0);
    point(&mut rig, &seconds, inside_pill(), REST_MS);
    flip(&mut rig.app, true);
    assert_eq!(sampling_calls(&window), vec![true, false]);
    assert_eq!(
        rig.app.gate.gate_state(),
        plith_core::gate::GateState::Through
    );
    flip(&mut rig.app, false);
    assert_eq!(sampling_calls(&window).last(), Some(&true));
}

#[test]
fn summoned_island_takes_input() {
    let (mut rig, window, _) = gated("gate-summon");
    rig.app
        .on_event(ShellEvent::Hotkey(plith_core::hotkey::HotkeyId::Summon));
    assert!(rig.app.mailbox.latest().scene.expanded);
    assert_eq!(
        through_calls(&window).last().map(String::as_str),
        Some("through false")
    );
    assert_eq!(sampling_calls(&window), vec![true, false]);
}

#[test]
fn a_demo_run_never_samples() {
    let mut rig = rig("gate-demo", IdleLook::Karot, OpenOn::Welcome);
    let window = FakeWindow::default();
    let (_tx, steps) = std::sync::mpsc::channel();
    rig.app.attach_demo(steps);
    rig.app.attach_window(window.clone());
    assert_eq!(sampling_calls(&window), vec![false]);
    crate::app::tests::rest_on_pill(&mut rig.app);
    assert_eq!(
        rig.app.gate.gate_state(),
        plith_core::gate::GateState::Through
    );
}

#[test]
fn demo_rest_steps_turn_the_gate_without_a_sampler() {
    use plith_core::demo::DemoStep;
    let mut rig = rig("gate-demo-rest", IdleLook::Karot, OpenOn::Welcome);
    let (tx, steps) = std::sync::mpsc::channel();
    rig.app.attach_demo(steps);
    let window = FakeWindow::default();
    rig.app.attach_window(window.clone());
    assert_eq!(sampling_calls(&window), vec![false]);
    tx.send(DemoStep::Rest(true)).unwrap();
    rig.app.on_event(ShellEvent::Wake);
    assert!(matches!(rig.app.gate.gate_state(), GateState::Ready(_)));
    assert_eq!(through_calls(&window).last().unwrap(), "through false");
    tx.send(DemoStep::Rest(false)).unwrap();
    rig.app.on_event(ShellEvent::Wake);
    assert_eq!(rig.app.gate.gate_state(), GateState::Through);
    assert_eq!(through_calls(&window).last().unwrap(), "through true");
    assert_eq!(sampling_calls(&window), vec![false]);
}

/// A window that notes the scene's rest shape at every click-through call, to prove the order
/// of the window and the cue.
struct OrderWindow {
    mailbox: Arc<SceneMailbox>,
    calls: Rc<RefCell<Vec<(bool, IslandShape)>>>,
}

impl IslandWindow for OrderWindow {
    fn set_away(&self, _away: bool) {}

    fn set_click_through(&self, on: bool) {
        let rest = self.mailbox.latest().scene.rest;
        self.calls.borrow_mut().push((on, rest));
    }

    fn set_sampling(&self, _on: bool) -> bool {
        true
    }
}

fn rest_now(rig: &Rig) -> IslandShape {
    rig.app.mailbox.latest().scene.rest
}

#[test]
fn ready_takes_input_before_the_cue() {
    let mut rig = rig("gate-order", IdleLook::Karot, OpenOn::Welcome);
    let calls = Rc::new(RefCell::new(Vec::new()));
    rig.app.attach_window(OrderWindow {
        mailbox: Arc::clone(&rig.app.mailbox),
        calls: Rc::clone(&calls),
    });
    assert_eq!(rest_now(&rig), REST);
    rest_on_pill(&mut rig.app);
    // The window took input while the scene still had the plain rest shape ...
    assert_eq!(calls.borrow().last().copied(), Some((false, REST)));
    // ... and the cue came after it.
    assert_eq!(rest_now(&rig), REST_READY);
}

#[test]
fn leaving_takes_the_cue_back() {
    let (mut rig, _window, _) = gated("gate-cue-back");
    rest_on_pill(&mut rig.app);
    assert_eq!(rest_now(&rig), REST_READY);
    rig.app.on_pointer_at(outside(), 3_000);
    assert_eq!(rest_now(&rig), REST);
}

#[test]
fn drag_shows_no_cue() {
    let (mut rig, _window, _) = gated("gate-drag-cue");
    let held_outside = Sample {
        left: true,
        ..outside()
    };
    rig.app.on_pointer_at(held_outside, 990);
    let held = Sample {
        left: true,
        ..inside_pill()
    };
    rig.app.on_pointer_at(held, 1_000);
    assert_eq!(rig.app.gate.gate_state(), GateState::Drag);
    assert_eq!(rest_now(&rig), REST);
}

#[test]
fn a_press_begun_on_the_pill_leaves_the_window_through() {
    let (mut rig, window, _) = gated("gate-press-through");
    let held = Sample {
        left: true,
        ..inside_pill()
    };
    rig.app.on_pointer_at(held, 1_000);
    rig.app.on_pointer_at(held, 1_010);
    assert_eq!(rig.app.gate.gate_state(), GateState::Through);
    assert_eq!(through_calls(&window), vec!["through true"]);
}

#[test]
fn a_launch_without_demo_leaves_the_sampler_on() {
    let mut rig = rig("gate-no-demo", IdleLook::Karot, OpenOn::Welcome);
    let window = FakeWindow::default();
    rig.app.attach_window(window.clone());
    let _steps = super::attach_demo_channel(&mut rig.app, false);
    assert_eq!(sampling_calls(&window).last(), Some(&true));
}

#[test]
fn a_launch_with_demo_stops_the_sampler() {
    let mut rig = rig("gate-with-demo", IdleLook::Karot, OpenOn::Welcome);
    let window = FakeWindow::default();
    rig.app.attach_window(window.clone());
    let _steps = super::attach_demo_channel(&mut rig.app, true);
    assert_eq!(sampling_calls(&window).last(), Some(&false));
}

#[test]
fn coming_back_from_away_samples_again() {
    let (mut rig, window, _) = gated("gate-back");
    flip(&mut rig.app, true);
    assert_eq!(sampling_calls(&window).last(), Some(&false));
    flip(&mut rig.app, false);
    assert_eq!(sampling_calls(&window).last(), Some(&true));
}

#[test]
fn summon_then_collapse_samples_again() {
    let (mut rig, window, _) = gated("gate-summon-collapse");
    rig.app
        .on_event(ShellEvent::Hotkey(plith_core::hotkey::HotkeyId::Summon));
    assert_eq!(sampling_calls(&window).last(), Some(&false));
    rig.app.collapse_now();
    assert_eq!(sampling_calls(&window).last(), Some(&true));
}

#[test]
fn a_hint_ending_leaves_the_gate_through() {
    let (mut rig, window, _) = gated("gate-hint-end");
    rest_on_pill(&mut rig.app);
    assert_eq!(rig.app.gate.gate_state(), GateState::Ready(Why::Rest));
    rig.app.presence_toggled("doom.exe", true);
    assert!(matches!(rig.app.applied_island(), Island::Hint(_)));
    // The hint begins: the rest is forgotten, and the hint is never ready-shaped.
    assert_eq!(rig.app.gate.gate_state(), GateState::Through);
    assert_eq!(rest_now(&rig), REST);
    rig.app.on_hint_tick();
    assert!(!matches!(rig.app.applied_island(), Island::Hint(_)));
    assert_eq!(rig.app.gate.gate_state(), GateState::Through);
    assert_eq!(rest_now(&rig), REST);
    assert_ne!(
        through_calls(&window).last().map(String::as_str),
        Some("through false")
    );
    assert_eq!(sampling_calls(&window).last(), Some(&true));
}

#[test]
fn a_ready_gate_publishes_the_cue_once() {
    let (mut rig, _window, _) = gated("gate-cue-once");
    rest_on_pill(&mut rig.app);
    let generation = rig.app.mailbox.latest().generation;
    rig.app.on_pointer_at(inside_pill(), 5_000);
    rig.app.on_pointer_at(inside_pill(), 6_000);
    assert_eq!(rig.app.mailbox.latest().generation, generation);
}

#[test]
fn the_rest_setting_sets_the_wait() {
    use plith_core::settings::display::RestDelay;
    let (mut rig, window, seconds) = gated("gate-rest-setting");
    rig.app.settings.display.rest = RestDelay::Ms700;
    point(&mut rig, &seconds, inside_pill(), 0);
    point(&mut rig, &seconds, inside_pill(), 699);
    assert_eq!(through_calls(&window), vec!["through true"]);
    point(&mut rig, &seconds, inside_pill(), 1);
    assert_eq!(
        through_calls(&window),
        vec!["through true", "through false"]
    );
}

#[test]
fn rest_on_pill_opens_at_700() {
    use plith_core::settings::display::RestDelay;
    let mut rig = rig("gate-rest-700", IdleLook::Karot, OpenOn::Welcome);
    rig.app.settings.display.rest = RestDelay::Ms700;
    rest_on_pill(&mut rig.app);
    rig.app.on_event(CLICK);
    assert!(rig.app.mailbox.latest().scene.expanded);
}

#[test]
fn gate_ready_line_carries_the_wait() {
    let name = "gate-ready-line";
    let (mut rig, _window, seconds) = gated(name);
    point(&mut rig, &seconds, inside_pill(), 0);
    point(&mut rig, &seconds, inside_pill(), REST_MS);
    // The log writes on its own thread: closing it flushes every line.
    drop(rig);
    let dir = std::env::temp_dir().join(format!("plith-wiring-{name}-{}", std::process::id()));
    let text = std::fs::read_to_string(dir.join("plith.log")).unwrap();
    assert!(
        text.contains("gate: through -> ready (rest) after 200 ms"),
        "{text}"
    );
}
