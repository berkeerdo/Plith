use super::*;
use crate::app::feed::{CLOCK_TIMER, Timers};
use crate::app::idle_facts::Idle;
use crate::services::fixture::FixtureServices;
use plith_core::launch::Fixture;
use plith_core::pages::idle_pill::idle_pill;
use plith_core::scene::{Scene, SceneMailbox, ShapeCell};
use plith_core::settings::IdleLook;
use plith_core::settings::Settings;
use plith_host::log::Stamp;
use plith_shell::ShellEvent;
use std::cell::Cell;
use std::collections::BTreeSet;

/// Records which timers run.
#[derive(Clone, Default)]
struct FakeTimers(Rc<RefCell<BTreeSet<usize>>>);

impl Timers for FakeTimers {
    fn set(&self, id: usize, _ms: u32) {
        self.0.borrow_mut().insert(id);
    }

    fn kill(&self, id: usize) {
        self.0.borrow_mut().remove(&id);
    }
}

impl FakeTimers {
    fn clock(&self) -> bool {
        self.0.borrow().contains(&CLOCK_TIMER)
    }
}

fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("plith-sheet-clock-{}", std::process::id()))
}

/// A collapsed app on the banana fixture showing the plain look, its timers and its minute.
fn plain_app() -> (App, FakeTimers, Rc<Cell<u16>>) {
    plain_app_in(&folder())
}

/// Plain app logging into its own folder, for tests that run beside the others.
fn plain_app_in(dir: &std::path::Path) -> (App, FakeTimers, Rc<Cell<u16>>) {
    let log = LogFile::open_at(&dir.join("plith.log")).unwrap();
    let mailbox = Arc::new(SceneMailbox::new(Scene::default(), Arc::default()));
    let mut app = App::new(
        mailbox,
        Arc::new(ShapeCell::default()),
        Arc::new(log),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let timers = FakeTimers::default();
    let minute = Rc::new(Cell::new(5_u16));
    let clock = {
        let minute = Rc::clone(&minute);
        Box::new(move || Stamp {
            year: 2026,
            month: 11,
            day: 20,
            hour: 10,
            minute: minute.get(),
            second: 0,
            millis: 0,
        })
    };
    let mut feed = Feed::new(
        Box::new(FixtureServices::new(Fixture::Banana)),
        Box::new(timers.clone()),
        clock,
        Lang::Tr,
        &app.mailbox,
    );
    let plain = Settings {
        look: IdleLook::Plain,
        ..Settings::default()
    };
    feed.set_idle(Idle::new(plain.clone(), Lang::Tr), &app.mailbox);
    app.attach_feed(feed);
    app.set_settings(plain);
    (app, timers, minute)
}

/// The time in the idle facts the previews are built from.
fn time_of(app: &App) -> String {
    let feed = app.feed.as_ref().unwrap();
    feed.idle_facts().unwrap().time.clone()
}

#[test]
fn the_open_window_runs_the_minute_clock_for_its_previews() {
    let (mut app, timers, minute) = plain_app();
    assert!(!app.mailbox.latest().scene.expanded);
    assert!(!timers.clock(), "collapsed plain look: no clock");

    app.sheet_clock(true);
    assert!(timers.clock(), "the window wants the minute");

    // The tick rebuilds the idle facts although the plain pill shows no time.
    let before = time_of(&app);
    minute.set(6);
    app.on_event(ShellEvent::Timer(CLOCK_TIMER));
    assert_ne!(before, time_of(&app));
    assert!(timers.clock(), "armed again for the next minute");

    app.sheet_clock(false);
    assert!(!timers.clock(), "closed: back to no clock");
    drop(app);
    std::fs::remove_dir_all(folder()).unwrap();
}

fn long_title_facts(scroll_start: Option<std::time::SystemTime>) -> IdleFacts {
    IdleFacts {
        time: String::from("10:05"),
        turn: None,
        now_sky: None,
        playing: Some((
            String::from("A Very Long Song Title That Cannot Fit"),
            String::from("Artist"),
        )),
        seal: plith_core::pages::pill::PillFacts {
            output: String::from("G733"),
            value: Some(62),
            state: plith_core::pages::pill::PillState::Live,
        },
        sound: None,
        lang: Lang::En,
        scroll_start,
        hint: None,
        brief: None,
        film: None,
    }
}

fn has_live(list: &DisplayList) -> bool {
    list.nodes
        .iter()
        .any(|n| matches!(n, plith_core::draw::Node::Live(_)))
}

#[test]
fn previews_show_the_title_while_its_scroll_runs() {
    let running = long_title_facts(Some(std::time::SystemTime::UNIX_EPOCH));
    let karot = IdleLook::ALL.iter().position(|l| *l == IdleLook::Karot);
    let live = idle_pill(IdleLook::Karot, &running);
    assert!(has_live(&live), "the real pill scrolls");
    let previews = static_previews(&running, true);
    assert!(previews.iter().all(|list| !has_live(list)));
    assert_eq!(
        previews[karot.unwrap()].as_ref(),
        &idle_pill(IdleLook::Karot, &long_title_facts(None))
    );
}

#[test]
fn the_karot_preview_matches_the_pill_while_the_weather_is_off() {
    let facts = long_title_facts(None);
    let karot = IdleLook::ALL
        .iter()
        .position(|l| *l == IdleLook::Karot)
        .unwrap();
    let texts = |list: &DisplayList| -> Vec<String> {
        list.nodes
            .iter()
            .filter_map(|n| match n {
                plith_core::draw::Node::Text { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect()
    };
    let on = static_previews(&facts, true);
    assert!(texts(&on[karot]).len() > 1, "the title beside the clock");
    let off = static_previews(&facts, false);
    // No weather in the facts: the preview is the pill itself, title fallback included.
    assert_eq!(off[karot].as_ref(), &idle_pill(IdleLook::Karot, &facts));
    assert!(texts(&off[karot]).len() > 1, "the title beside the clock");
    assert_eq!(off[1..], on[1..], "the other looks are the same");
}

/// Whether the Look section built from these facts draws the Fallback line of the Vurgu row.
fn shows_fallback(facts: &SheetFacts) -> bool {
    use plith_core::draw::Node;
    use plith_core::sheet::sheet_build;
    let view = SheetView {
        section: Section::Look,
        ..SheetView::default()
    };
    let line = sheet_text(SheetText::ShiftFallback, facts.lang);
    let head: String = line.chars().take(12).collect();
    sheet_build(facts, &view).0.nodes.iter().any(|n| match n {
        Node::Text { text, .. } => text.starts_with(&head),
        _ => false,
    })
}

#[test]
fn a_windows_accent_change_makes_the_open_window_rebuild() {
    use plith_core::theme::colour::Rgb;
    use plith_core::theme::registry::AccentPick;
    let dir = std::env::temp_dir().join(format!("plith-sheet-shown-{}", std::process::id()));
    let (mut app, _timers, _minute) = plain_app_in(&dir);
    app.change(SettingChange::Accent(
        app.settings.theme.clone(),
        Some(AccentPick::Windows),
    ));
    app.on_windows_accent(Some(Rgb::parse("#0078D4").unwrap()));
    let blue = app.sheet_facts();
    assert!(!shows_fallback(&blue));

    app.on_windows_accent(Some(Rgb::parse("#808080").unwrap()));
    let grey = app.sheet_facts();
    assert!(shows_fallback(&grey), "the row says why");
    assert_ne!(shown(&blue), shown(&grey), "the open window rebuilds");

    app.on_windows_accent(Some(Rgb::parse("#0078D4").unwrap()));
    assert_eq!(shown(&app.sheet_facts()), shown(&blue));
    drop(app);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn outputs_hotkey_status_and_labels_make_the_open_window_rebuild() {
    use plith_core::sheet::{BoundRow, OutputRow};
    let dir = std::env::temp_dir().join(format!("plith-sheet-facts-{}", std::process::id()));
    let (app, _timers, _minute) = plain_app_in(&dir);
    let base = app.sheet_facts();

    let mut plugged = base.clone();
    plugged.outputs.push(OutputRow {
        id: String::from("dev1"),
        name: String::from("Speakers"),
    });
    assert_ne!(shown(&base), shown(&plugged), "a plugged device");

    let mut taken = base.clone();
    taken.bound[0].1 = BoundRow::Taken;
    assert_ne!(shown(&base), shown(&taken), "a registration result");

    let mut labelled = base.clone();
    labelled.labels[1] = String::from("Ctrl+Alt+B");
    assert_ne!(shown(&base), shown(&labelled), "a label");
    drop(app);
    std::fs::remove_dir_all(dir).ok();
}
