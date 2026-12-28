use super::*;

const DIA: Option<&str> = Some("dia.exe");
const PLAYING: Option<FilmSource> = Some(FilmSource {
    playing: true,
    time: Some(FilmTime {
        left_s: 3000,
        length_s: 5400,
    }),
});
const PAUSED: Option<FilmSource> = Some(FilmSource {
    playing: false,
    time: Some(FilmTime {
        left_s: 2530,
        length_s: 5400,
    }),
});

fn film(paused: bool) -> Situation {
    Situation::Film { paused }
}

fn full(tracker: &mut FilmTracker, source: Option<FilmSource>, now: u64) -> Situation {
    tracker.update(Situation::OtherFullscreen, DIA, source, now)
}

/// A film paused at 1000 and settled.
fn paused_film() -> FilmTracker {
    let mut t = FilmTracker::default();
    full(&mut t, PLAYING, 0);
    full(&mut t, PAUSED, 1000);
    assert_eq!(full(&mut t, PAUSED, 1700), film(true));
    t
}

#[test]
fn playing_in_fullscreen_is_film() {
    let mut t = FilmTracker::default();
    assert_eq!(full(&mut t, PLAYING, 0), film(false));
    assert_eq!(
        t.time().map(|t| t.left_s),
        None,
        "a playing film shows no time"
    );
    assert_eq!(t.due(), None);
}

#[test]
fn a_game_is_never_film() {
    let mut t = FilmTracker::default();
    let game = Situation::Game {
        exe: "dia.exe".into(),
        exclusive: false,
    };
    assert_eq!(t.update(game.clone(), DIA, PLAYING, 0), game);
    assert_eq!(full(&mut t, PAUSED, 10), Situation::OtherFullscreen);
}

#[test]
fn playing_in_a_window_is_not_a_film() {
    let mut t = FilmTracker::default();
    let desktop = t.update(Situation::Desktop, DIA, PLAYING, 0);
    assert_eq!(desktop, Situation::Desktop);
    assert_eq!(full(&mut t, PAUSED, 10), Situation::OtherFullscreen);
}

#[test]
fn paused_from_the_start_is_other_fullscreen() {
    let mut t = FilmTracker::default();
    assert_eq!(full(&mut t, PAUSED, 0), Situation::OtherFullscreen);
    assert_eq!(full(&mut t, PAUSED, 5000), Situation::OtherFullscreen);
    assert_eq!(t.due(), None);
}

#[test]
fn a_pause_under_700_ms_stays_playing() {
    let mut t = FilmTracker::default();
    full(&mut t, PLAYING, 0);
    assert_eq!(full(&mut t, PAUSED, 1000), film(false));
    assert_eq!(t.due(), Some(1700));
    assert_eq!(full(&mut t, PAUSED, 1699), film(false));
    assert_eq!(full(&mut t, PAUSED, 1700), film(true));
    assert_eq!(t.due(), None);
    assert_eq!(t.time().map(|t| t.left_s), Some(2530));
}

#[test]
fn a_seek_restarts_the_settle_time() {
    let mut t = FilmTracker::default();
    full(&mut t, PLAYING, 0);
    full(&mut t, PAUSED, 1000);
    full(&mut t, PLAYING, 1200);
    assert_eq!(t.due(), None);
    assert_eq!(full(&mut t, PAUSED, 1500), film(false));
    assert_eq!(t.due(), Some(2200));
}

#[test]
fn alt_tab_back_to_a_paused_film_is_paused() {
    let mut t = paused_film();
    let away = t.update(Situation::Desktop, Some("code.exe"), None, 2000);
    assert_eq!(away, Situation::Desktop);
    assert_eq!(
        t.time().map(|t| t.left_s),
        None,
        "no time while another window is in front"
    );
    assert_eq!(full(&mut t, PAUSED, 9000), film(true));
    assert_eq!(t.time().map(|t| t.left_s), Some(2530));
}

#[test]
fn an_unknown_process_in_front_keeps_the_film() {
    let mut t = paused_film();
    let unsure = t.update(Situation::OtherFullscreen, None, None, 2000);
    assert_eq!(unsure, Situation::OtherFullscreen);
    assert_eq!(full(&mut t, PAUSED, 2100), film(true));
}

#[test]
fn another_process_does_not_inherit_the_film() {
    let mut t = paused_film();
    let other = t.update(Situation::OtherFullscreen, Some("slides.exe"), PAUSED, 2000);
    assert_eq!(other, Situation::OtherFullscreen);
    assert_eq!(full(&mut t, PAUSED, 3000), film(true));
}

#[test]
fn a_gone_source_ends_the_film() {
    let mut t = paused_film();
    assert_eq!(full(&mut t, None, 2000), Situation::OtherFullscreen);
    assert_eq!(t.time().map(|t| t.left_s), None);
    assert_eq!(full(&mut t, PAUSED, 3000), Situation::OtherFullscreen);
}

#[test]
fn no_timeline_has_no_time() {
    let mut t = FilmTracker::default();
    let source = |playing| {
        Some(FilmSource {
            playing,
            time: None,
        })
    };
    full(&mut t, source(true), 0);
    full(&mut t, source(false), 1000);
    assert_eq!(full(&mut t, source(false), 1700), film(true));
    assert_eq!(t.time().map(|t| t.left_s), None);
}

#[test]
fn the_share_seen_runs_from_zero_to_one() {
    let time = |left_s, length_s| FilmTime { left_s, length_s };
    assert!((time(5400, 5400).seen()).abs() < 1e-9);
    assert!((time(2700, 5400).seen() - 0.5).abs() < 1e-9);
    assert!((time(0, 5400).seen() - 1.0).abs() < 1e-9);
    assert!(
        (time(9000, 5400).seen()).abs() < 1e-9,
        "a time past the length is clamped"
    );
    assert!((time(0, 0).seen()).abs() < 1e-9, "a film of no length");
}
