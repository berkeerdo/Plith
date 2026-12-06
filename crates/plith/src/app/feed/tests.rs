use super::*;
use crate::app::idle_facts::Idle;
use crate::services::fixture::FixtureServices;
use crate::services::{Changes, LevelSource};
use plith_core::lang::Lang;
use plith_core::launch::Fixture;
use plith_core::osd::{OsdLevel, OsdMeter};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

/// Services whose facts the test sets; every write is ignored.
struct FakeServices {
    facts: Rc<RefCell<Facts>>,
    /// What the next drain reports.
    drained: Rc<Cell<Changes>>,
}

impl Services for FakeServices {
    fn drain(&mut self) -> Changes {
        self.drained.get()
    }

    fn facts(&self) -> Facts {
        self.facts.borrow().clone()
    }

    fn level_source(&self) -> LevelSource {
        Box::new(|| None)
    }

    fn set_default_endpoint(&mut self, _id: &str) {}
    fn toggle_route(&mut self, _strip: usize, _bus: usize) {}
    fn toggle_mic(&mut self) {}
    fn set_volume(&mut self, _percent: u8) {}
    fn set_brightness(&mut self, _percent: u8) {}
    fn play_pause(&mut self) {}
    fn next(&mut self) {}
    fn previous(&mut self) {}
    fn seek(&mut self, _position: Duration) {}
}

/// What the feed asked of its timers: `Some(ms)` for a set, `None` for a kill, in order.
pub(super) type TimerLog = Rc<RefCell<Vec<(usize, Option<u32>)>>>;

struct RecTimers(TimerLog);

impl Timers for RecTimers {
    fn set(&self, id: usize, ms: u32) {
        self.0.borrow_mut().push((id, Some(ms)));
    }

    fn kill(&self, id: usize) {
        self.0.borrow_mut().push((id, None));
    }
}

pub(super) fn stamp() -> Stamp {
    Stamp {
        year: 2026,
        month: 11,
        day: 17,
        hour: 9,
        minute: 5,
        second: 0,
        millis: 0,
    }
}

pub(super) struct Rig {
    pub(super) feed: Feed,
    pub(super) mailbox: SceneMailbox,
    pub(super) facts: Rc<RefCell<Facts>>,
    pub(super) drained: Rc<Cell<Changes>>,
    pub(super) shown: Rc<RefCell<Vec<OsdLevel>>>,
    pub(super) timers: TimerLog,
}

pub(super) fn rig() -> Rig {
    let mut rig = rig_without_sink();
    let sink = Rc::clone(&rig.shown);
    rig.feed
        .set_osd(Box::new(move |level| sink.borrow_mut().push(level)));
    rig
}

/// A rig with no OSD sink installed, as in a demo run.
pub(super) fn rig_without_sink() -> Rig {
    rig_with_volume(Some((0.5, false)))
}

/// A rig without a sink whose services start with `attached` as the output volume.
fn rig_with_volume(attached: Option<(f32, bool)>) -> Rig {
    let mut base = FixtureServices::new(Fixture::Bare).facts();
    base.audio.attached = attached;
    base.system.brightness = None;
    let facts = Rc::new(RefCell::new(base));
    let drained = Rc::new(Cell::new(Changes::AUDIO));
    let mailbox = SceneMailbox::new(Scene::default(), Arc::default());
    let timers = TimerLog::default();
    let feed = Feed::new(
        Box::new(FakeServices {
            facts: Rc::clone(&facts),
            drained: Rc::clone(&drained),
        }),
        Box::new(RecTimers(Rc::clone(&timers))),
        Box::new(stamp),
        Lang::Tr,
        &mailbox,
    );
    let shown = Rc::new(RefCell::new(Vec::new()));
    Rig {
        feed,
        mailbox,
        facts,
        drained,
        shown,
        timers,
    }
}

pub(super) fn set_volume(rig: &Rig, scalar: f32) {
    rig.facts.borrow_mut().audio.attached = Some((scalar, false));
}

pub(super) fn open_page(rig: &Rig, page: usize) {
    let _ = rig.mailbox.update(|scene| Scene {
        expanded: true,
        page,
        ..scene
    });
}

#[test]
fn no_osd_on_first_drain() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty());
}

#[test]
fn volume_change_reaches_the_sink() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    let shown = rig.shown.borrow();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].meter, OsdMeter::Volume);
    assert_eq!(shown[0].percent, 80);
}

#[test]
fn a_mute_carries_the_muted_word_of_the_feed_language() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    rig.facts.borrow_mut().audio.attached = Some((0.5, true));
    rig.feed.on_wake(&rig.mailbox);
    let shown = rig.shown.borrow();
    assert_eq!(shown.len(), 1);
    assert!(shown[0].muted);
    assert_eq!(shown[0].muted_word, "SESSİZ");
}

#[test]
fn open_audio_page_keeps_volume_quiet() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    open_page(&rig, 0);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty());
}

#[test]
fn a_wake_without_changes_takes_no_reading() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    // The facts moved but no change is reported: nothing is read, so nothing is shown.
    rig.drained.set(Changes::NONE);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty());
    // The next reported change still compares against the baseline of the first wake.
    rig.drained.set(Changes::AUDIO);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}

#[test]
fn a_wake_without_changes_keeps_the_baseline() {
    let mut rig = rig();
    rig.drained.set(Changes::NONE);
    rig.feed.on_wake(&rig.mailbox);
    rig.drained.set(Changes::AUDIO);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}

#[test]
fn a_change_on_the_first_wake_shows() {
    // A demo or fixture run: the services hold their values from the start and the first wake
    // is the change itself. The baseline is what the feed was built with.
    let mut rig = rig();
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}

#[test]
fn a_new_sink_keeps_the_baseline() {
    // The OSD link connects (or reconnects) after start: the next key still shows.
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    let sink = Rc::clone(&rig.shown);
    rig.feed
        .set_osd(Box::new(move |level| sink.borrow_mut().push(level)));
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}

#[test]
fn values_arriving_after_start_show_nothing() {
    // Real services start empty; their first values are meters appearing, not changes.
    let mut rig = rig_with_volume(None);
    let sink = Rc::clone(&rig.shown);
    rig.feed
        .set_osd(Box::new(move |level| sink.borrow_mut().push(level)));
    set_volume(&rig, 0.5);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty());
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}

#[test]
fn another_open_page_still_shows_volume() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    open_page(&rig, 1);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}

fn playing_pill_texts(mailbox: &SceneMailbox) -> Vec<String> {
    mailbox
        .latest()
        .content
        .pill
        .nodes
        .iter()
        .filter_map(|n| match n {
            plith_core::draw::Node::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn set_suppressed(rig: &Rig, fullscreen: bool) {
    let _ = rig.mailbox.update(|scene| Scene {
        suppression: plith_core::scene::Suppression {
            away: fullscreen,
            ..Default::default()
        },
        ..scene
    });
}

#[test]
fn a_media_wake_while_suppressed_publishes_nothing_and_unsuppress_publishes_once() {
    use plith_core::settings::{IdleLook, Settings};
    let mut rig = rig();
    {
        let mut facts = rig.facts.borrow_mut();
        facts.media.has_session = true;
        facts.media.playing = true;
        facts.media.title = "First".to_string();
        facts.media.artist = "Band".to_string();
    }
    let settings = Settings {
        look: IdleLook::Playing,
        ..Settings::default()
    };
    rig.feed
        .set_idle(Idle::new(settings, Lang::En), &rig.mailbox);
    rig.feed.on_wake(&rig.mailbox);
    set_suppressed(&rig, true);
    rig.feed.on_wake(&rig.mailbox);
    let generation = rig.mailbox.latest().generation;
    let before = playing_pill_texts(&rig.mailbox);

    rig.facts.borrow_mut().media.title = "Second".to_string();
    rig.drained.set(Changes::MEDIA);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().generation, generation, "no publish");
    assert_eq!(playing_pill_texts(&rig.mailbox), before);

    set_suppressed(&rig, false);
    let scene_generation = rig.mailbox.latest().generation;
    rig.drained.set(Changes::NONE);
    rig.feed.on_wake(&rig.mailbox);
    let after = playing_pill_texts(&rig.mailbox);
    assert!(after.iter().any(|t| t.contains("Second")), "{after:?}");
    let published = rig.mailbox.latest().generation - scene_generation;
    assert!(published >= 1);
    // Nothing more follows: the catch-up was taken once.
    let settled = rig.mailbox.latest().generation;
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().generation, settled);
}

pub(super) fn page_labels(mailbox: &SceneMailbox, page: usize) -> Vec<String> {
    mailbox.latest().content.pages[page]
        .nodes
        .iter()
        .filter_map(|n| match n {
            plith_core::draw::Node::Text {
                text,
                style: plith_core::draw::TextStyle::Label,
                ..
            } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_feed_builds_pages_in_its_language() {
    let mailbox = SceneMailbox::new(Scene::default(), Arc::default());
    let facts = Rc::new(RefCell::new(FixtureServices::new(Fixture::Bare).facts()));
    let feed = Feed::new(
        Box::new(FakeServices {
            facts: Rc::clone(&facts),
            drained: Rc::new(Cell::new(Changes::default())),
        }),
        Box::new(RecTimers(TimerLog::default())),
        Box::new(stamp),
        Lang::De,
        &mailbox,
    );
    assert_eq!(feed.lang(), Lang::De);
    // No idle wiring: the pages and the seal pill still read the feed's language.
    let tabs = page_labels(&mailbox, PageId::Shelf.index());
    assert_eq!(&tabs[..4], ["AUDIO", "MEDIEN", "ABLAGE", "SYSTEM"]);
    let welcome = page_labels(&mailbox, PageId::Welcome.index());
    assert_eq!(&welcome[..4], ["AUDIO", "MEDIEN", "ABLAGE", "SYSTEM"]);
}

const LONG_TITLE: &str = "A title far too long for the Karot box";

/// A Karot feed playing the long title, its wall clock set by `seconds`.
fn scroll_rig(seconds: &Rc<Cell<u64>>) -> Rig {
    use plith_core::settings::{IdleLook, Settings};
    let mut rig = rig();
    {
        let mut facts = rig.facts.borrow_mut();
        facts.media.has_session = true;
        facts.media.playing = true;
        facts.media.title = LONG_TITLE.to_string();
    }
    rig.drained.set(Changes::MEDIA);
    rig.feed.on_wake(&rig.mailbox);
    rig.drained.set(Changes::NONE);
    let seconds = Rc::clone(seconds);
    let idle = Idle::new(
        Settings {
            look: IdleLook::Karot,
            ..Settings::default()
        },
        Lang::En,
    )
    .with_wall(Box::new(move || {
        std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(seconds.get())
    }));
    rig.feed.set_idle(idle, &rig.mailbox);
    rig
}

/// The start of the scroll node in the published pill, if there is one.
fn scroll_start(mailbox: &SceneMailbox) -> Option<std::time::SystemTime> {
    mailbox
        .latest()
        .content
        .pill
        .nodes
        .iter()
        .find_map(|n| match n {
            plith_core::draw::Node::Live(plith_core::draw::LiveNode::Scroll { start, .. }) => {
                Some(*start)
            }
            _ => None,
        })
}

fn epoch(seconds: u64) -> std::time::SystemTime {
    std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

#[test]
fn hover_restarts_finished_scroll() {
    let seconds = Rc::new(Cell::new(100));
    let mut rig = scroll_rig(&seconds);
    assert_eq!(
        scroll_start(&rig.mailbox),
        Some(epoch(100)),
        "set_idle saw the track"
    );
    // The run of this title is well under a hundred seconds.
    seconds.set(200);
    rig.feed.hover_pill(&rig.mailbox);
    assert_eq!(scroll_start(&rig.mailbox), Some(epoch(200)));
}

#[test]
fn hover_during_run_keeps_start() {
    let seconds = Rc::new(Cell::new(100));
    let mut rig = scroll_rig(&seconds);
    seconds.set(101);
    let generation = rig.mailbox.latest().generation;
    rig.feed.hover_pill(&rig.mailbox);
    assert_eq!(scroll_start(&rig.mailbox), Some(epoch(100)));
    assert_eq!(rig.mailbox.latest().generation, generation, "no publish");
}

#[test]
fn hover_restarts_after_clock_moved_back() {
    let seconds = Rc::new(Cell::new(7200));
    let mut rig = scroll_rig(&seconds);
    assert_eq!(scroll_start(&rig.mailbox), Some(epoch(7200)));
    // The wall clock steps back an hour: the old start lies in the future, which is no run.
    seconds.set(3600);
    rig.feed.hover_pill(&rig.mailbox);
    assert_eq!(scroll_start(&rig.mailbox), Some(epoch(3600)));
}

#[test]
fn hover_over_a_fitting_title_publishes_nothing() {
    let seconds = Rc::new(Cell::new(100));
    let mut rig = scroll_rig(&seconds);
    rig.facts.borrow_mut().media.title = "Short".to_string();
    rig.drained.set(Changes::MEDIA);
    rig.feed.on_wake(&rig.mailbox);
    seconds.set(900);
    let generation = rig.mailbox.latest().generation;
    rig.feed.hover_pill(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().generation, generation);
}
