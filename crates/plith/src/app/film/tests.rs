use super::super::fade::FADE_TIMER;
use super::super::tests::{FakeTimers, FakeWindow, calls, inside_pill, running, windowed};
use super::*;
use plith_core::brief::Brief;
use plith_core::gate::REST_MS;
use plith_core::osd::OsdLevel;
use plith_core::page::PageLayers;
use plith_core::scene::{Fade, ShapeCell, ShapeFrame};
use plith_core::settings::IdleLook;
use plith_core::settings::change::SettingChange;
use plith_core::situation::Quns;
use plith_core::situation::film::PAUSE_SETTLE_MS;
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
        let settle = Duration::from_millis(PAUSE_SETTLE_MS).as_secs_f64() * 1000.0;
        self.ms.set(self.ms.get() + settle);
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

    /// The brief the pill shows.
    fn brief(&self) -> Option<Brief> {
        self.app.feed.as_ref()?.idle_facts()?.brief.clone()
    }

    /// The pause brief's moment runs out.
    fn moment_ends(&mut self) {
        assert!(
            running(&self.timers).contains(&PAUSE_TIMER),
            "the moment runs"
        );
        self.app.on_event(ShellEvent::Timer(PAUSE_TIMER));
    }
}

/// The pause brief at the demo timeline: 2530 of 5400 seconds left.
fn pause_at_42_10() -> Brief {
    Brief::Paused(Some(FilmTime {
        left_s: 2530,
        length_s: 5400,
    }))
}

fn paused(name: &str) -> Film {
    let mut f = film(name);
    f.play();
    f.pause();
    f
}

#[test]
fn a_pause_shows_the_time_left_as_a_brief() {
    let mut f = film("brief-time");
    f.play();
    assert!(f.away(), "a playing film shows nothing");
    f.pause();
    assert!(!f.away());
    assert_eq!(f.brief(), Some(pause_at_42_10()));
}

#[test]
fn the_moment_ends_and_the_window_goes_away() {
    let mut f = paused("moment");
    f.moment_ends();
    assert_eq!(f.fade(), Fade::Out);
    f.fade_ran();
    assert!(f.away(), "the film is still paused, the window is gone");
    let mut at_40 = source(DIA, false, true);
    at_40.timeline.as_mut().unwrap().position = Duration::from_mins(50);
    f.sources(&[at_40]);
    assert!(f.away(), "a seek while paused brings nothing back");
}

#[test]
fn a_pause_after_play_shows_again() {
    let mut f = paused("again");
    f.moment_ends();
    f.fade_ran();
    f.play();
    f.pause();
    assert!(!f.away());
    assert_eq!(f.brief(), Some(pause_at_42_10()));
}

#[test]
fn a_pause_without_a_timeline_says_paused() {
    let mut f = film("no-timeline");
    f.play();
    f.pause_with(&[source(DIA, false, false)]);
    assert!(!f.away());
    assert_eq!(f.brief(), Some(Brief::Paused(None)));
}

#[test]
fn the_hidden_look_shows_the_pause_too() {
    let mut f = film("hidden-look");
    f.app.settings.look = IdleLook::Hidden;
    f.play();
    f.pause();
    assert!(!f.away());
    assert_eq!(f.brief(), Some(pause_at_42_10()));
}

#[test]
fn a_look_change_over_a_paused_film_follows() {
    let mut f = paused("look-change");
    f.app.change(SettingChange::Look(IdleLook::Hidden));
    f.moment_ends();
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
    assert_eq!(f.brief(), Some(pause_at_42_10()));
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

/// A paused film whose pill has settled on its shape, then a volume change to `volume`.
fn level_over_pause(name: &str, volume: u8) -> Film {
    let mut f = paused(name);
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
    f.app.feed.as_mut().unwrap().services().set_volume(volume);
    f.app.on_event(ShellEvent::Wake);
    f
}

#[test]
fn a_volume_change_during_the_pause_brief_takes_its_place() {
    let mut f = level_over_pause("brief", 30);
    assert!(matches!(f.brief(), Some(Brief::Level(_))));
    f.app
        .on_event(ShellEvent::Timer(super::super::feed::brief::BRIEF_TIMER));
    assert!(f.brief().is_none());
}

#[test]
fn a_volume_brief_in_the_moment_holds_its_full_time() {
    let mut f = level_over_pause("level-holds", 30);
    f.moment_ends();
    assert_ne!(f.fade(), Fade::Out, "the level brief is still held");
    assert!(matches!(f.brief(), Some(Brief::Level(_))));
    f.app
        .on_event(ShellEvent::Timer(super::super::feed::brief::BRIEF_TIMER));
    assert_eq!(f.fade(), Fade::Out, "the moment ends with the level brief");
    f.fade_ran();
    assert!(f.away());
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
fn a_level_over_a_film_reaches_the_sink() {
    assert_eq!(seal_levels("film-seal", DIA, true)[0].percent, 30);
}

#[test]
fn a_level_over_other_fullscreen_reaches_the_sink() {
    assert_eq!(seal_levels("full", "slides.exe", false)[0].percent, 30);
}

#[test]
fn a_level_in_a_game_reaches_the_sink() {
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
    assert!(!shown.borrow().is_empty());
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
    assert!(
        !running(&f.timers).contains(&PAUSE_TIMER),
        "play ends the moment"
    );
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
fn alt_tab_back_to_a_paused_film_shows_the_pause_again() {
    let mut f = paused("alt-tab");
    front(&mut f.app, "explorer.exe", false);
    assert!(
        !running(&f.timers).contains(&PAUSE_TIMER),
        "the desktop ends the moment"
    );
    f.app
        .on_event(ShellEvent::Timer(super::super::feed::brief::BRIEF_TIMER));
    front(&mut f.app, DIA, true);
    assert_eq!(f.brief(), Some(pause_at_42_10()));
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
    f.app
        .on_event(ShellEvent::Timer(super::super::feed::brief::BRIEF_TIMER));
    host(&mut f.app);
    assert_eq!(f.brief(), Some(pause_at_42_10()));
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
        ends_opaque("o7", look, |f| {
            f.pause();
            f.moment_ends();
            f.fade_ran();
        });
    }
}

#[test]
fn the_moment_ending_keeps_an_opened_island() {
    let mut f = paused("opened-moment");
    super::super::tests::click_pill(&mut f.app);
    f.moment_ends();
    assert!(!f.away() && f.app.mailbox.latest().scene.expanded);
}
