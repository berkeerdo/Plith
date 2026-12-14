//! The publisher wiring: what is written, and when.

use super::IslandSink;
use crate::app::state::App;
use crate::app::tests::{click_pill, rig};
use plith_core::display::Display;
use plith_core::island_state::{IslandState, Phase, SituationCode, theme_id_bytes};
use plith_core::layout::{RectPx, SurfaceLayout};
use plith_core::scene::{Scene, Suppression};
use plith_core::settings::{IdleLook, OpenOn};
use plith_core::theme::registry::{Registry, ThemeId};
use plith_shell::ShellEvent;
use std::cell::RefCell;
use std::rc::Rc;

type Writes = Rc<RefCell<Vec<IslandState>>>;

struct FakeSink(Writes);

impl IslandSink for FakeSink {
    fn write(&self, state: &IslandState) {
        self.0.borrow_mut().push(*state);
    }
}

fn display(width: i32, monitor: isize) -> Display {
    let rect = RectPx {
        x: 0,
        y: 0,
        width,
        height: 1080,
    };
    Display {
        layout: SurfaceLayout::new(rect, 1.0),
        monitor,
        monitor_rect: rect,
        hz: 60.0,
        remote: false,
    }
}

fn attached(name: &str) -> (App, Writes) {
    let mut app = rig(name, IdleLook::Karot, OpenOn::Welcome).app;
    let writes = Writes::default();
    app.attach_island(FakeSink(Rc::clone(&writes)), 77, display(1920, 5));
    (app, writes)
}

fn sample() -> plith_core::gate::Sample {
    plith_core::gate::Sample {
        at: None,
        left: false,
        ctrl: false,
        move_size: false,
    }
}

#[test]
fn first_publish_writes_once() {
    let (_app, writes) = attached("island-first");
    let seen = writes.borrow();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].hwnd, 77);
    assert_eq!(seen[0].pid, std::process::id());
}

#[test]
fn same_state_does_not_write_again() {
    let (mut app, writes) = attached("island-same");
    app.publish_island();
    app.on_event(ShellEvent::Leave);
    assert_eq!(writes.borrow().len(), 1);
}

#[test]
fn pointer_events_do_not_write() {
    let (mut app, writes) = attached("island-pointer");
    for _ in 0..100 {
        app.on_event(ShellEvent::Pointer(sample()));
    }
    assert_eq!(writes.borrow().len(), 1);
}

#[test]
fn expand_writes_expanded_then_collapse_writes_collapsed() {
    let (mut app, writes) = attached("island-expand");
    assert_eq!(writes.borrow()[0].phase, Phase::Collapsed);
    click_pill(&mut app);
    assert_eq!(writes.borrow().last().unwrap().phase, Phase::Expanded);
    let _ = app.mailbox.update(|scene| Scene {
        expanded: false,
        ..scene
    });
    app.on_event(ShellEvent::Leave);
    assert_eq!(writes.borrow().last().unwrap().phase, Phase::Collapsed);
}

#[test]
fn lock_writes_hidden_away() {
    let (mut app, writes) = attached("island-lock");
    app.on_event(ShellEvent::Suppression(Suppression {
        locked: true,
        ..Suppression::default()
    }));
    let last = *writes.borrow().last().unwrap();
    assert_eq!(last.phase, Phase::Hidden);
    assert_eq!(last.situation, SituationCode::Away);
}

#[test]
fn theme_switch_writes_new_theme_id() {
    let (mut app, writes) = attached("island-theme");
    let before = writes.borrow()[0].theme_id;
    let other = Registry::builtin()
        .packs()
        .iter()
        .filter_map(|p| ThemeId::parse(&p.id))
        .find(|id| theme_id_bytes(id) != before)
        .unwrap();
    app.settings.theme = other;
    app.on_event(ShellEvent::Leave);
    let seen = writes.borrow();
    assert_eq!(seen.len(), 2);
    assert_ne!(seen[1].theme_id, before);
}

#[test]
fn display_change_writes_new_rest_rect() {
    let (mut app, writes) = attached("island-display");
    app.on_event(ShellEvent::DisplayChanged(display(2560, 6)));
    let seen = writes.borrow();
    assert_eq!(seen.len(), 2);
    assert_ne!(seen[0].rest_rect, seen[1].rest_rect);
    assert_eq!(seen[1].monitor, 6);
}

#[test]
fn closing_writes_away_with_zero_hwnd() {
    let (mut app, writes) = attached("island-closing");
    app.on_event(ShellEvent::Closing);
    let seen = writes.borrow();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[1].phase, Phase::Hidden);
    assert_eq!(seen[1].situation, SituationCode::Away);
    assert_eq!(seen[1].hwnd, 0);
}

#[test]
fn no_sink_is_a_no_op() {
    let mut app = rig("island-none", IdleLook::Karot, OpenOn::Welcome).app;
    app.publish_island();
    app.publish_exit();
    app.on_event(ShellEvent::Closing);
    assert!(app.island.last.is_none());
}

#[test]
fn a_display_recorded_before_attach_is_kept() {
    let mut app = rig("island-early", IdleLook::Karot, OpenOn::Welcome).app;
    app.on_event(ShellEvent::DisplayChanged(display(2560, 6)));
    let writes = Writes::default();
    app.attach_island(FakeSink(Rc::clone(&writes)), 77, display(1920, 5));
    assert_eq!(writes.borrow()[0].monitor, 6);
}

#[test]
fn only_the_guarded_run_gets_the_live_names() {
    let (live_mapping, live_event) = super::names("S-1-5", true);
    assert_eq!(live_mapping, "Local\\Plith.Island.S-1-5");
    assert_eq!(live_event, "Local\\Plith.Island.S-1-5.Changed");
    let (mapping, event) = super::names("S-1-5", false);
    assert_eq!(mapping, "Local\\Plith.Island.S-1-5.Probe");
    assert_eq!(event, "Local\\Plith.Island.S-1-5.Probe.Changed");
    assert_ne!(mapping, live_mapping);
    assert_ne!(event, live_event);
}
