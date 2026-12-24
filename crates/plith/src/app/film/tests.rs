use super::super::fade::FADE_TIMER;
use super::super::tests::{
    FakeTimers, FakeWindow, calls, inside_pill, pill_texts, running, windowed,
};
use super::*;
use plith_core::gate::REST_MS;
use plith_core::osd::OsdLevel;
use plith_core::page::PageLayers;
use plith_core::scene::{Fade, ShapeCell, ShapeFrame};
use plith_core::settings::change::SettingChange;
use plith_core::situation::Quns;
use plith_shell::{ForegroundFacts, ShellEvent};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

const DIA: &str = "dia.exe";

/// An app with a film process in front and a clock the test moves.
struct Film {
    app: App,
    timers: FakeTimers,
    window: FakeWindow,
    ms: Rc<Cell<f64>>,
}

fn source(id: &str, playing: bool, timeline: bool) -> SourceState {
    SourceState {
        source_id: id.to_owned(),
        playing,
        timeline: timeline.then(|| Timeline {
            position: Duration::from_secs(2870),
            duration: Duration::from_mins(90),
            stamp: SystemTime::now(),
        }),
    }
}

fn front(app: &mut App, exe: &str, covers: bool) {
    app.on_event(ShellEvent::Fullscreen(covers));
    app.on_event(ShellEvent::Foreground(ForegroundFacts {
        exe: Some(exe.to_owned()),
        same_monitor: true,
        covers,
        quns: Quns::Clear,
        ..ForegroundFacts::default()
    }));
}

fn film(name: &str) -> Film {
    let (rig, window) = windowed(&format!("film-{name}"));
    let mut app = rig.app;
    let ms = Rc::new(Cell::new(10_000.0));
    let clock = Rc::clone(&ms);
    app.now = Box::new(move || clock.get() / 1000.0);
    front(&mut app, DIA, true);
    window.0.borrow_mut().clear();
    Film {
        app,
        timers: rig.timers,
        window,
        ms,
    }
}

impl Film {
    fn sources(&mut self, sources: &[SourceState]) {
        self.app.set_film_sources(sources.to_vec());
    }

    fn play(&mut self) {
        self.sources(&[source(DIA, true, true)]);
    }

    /// Pauses and lets the pause settle.
    fn pause(&mut self) {
        self.pause_with(&[source(DIA, false, true)]);
    }

    fn pause_with(&mut self, sources: &[SourceState]) {
        self.sources(sources);
        assert!(running(&self.timers).contains(&FILM_TIMER), "it settles");
        self.ms.set(self.ms.get() + 400.0);
        self.app.on_event(ShellEvent::Timer(FILM_TIMER));
        assert!(!running(&self.timers).contains(&FILM_TIMER));
    }

    fn fade_ran(&mut self) {
        self.app.on_event(ShellEvent::Timer(FADE_TIMER));
    }

    fn away(&self) -> bool {
        self.app.mailbox.latest().scene.suppression.away
    }

    fn fade(&self) -> Fade {
        self.app.mailbox.latest().scene.fade
    }
}

fn paused(name: &str) -> Film {
    let mut f = film(name);
    f.play();
    f.pause();
    f
}

#[test]
fn the_line_is_the_time_left() {
    let mut f = film("line");
    f.play();
    assert!(f.away(), "a playing film shows nothing");
    f.pause();
    assert!(!f.away());
    assert_eq!(pill_texts(&f.app), vec!["KALAN 42:10"]);
}

#[test]
fn a_seek_while_paused_moves_the_line() {
    let mut f = paused("seek");
    let mut at_40 = source(DIA, false, true);
    at_40.timeline.as_mut().unwrap().position = Duration::from_mins(50);
    f.sources(&[at_40]);
    assert_eq!(pill_texts(&f.app), vec!["KALAN 40:00"]);
}

#[test]
fn without_a_timeline_the_look_stays() {
    let mut f = film("no-timeline");
    let look = pill_texts(&f.app);
    f.play();
    f.pause_with(&[source(DIA, false, false)]);
    assert!(!f.away());
    assert!(
        !pill_texts(&f.app).iter().any(|t| t.contains("KALAN")),
        "{look:?}"
    );
}

#[test]
fn the_very_end_shows_no_time() {
    assert_eq!(line_of(Some(0), Lang::Tr), None);
    assert_eq!(line_of(None, Lang::Tr), None);
    assert_eq!(
        line_of(Some(2530), Lang::Tr).as_deref(),
        Some("KALAN 42:10")
    );
}

#[test]
fn the_hidden_look_stays_hidden() {
    let mut f = film("hidden-look");
    f.app.settings.look = IdleLook::Hidden;
    f.play();
    f.pause();
    assert!(f.away());
    assert!(calls(&f.window).is_empty());
}

#[test]
fn a_look_change_over_a_paused_film_follows() {
    let mut f = paused("look-change");
    f.app.change(SettingChange::Look(IdleLook::Hidden));
    f.fade_ran();
    assert!(f.away());
}

#[test]
fn another_playing_source_keeps_the_film_paused() {
    let mut f = film("spotify");
    let spotify = || source("Spotify.exe", true, true);
    f.sources(&[spotify(), source(DIA, true, true)]);
    f.pause_with(&[spotify(), source(DIA, false, true)]);
    assert!(!f.away());
    assert_eq!(pill_texts(&f.app), vec!["KALAN 42:10"]);
}

#[test]
fn a_playing_source_of_the_same_app_wins() {
    let sources = [source(DIA, false, true), source(DIA, true, true)];
    assert!(source_of(&sources, DIA, None).unwrap().playing);
    assert_eq!(source_of(&sources, "code.exe", None), None);
}

#[test]
fn a_packaged_source_is_found_by_its_id() {
    let id = "Netflix.App_abc!Netflix";
    let sources = [source(id, true, true)];
    let host = "applicationframehost.exe";
    assert!(source_of(&sources, host, Some(id)).is_some());
    assert_eq!(source_of(&sources, host, None), None);
}

#[test]
fn a_volume_change_on_the_pause_pill_is_a_brief() {
    let mut f = paused("brief");
    // The last drawn frame is on the pill's shape, as once the fade in has run.
    let rest = f.app.mailbox.latest().scene.target();
    let drawn = Arc::new(ShapeCell::default());
    drawn.publish(ShapeFrame {
        shape: rest,
        previous: rest,
        generation: 1,
        pages: PageLayers::of(&[]),
    });
    f.app.feed.as_mut().unwrap().set_shapes(drawn);
    f.app.on_event(ShellEvent::Wake);
    f.app.feed.as_mut().unwrap().services().set_volume(30);
    f.app.on_event(ShellEvent::Wake);
    let facts = |f: &Film| f.app.feed.as_ref().unwrap().idle_facts().unwrap().clone();
    assert!(facts(&f).brief.is_some());
    assert!(facts(&f).film.is_some(), "the line waits under the brief");
    f.app
        .on_event(ShellEvent::Timer(super::super::feed::brief::BRIEF_TIMER));
    assert!(facts(&f).brief.is_none());
    assert_eq!(pill_texts(&f.app), vec!["KALAN 42:10"]);
}

/// The levels the seal gets for one volume change while `exe` is in front.
fn seal_levels(name: &str, exe: &str, playing: bool) -> Vec<OsdLevel> {
    let mut f = film(name);
    front(&mut f.app, exe, true);
    if playing {
        f.sources(&[source(exe, true, true)]);
    }
    let shown: Rc<RefCell<Vec<OsdLevel>>> = Rc::default();
    let sink = Rc::clone(&shown);
    f.app
        .set_osd(Box::new(move |level| sink.borrow_mut().push(level)));
    f.app.feed.as_mut().unwrap().services().set_volume(30);
    f.app.on_event(ShellEvent::Wake);
    let levels = shown.borrow().clone();
    assert!(!levels.is_empty(), "the level reached the seal");
    levels
}

#[test]
fn a_level_during_a_film_is_slim() {
    assert!(seal_levels("slim", DIA, true).iter().all(|l| l.slim));
}

#[test]
fn a_level_over_other_fullscreen_is_not_slim() {
    assert!(
        seal_levels("full", "slides.exe", false)
            .iter()
            .all(|l| !l.slim)
    );
}

#[test]
fn a_level_in_a_game_is_not_slim() {
    let mut f = film("game-seal");
    f.play();
    f.app.settings.games.toggle(DIA);
    f.app.situation_to_presence();
    let shown: Rc<RefCell<Vec<OsdLevel>>> = Rc::default();
    let sink = Rc::clone(&shown);
    f.app
        .set_osd(Box::new(move |level| sink.borrow_mut().push(level)));
    f.app
        .on_event(ShellEvent::Timer(super::super::feed::hint::HINT_TIMER));
    f.app.feed.as_mut().unwrap().services().set_volume(30);
    f.app.on_event(ShellEvent::Wake);
    assert!(!shown.borrow().is_empty() && shown.borrow().iter().all(|l| !l.slim));
}

#[test]
fn a_pause_fades_in() {
    let mut f = film("fade-in");
    f.play();
    f.pause();
    assert_eq!(f.fade(), Fade::In);
    assert_eq!(calls(&f.window).last().unwrap(), "away false");
}

#[test]
fn play_fades_out_then_hides() {
    let mut f = paused("fade-out");
    // The pointer rests on the pill, so the pill takes clicks until the fade starts.
    f.app.on_event(ShellEvent::Pointer(inside_pill()));
    f.ms.set(f.ms.get() + f64::from(u32::try_from(REST_MS).unwrap()));
    f.app.on_event(ShellEvent::Pointer(inside_pill()));
    assert_eq!(calls(&f.window).last().unwrap(), "through false");
    f.play();
    assert_eq!(f.fade(), Fade::Out);
    assert!(!f.away(), "up until the fade ran");
    assert!(f.app.input_blocked());
    assert_eq!(calls(&f.window).last().unwrap(), "through true");
    assert_eq!(pill_texts(&f.app), vec!["KALAN 42:10"], "it keeps its line");
    f.fade_ran();
    assert!(f.away());
    assert_eq!(calls(&f.window).last().unwrap(), "away true");
    assert!(!running(&f.timers).contains(&FADE_TIMER));
}

#[test]
fn pause_during_the_fade_out_keeps_the_window() {
    let mut f = paused("turnaround");
    f.play();
    f.pause();
    assert_eq!(f.fade(), Fade::In);
    assert!(!running(&f.timers).contains(&FADE_TIMER));
    f.fade_ran();
    assert!(!f.away(), "a late tick hides nothing");
    assert!(!f.app.input_blocked());
}

#[test]
fn other_shows_have_no_fade() {
    let mut f = film("no-fade");
    front(&mut f.app, "explorer.exe", false);
    assert!(!f.away());
    assert_eq!(f.fade(), Fade::None);
    front(&mut f.app, "slides.exe", true);
    assert!(f.away(), "hidden at once");
    assert_eq!(f.fade(), Fade::None);
}

#[test]
fn leaving_a_playing_film_shows_the_pill_opaque() {
    let mut f = film("leave");
    f.play();
    assert_eq!(f.fade(), Fade::Out, "the hidden window waits transparent");
    front(&mut f.app, "explorer.exe", false);
    assert!(!f.away());
    assert_eq!(f.fade(), Fade::None);
}

#[test]
fn alt_tab_from_a_paused_film_and_back_keeps_the_time() {
    let mut f = paused("alt-tab");
    front(&mut f.app, "explorer.exe", false);
    assert!(!pill_texts(&f.app).iter().any(|t| t.contains("KALAN")));
    front(&mut f.app, DIA, true);
    assert_eq!(pill_texts(&f.app), vec!["KALAN 42:10"]);
}

#[test]
fn a_player_closed_behind_another_window_ends_the_film() {
    let mut f = paused("closed");
    // The real order: the desktop is in front before the session is gone.
    front(&mut f.app, "explorer.exe", false);
    f.sources(&[]);
    f.sources(&[source(DIA, false, true)]);
    front(&mut f.app, DIA, true);
    assert!(f.away(), "a film not seen playing shows no pill");
}

#[test]
fn a_packaged_film_outlives_another_session() {
    let id = "Netflix.App_abc!Netflix";
    let host = |app: &mut App| {
        app.on_event(ShellEvent::Fullscreen(true));
        app.on_event(ShellEvent::Foreground(ForegroundFacts {
            exe: Some(String::from("applicationframehost.exe")),
            aumid: Some(id.to_owned()),
            same_monitor: true,
            covers: true,
            quns: Quns::Clear,
            ..ForegroundFacts::default()
        }));
    };
    let mut f = film("packaged");
    host(&mut f.app);
    f.sources(&[source(id, true, true)]);
    f.pause_with(&[source(id, false, true)]);
    front(&mut f.app, "explorer.exe", false);
    f.sources(&[source(id, false, true), source("Spotify.exe", true, true)]);
    host(&mut f.app);
    assert_eq!(pill_texts(&f.app), vec!["KALAN 42:10"]);
}

#[test]
fn an_island_opened_over_a_pause_stays_until_it_collapses() {
    let mut f = paused("opened");
    super::super::tests::click_pill(&mut f.app);
    assert!(f.app.mailbox.latest().scene.expanded);
    f.play();
    assert!(!f.away() && f.app.mailbox.latest().scene.expanded);
    f.app.presence_collapsed();
    f.fade_ran();
    assert!(f.away());
}

/// The orders seen on screen (2026-12-24 log): every one ends on the desktop with the window up
/// and opaque, in either look.
fn ends_opaque(name: &str, look: IdleLook, steps: impl Fn(&mut Film)) {
    let mut f = film(name);
    f.app.settings.look = look;
    f.play();
    steps(&mut f);
    front(&mut f.app, "explorer.exe", false);
    let fade = f.fade();
    assert!(
        !f.away() && fade != Fade::Out,
        "{name} {look:?}: away {} fade {fade:?}",
        f.away()
    );
}

#[test]
fn every_seen_order_ends_opaque_on_the_desktop() {
    for look in [IdleLook::default(), IdleLook::Hidden] {
        ends_opaque("o1", look, |_| {});
        ends_opaque("o2", look, Film::pause);
        ends_opaque("o3", look, |f| {
            f.pause();
            f.play();
        });
        ends_opaque("o4", look, |f| {
            f.pause();
            f.play();
            f.fade_ran();
        });
        ends_opaque("o5", look, |f| f.sources(&[source(DIA, false, true)]));
        ends_opaque("o6", look, |f| {
            f.pause();
            f.play();
            f.fade_ran();
            f.pause();
        });
    }
}
