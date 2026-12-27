//! The idle look wiring through the app: timers at rest, suppression and the page an expand
//! lands on.

use super::feed::{CLOCK_TIMER, Feed, Timers, wanted};
use super::idle_facts::Idle;
use super::state::App;
use crate::services::fixture::FixtureServices;
use plith_core::draw::Node;
use plith_core::lang::Lang;
use plith_core::launch::Fixture;
use plith_core::pages::PageId;
use plith_core::scene::{Scene, SceneMailbox, ShapeCell, Suppression};
use plith_core::settings::{IdleLook, OpenOn, Settings};
use plith_host::log::{LogFile, Stamp};
use plith_shell::ShellEvent;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

const CLICK: ShellEvent = ShellEvent::Click { x: 5.0, y: 296.0 };

#[derive(Clone, Default)]
pub(super) struct FakeTimers(Rc<RefCell<BTreeSet<usize>>>);

impl Timers for FakeTimers {
    fn set(&self, id: usize, _ms: u32) {
        self.0.borrow_mut().insert(id);
    }

    fn kill(&self, id: usize) {
        self.0.borrow_mut().remove(&id);
    }
}

pub(super) fn running(timers: &FakeTimers) -> Vec<usize> {
    timers.0.borrow().iter().copied().collect()
}

fn stamp(minute: u16) -> Stamp {
    Stamp {
        year: 2026,
        month: 11,
        day: 17,
        hour: 21,
        minute,
        second: 10,
        millis: 0,
    }
}

pub(super) struct Rig {
    pub(super) app: App,
    pub(super) timers: FakeTimers,
    minute: Rc<Cell<u16>>,
}

/// A fed app resting in `look`, opening on `open_on`.
pub(super) fn rig(name: &str, look: IdleLook, open_on: OpenOn) -> Rig {
    let dir = std::env::temp_dir().join(format!("plith-wiring-{name}-{}", std::process::id()));
    let log = LogFile::open_at(&dir.join("plith.log")).unwrap();
    let mailbox = Arc::new(SceneMailbox::new(Scene::default(), Arc::default()));
    let mut app = App::new(
        Arc::clone(&mailbox),
        Arc::new(ShapeCell::default()),
        Arc::new(log),
        Arc::new(AtomicBool::new(false)),
    );
    let timers = FakeTimers::default();
    let minute = Rc::new(Cell::new(47));
    let clock = {
        let minute = Rc::clone(&minute);
        Box::new(move || stamp(minute.get()))
    };
    let mut feed = Feed::new(
        Box::new(FixtureServices::new(Fixture::Banana)),
        Box::new(timers.clone()),
        clock,
        Lang::Tr,
        &mailbox,
    );
    let settings = Settings {
        look,
        open_on,
        ..Settings::default()
    };
    feed.set_idle(Idle::new(settings, Lang::En), &mailbox);
    app.attach_feed(feed);
    Rig {
        app,
        timers,
        minute,
    }
}

fn fullscreen() -> ShellEvent {
    ShellEvent::Suppression(Suppression {
        away: true,
        ..Suppression::default()
    })
}

pub(super) fn pill_texts(app: &App) -> Vec<String> {
    app.mailbox
        .latest()
        .content
        .pill
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn clock_timer_armed_collapsed_for_karot_not_for_plain() {
    for look in [IdleLook::Karot, IdleLook::Clock] {
        let rig = rig("armed", look, OpenOn::Welcome);
        assert_eq!(running(&rig.timers), vec![CLOCK_TIMER], "{look:?}");
    }
    for look in [
        IdleLook::Plain,
        IdleLook::Hidden,
        IdleLook::Playing,
        IdleLook::Seal,
    ] {
        let rig = rig("quiet", look, OpenOn::Welcome);
        assert!(running(&rig.timers).is_empty(), "{look:?}");
    }
    let collapsed = Scene::default();
    assert!(wanted(&collapsed, Some(IdleLook::Karot)).clock);
    assert!(!wanted(&collapsed, Some(IdleLook::Plain)).clock);
    assert!(!wanted(&collapsed, None).clock, "no idle state, no timer");
}

#[test]
fn no_clock_timer_while_suppressed() {
    let mut rig = rig("suppressed", IdleLook::Karot, OpenOn::Welcome);
    rig.app.on_event(fullscreen());
    assert!(running(&rig.timers).is_empty());
    // A tick queued before the kill does nothing while suppressed.
    rig.minute.set(48);
    let generation = rig.app.mailbox.latest().generation;
    rig.app.on_event(ShellEvent::Timer(CLOCK_TIMER));
    assert_eq!(rig.app.mailbox.latest().generation, generation);
    assert!(running(&rig.timers).is_empty());
    rig.app
        .on_event(ShellEvent::Suppression(Suppression::default()));
    assert_eq!(
        running(&rig.timers),
        vec![CLOCK_TIMER],
        "back after it ends"
    );
}

#[test]
fn unsuppress_draws_once() {
    let mut rig = rig("catch-up", IdleLook::Karot, OpenOn::Welcome);
    assert!(pill_texts(&rig.app).contains(&"21:47".to_string()));
    rig.app.on_event(fullscreen());
    rig.minute.set(50);
    assert!(
        pill_texts(&rig.app).contains(&"21:47".to_string()),
        "nothing redraws while suppressed"
    );
    rig.app
        .on_event(ShellEvent::Suppression(Suppression::default()));
    assert!(pill_texts(&rig.app).contains(&"21:50".to_string()));
    let generation = rig.app.mailbox.latest().generation;
    rig.app.on_event(ShellEvent::Wake);
    rig.app
        .on_event(ShellEvent::Suppression(Suppression::default()));
    assert_eq!(
        rig.app.mailbox.latest().generation,
        generation,
        "the catch-up is one draw"
    );
}

#[test]
fn expand_lands_on_welcome_by_default_and_last_page_when_set() {
    let mut first = rig("open-welcome", IdleLook::Karot, OpenOn::Welcome);
    let _ = first.app.mailbox.update(|scene| Scene {
        page: PageId::Media.index(),
        ..scene
    });
    click_pill(&mut first.app);
    let scene = first.app.mailbox.latest().scene;
    assert!(scene.expanded);
    assert_eq!(scene.page, PageId::Welcome.index());

    let mut last = rig("open-last", IdleLook::Karot, OpenOn::LastPage);
    let _ = last.app.mailbox.update(|scene| Scene {
        page: PageId::Media.index(),
        ..scene
    });
    click_pill(&mut last.app);
    assert_eq!(
        last.app.mailbox.latest().scene.page,
        PageId::Media.index(),
        "the last page stays"
    );
}

#[test]
fn last_page_never_records_the_quick_page() {
    let mut rig = rig("open-last-quick", IdleLook::Karot, OpenOn::LastPage);
    let _ = rig.app.mailbox.update(|scene| Scene {
        page: PageId::Quick.index(),
        ..scene
    });
    click_pill(&mut rig.app);
    assert_eq!(
        rig.app.mailbox.latest().scene.page,
        PageId::Welcome.index(),
        "the quick page is not a last page"
    );
}

fn collapse_by_demo(app: &mut App) {
    let (steps, queue) = std::sync::mpsc::channel();
    app.attach_demo(queue);
    steps.send(plith_core::demo::DemoStep::Collapse).unwrap();
    app.on_event(ShellEvent::Wake);
}

#[test]
fn collapsing_ends_the_probe_so_leave_rebuilds_nothing() {
    let mut rig = rig("probe-collapse", IdleLook::Plain, OpenOn::Welcome);
    click_pill(&mut rig.app);
    rig.app.on_event(ShellEvent::Move { x: 100.0, y: 150.0 });
    assert!(rig.app.feed.as_ref().unwrap().probe().is_some());
    collapse_by_demo(&mut rig.app);
    assert!(!rig.app.mailbox.latest().scene.expanded);
    assert_eq!(rig.app.feed.as_ref().unwrap().probe(), None);
    let generation = rig.app.mailbox.latest().generation;
    rig.app.on_event(ShellEvent::Leave);
    assert_eq!(rig.app.mailbox.latest().generation, generation);
}

#[test]
fn the_hidden_look_publishes_the_hidden_rest_shape() {
    let rig = rig("hidden", IdleLook::Hidden, OpenOn::Welcome);
    assert_eq!(
        rig.app.mailbox.latest().scene.rest,
        plith_core::shapes::REST_HIDDEN
    );
    let other = self::rig("shown", IdleLook::Karot, OpenOn::Welcome);
    assert_eq!(
        other.app.mailbox.latest().scene.rest,
        plith_core::shapes::REST
    );
}

#[test]
fn a_collapsed_minute_tick_moves_the_pill_and_rearms() {
    let mut rig = rig("minute", IdleLook::Clock, OpenOn::Welcome);
    assert!(pill_texts(&rig.app).contains(&"21:47".to_string()));
    rig.minute.set(48);
    rig.app.on_event(ShellEvent::Timer(CLOCK_TIMER));
    assert!(pill_texts(&rig.app).contains(&"21:48".to_string()));
    assert_eq!(running(&rig.timers), vec![CLOCK_TIMER], "re-armed");
}

#[test]
fn a_plain_look_wakes_nothing_while_collapsed() {
    let mut rig = rig("plain-wake", IdleLook::Plain, OpenOn::Welcome);
    rig.minute.set(55);
    let generation = rig.app.mailbox.latest().generation;
    rig.app.on_event(ShellEvent::Wake);
    rig.app.on_event(ShellEvent::Timer(CLOCK_TIMER));
    assert_eq!(rig.app.mailbox.latest().generation, generation);
    assert!(running(&rig.timers).is_empty());
}

#[test]
fn the_welcome_page_follows_its_facts_when_open() {
    let mut rig = rig("welcome-live", IdleLook::Plain, OpenOn::Welcome);
    click_pill(&mut rig.app);
    let before = rig.app.mailbox.latest().content.pages[PageId::Welcome.index()].clone();
    rig.minute.set(52);
    rig.app.on_event(ShellEvent::Timer(CLOCK_TIMER));
    let after = rig.app.mailbox.latest().content.pages[PageId::Welcome.index()].clone();
    assert_ne!(before, after, "the hero clock moved");
}

#[test]
fn exit_saves_the_play_log() {
    let dir = std::env::temp_dir().join(format!("plith-wiring-exit-{}", std::process::id()));
    let log = LogFile::open_at(&dir.join("plith.log")).unwrap();
    let mailbox = Arc::new(SceneMailbox::new(Scene::default(), Arc::default()));
    let mut feed = Feed::new(
        Box::new(FixtureServices::new(Fixture::Banana)),
        Box::new(FakeTimers::default()),
        Box::new(|| stamp(47)),
        Lang::Tr,
        &mailbox,
    );
    let saves = Rc::new(Cell::new(0));
    let seen = Rc::clone(&saves);
    let idle = Idle::new(Settings::default(), Lang::En)
        .with_saver(Box::new(move |_| seen.set(seen.get() + 1)));
    feed.set_idle(idle, &mailbox);
    assert_eq!(saves.get(), 0, "nothing is saved on attach");
    feed.stop();
    assert_eq!(saves.get(), 1);
    drop(log);
}

/// Records every display it is asked to follow.
struct RecordingRelayouter(Rc<RefCell<Vec<plith_core::display::Display>>>);

impl super::state::Relayouter for RecordingRelayouter {
    fn relayout(&self, display: plith_core::display::Display) {
        self.0.borrow_mut().push(display);
    }
}

#[test]
fn display_change_logs_and_forwards() {
    let dir = std::env::temp_dir().join(format!("plith-wiring-relayout-{}", std::process::id()));
    let path = dir.join("plith.log");
    let log = Arc::new(LogFile::open_at(&path).unwrap());
    let mut app = App::new(
        Arc::new(SceneMailbox::new(Scene::default(), Arc::default())),
        Arc::new(ShapeCell::default()),
        Arc::clone(&log),
        Arc::new(AtomicBool::new(false)),
    );
    let seen = Rc::new(RefCell::new(Vec::new()));
    app.attach_relayout(RecordingRelayouter(Rc::clone(&seen)));
    let display = plith_core::display::Display {
        layout: plith_core::layout::SurfaceLayout::new(
            plith_core::layout::RectPx {
                x: 0,
                y: 0,
                width: 3840,
                height: 2160,
            },
            1.5,
        ),
        monitor: 9,
        monitor_rect: plith_core::layout::RectPx {
            x: 0,
            y: 0,
            width: 3840,
            height: 2160,
        },
        hz: 120.0,
        remote: true,
    };
    app.on_event(ShellEvent::DisplayChanged(display));
    assert_eq!(*seen.borrow(), vec![display]);
    log.flush();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(&display.log_line()), "{text}");
    assert!(!text.contains("restart needed"), "{text}");
}

/// Records what presence asks of the window.
#[derive(Clone, Default)]
pub(super) struct FakeWindow(pub Rc<RefCell<Vec<String>>>, pub Rc<RefCell<Vec<bool>>>);

impl super::presence::IslandWindow for FakeWindow {
    fn set_away(&self, away: bool) {
        self.0.borrow_mut().push(format!("away {away}"));
    }

    fn set_click_through(&self, on: bool) {
        self.0.borrow_mut().push(format!("through {on}"));
    }

    fn set_sampling(&self, on: bool) -> bool {
        self.1.borrow_mut().push(on);
        true
    }
}

/// A karot rig with a fake window attached.
pub(super) fn windowed(name: &str) -> (Rig, FakeWindow) {
    let mut rig = rig(name, IdleLook::Karot, OpenOn::Welcome);
    let window = FakeWindow::default();
    rig.app.attach_window(window.clone());
    // The start state (through, sampling) is the gate tests' business, not these tests'.
    window.0.borrow_mut().clear();
    (rig, window)
}

pub(super) fn calls(window: &FakeWindow) -> Vec<String> {
    window.0.borrow().clone()
}

/// A reading of the pointer resting inside the pill, button up.
pub(super) fn inside_pill() -> plith_core::gate::Sample {
    plith_core::gate::Sample {
        at: Some((5.0, 296.0)),
        left: false,
        ctrl: false,
        move_size: false,
    }
}

/// Feeds the gate a rest at the pill's centre: two readings the chosen rest apart on the app's
/// own timeline, so a click that follows reaches a collapsed island the way a rested pointer's
/// does.
pub(super) fn rest_on_pill(app: &mut App) {
    let rest_ms = u64::from(app.settings.display.rest.ms());
    app.on_pointer_at(inside_pill(), 1_000);
    app.on_pointer_at(inside_pill(), 1_000 + rest_ms);
}

/// Clicks the pill as a user does: the pointer rests on it first, then the click lands.
pub(super) fn click_pill(app: &mut App) {
    rest_on_pill(app);
    app.on_event(CLICK);
}

const SUMMON: ShellEvent = ShellEvent::Hotkey(plith_core::hotkey::HotkeyId::Summon);

/// Facts of a window in front that covers its monitor (no known exe).
fn covering() -> plith_shell::ForegroundFacts {
    plith_shell::ForegroundFacts {
        covers: true,
        same_monitor: true,
        ..plith_shell::ForegroundFacts::default()
    }
}

/// A fullscreen flip as the shell sends it: the flag, then the foreground measured after it
/// (a covering window in front here).
pub(super) fn flip(app: &mut App, on: bool) {
    app.on_event(ShellEvent::Fullscreen(on));
    app.on_event(ShellEvent::Foreground(covering()));
}

#[test]
fn fullscreen_flag_alone_does_not_classify() {
    let (mut rig, window) = windowed("flag-alone");
    rig.app.on_event(ShellEvent::Fullscreen(true));
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
    assert!(calls(&window).is_empty());
    rig.app.on_event(ShellEvent::Foreground(covering()));
    assert!(rig.app.mailbox.latest().scene.suppression.away);
}

#[test]
fn the_flag_over_a_window_that_does_not_cover_leaves_the_island_shown() {
    let (mut rig, window) = windowed("flag-no-cover");
    rig.app.on_event(ShellEvent::Fullscreen(true));
    rig.app
        .on_event(ShellEvent::Foreground(plith_shell::ForegroundFacts {
            exe: Some(String::from("windowsterminal.exe")),
            same_monitor: true,
            quns: plith_core::situation::Quns::Busy,
            ..plith_shell::ForegroundFacts::default()
        }));
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
    assert!(calls(&window).is_empty());
}

#[test]
fn away_hides_and_stops_feed() {
    let (mut rig, window) = windowed("away-hides");
    flip(&mut rig.app, true);
    assert_eq!(calls(&window), vec!["through false", "away true"]);
    assert!(rig.app.mailbox.latest().scene.suppression.away);
    assert!(running(&rig.timers).is_empty(), "the feed rests");
    flip(&mut rig.app, false);
    assert_eq!(
        calls(&window),
        vec!["through false", "away true", "through true", "away false"]
    );
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
}

#[test]
fn summon_while_away_shows_open() {
    let (mut rig, window) = windowed("away-summon");
    flip(&mut rig.app, true);
    rig.app.on_event(SUMMON);
    assert_eq!(
        calls(&window),
        vec!["through false", "away true", "away false"]
    );
    let scene = rig.app.mailbox.latest().scene;
    assert!(scene.expanded && !scene.suppression.away);
}

#[test]
fn collapse_after_summon_goes_away() {
    let (mut rig, window) = windowed("away-collapse");
    flip(&mut rig.app, true);
    rig.app.on_event(SUMMON);
    rig.app.on_event(SUMMON);
    assert_eq!(
        calls(&window),
        vec!["through false", "away true", "away false", "away true"]
    );
    let scene = rig.app.mailbox.latest().scene;
    assert!(!scene.expanded && scene.suppression.away);
}

/// Records the published `away` at each window call.
struct OrderWindow(Arc<SceneMailbox>, Rc<RefCell<Vec<(bool, bool)>>>);

impl super::presence::IslandWindow for OrderWindow {
    fn set_away(&self, away: bool) {
        let published = self.0.latest().scene.suppression.away;
        self.1.borrow_mut().push((away, published));
    }

    fn set_click_through(&self, _on: bool) {}

    fn set_sampling(&self, _on: bool) -> bool {
        true
    }
}

#[test]
fn the_window_hears_back_before_the_scene_is_published() {
    let mut rig = rig("away-order", IdleLook::Karot, OpenOn::Welcome);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mailbox = Arc::clone(&rig.app.mailbox);
    rig.app
        .attach_window(OrderWindow(mailbox, Rc::clone(&seen)));
    flip(&mut rig.app, true);
    flip(&mut rig.app, false);
    // The show waits for a frame newer than the call, so the scene it shows comes after it.
    assert_eq!(*seen.borrow(), vec![(true, false), (false, true)]);
}

#[test]
fn click_while_away_never_expands() {
    let (mut rig, _) = windowed("away-click");
    flip(&mut rig.app, true);
    click_pill(&mut rig.app);
    assert!(!rig.app.mailbox.latest().scene.expanded);
}

#[test]
fn entering_away_collapses_the_scene() {
    let (mut rig, _) = windowed("away-collapses");
    rig.app.on_event(SUMMON);
    assert!(
        rig.app.mailbox.latest().scene.expanded,
        "opened on the desktop"
    );
    flip(&mut rig.app, true);
    let scene = rig.app.mailbox.latest().scene;
    assert!(scene.suppression.away && !scene.expanded);
    flip(&mut rig.app, false);
    let scene = rig.app.mailbox.latest().scene;
    assert!(
        !scene.suppression.away && !scene.expanded,
        "back as the pill"
    );
}

#[test]
fn summon_after_away_with_an_open_island_opens() {
    let (mut rig, window) = windowed("away-open-summon");
    rig.app.on_event(SUMMON);
    flip(&mut rig.app, true);
    rig.app.on_event(SUMMON);
    let scene = rig.app.mailbox.latest().scene;
    assert!(scene.expanded && !scene.suppression.away);
    assert_eq!(
        calls(&window),
        vec!["through false", "away true", "away false"]
    );
}

#[test]
fn a_start_with_a_game_in_front_ends_away() {
    let (mut rig, window) = windowed("away-start");
    rig.app.start_situation(
        plith_shell::ForegroundFacts {
            exe: Some(String::from("game.exe")),
            aumid: None,
            same_monitor: true,
            covers: false,
            quns: plith_core::situation::Quns::D3dFullscreen,
            report_us: 1,
        },
        false,
    );
    assert!(rig.app.mailbox.latest().scene.suppression.away);
    assert_eq!(calls(&window), vec!["through false", "away true"]);
}

#[test]
fn an_unsure_foreground_under_the_flag_stays_other_fullscreen() {
    let (mut rig, _window) = windowed("flag-null-foreground");
    rig.app.on_event(ShellEvent::Fullscreen(true));
    // What the shell sends for no foreground window: no exe, unsure counts as covering and as
    // on the island's monitor.
    rig.app.on_event(ShellEvent::Foreground(covering()));
    assert!(rig.app.mailbox.latest().scene.suppression.away);
}

#[test]
fn a_covering_window_on_another_monitor_keeps_the_island() {
    let (mut rig, window) = windowed("flag-other-monitor");
    rig.app.on_event(ShellEvent::Fullscreen(true));
    rig.app
        .on_event(ShellEvent::Foreground(plith_shell::ForegroundFacts {
            exe: Some(String::from("player.exe")),
            same_monitor: false,
            covers: true,
            quns: plith_core::situation::Quns::Busy,
            ..plith_shell::ForegroundFacts::default()
        }));
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
    assert!(calls(&window).is_empty());
}

#[test]
fn a_start_over_a_covering_window_is_away_on_its_monitor_only() {
    let unknown = |same_monitor| plith_shell::ForegroundFacts {
        exe: Some(String::from("borderless.exe")),
        same_monitor,
        ..plith_shell::ForegroundFacts::default()
    };
    let (mut rig, window) = windowed("start-covers");
    rig.app.start_situation(unknown(true), true);
    assert_eq!(*rig.app.island_now(), plith_core::presence::Island::Away);
    assert_eq!(calls(&window), vec!["through false", "away true"]);
    let (mut rig, window) = windowed("start-covers-other");
    rig.app.start_situation(unknown(false), true);
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
    assert!(calls(&window).is_empty());
}

#[test]
fn the_away_shown_line_names_its_path() {
    assert_eq!(
        super::presence::away_shown_line(Some(12), 4),
        "away: shown (frame 12, 4 ms)"
    );
    assert_eq!(
        super::presence::away_shown_line(None, 400),
        "away: shown (fallback, 400 ms)"
    );
}

fn demo_steps(app: &mut App, steps: Vec<plith_core::demo::DemoStep>) {
    let (tx, queue) = std::sync::mpsc::channel();
    app.attach_demo(queue);
    for step in steps {
        tx.send(step).unwrap();
    }
    app.on_event(ShellEvent::Wake);
}

#[test]
fn demo_game_steps_go_away_and_summon_opens() {
    use plith_core::demo::DemoStep;
    let (mut rig, window) = windowed("demo-game");
    demo_steps(
        &mut rig.app,
        vec![
            DemoStep::Foreground(Some("demo.exe".to_string())),
            DemoStep::Fullscreen(true),
        ],
    );
    assert_eq!(calls(&window), vec!["through false", "away true"]);
    demo_steps(&mut rig.app, vec![DemoStep::Summon]);
    let scene = rig.app.mailbox.latest().scene;
    assert!(scene.expanded && !scene.suppression.away);
    demo_steps(
        &mut rig.app,
        vec![
            DemoStep::Collapse,
            DemoStep::Fullscreen(false),
            DemoStep::Foreground(None),
        ],
    );
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
}
