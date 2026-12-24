use super::*;
use crate::osd::OsdMeter;

fn level(percent: u8) -> Brief {
    Brief::Level(OsdLevel {
        meter: OsdMeter::Volume,
        percent,
        muted: false,
        slim: false,
        label: "Speakers".to_owned(),
        muted_word: "Muted".to_owned(),
    })
}

fn track() -> Brief {
    Brief::Track {
        title: "T".to_owned(),
        artist: "A".to_owned(),
    }
}

fn free() -> Stage {
    Stage {
        collapsed: true,
        settled: true,
        ..Stage::default()
    }
}

fn id(title: &str) -> TrackId {
    TrackId {
        source: "app".to_owned(),
        title: title.to_owned(),
        artist: "A".to_owned(),
    }
}

#[test]
fn free_stage_routes_to_island() {
    let mut r = BriefRouter::default();
    assert_eq!(r.route(level(35), free(), 0, 1200), Route::Island);
    assert_eq!(r.shown(), Some(&level(35)));
}

#[test]
fn held_key_stays_in_island_mid_grow() {
    let mut r = BriefRouter::default();
    r.route(level(35), free(), 0, 1200);
    let growing = Stage {
        settled: false,
        ..free()
    };
    assert_eq!(r.route(level(40), growing, 100, 1200), Route::Island);
    assert_eq!(r.shown(), Some(&level(40)));
}

#[test]
fn sticky_seal() {
    let mut r = BriefRouter::default();
    let open = Stage {
        collapsed: false,
        ..free()
    };
    assert_eq!(r.route(level(10), open, 0, 1200), Route::Seal);
    assert_eq!(r.route(level(20), free(), 500, 1200), Route::Seal);
    assert_eq!(r.route(level(30), free(), 1800, 1200), Route::Island);
}

#[test]
fn level_inside_the_seal_hold_extends_it() {
    let mut r = BriefRouter::default();
    let open = Stage {
        collapsed: false,
        ..free()
    };
    assert_eq!(r.route(level(10), open, 0, 1200), Route::Seal);
    // Held until 1200; a level at 1000 moves the end to 2200.
    assert_eq!(r.route(level(20), free(), 1000, 1200), Route::Seal);
    assert_eq!(r.route(level(30), free(), 2000, 1200), Route::Seal);
    assert_eq!(r.route(level(40), free(), 3300, 1200), Route::Island);
}

#[test]
fn no_idle_model_and_hint_go_to_seal() {
    for stage in [
        Stage {
            no_idle: true,
            ..free()
        },
        Stage {
            hint: true,
            ..free()
        },
    ] {
        let mut r = BriefRouter::default();
        assert_eq!(r.route(level(10), stage, 0, 1200), Route::Seal);
        let mut r = BriefRouter::default();
        assert_eq!(r.route(track(), stage, 0, 1200), Route::Drop);
    }
}

#[test]
fn suppressed_track_is_dropped() {
    let mut r = BriefRouter::default();
    let stage = Stage {
        suppressed: true,
        ..free()
    };
    assert_eq!(r.route(track(), stage, 0, 1200), Route::Drop);
    assert_eq!(r.shown(), None);
}

/// The stage while the pill shrinks back from a brief: collapsed, not yet on its rest shape.
fn shrinking() -> Stage {
    Stage {
        settled: false,
        ..free()
    }
}

#[test]
fn level_while_the_brief_shrinks_returns_to_the_island() {
    let mut r = BriefRouter::default();
    r.route(level(35), free(), 0, 1200);
    assert!(r.expire());
    assert_eq!(r.route(level(30), shrinking(), 1700, 1200), Route::Island);
    assert_eq!(r.shown(), Some(&level(30)));
}

#[test]
fn track_while_the_brief_shrinks_returns_to_the_island() {
    let mut r = BriefRouter::default();
    r.route(level(35), free(), 0, 1200);
    assert!(r.expire());
    assert_eq!(r.route(track(), shrinking(), 1700, 1200), Route::Island);
}

#[test]
fn a_dropped_brief_leaves_no_shrink_grace() {
    let mut r = BriefRouter::default();
    r.route(level(35), free(), 0, 1200);
    assert!(r.expire());
    // The island opened and collapsed again: the pill now shrinks from a page, not a brief.
    r.drop_shown();
    assert_eq!(r.route(level(30), shrinking(), 1700, 1200), Route::Seal);
}

#[test]
fn the_shrink_grace_ends_when_the_island_is_not_free() {
    let mut r = BriefRouter::default();
    r.route(level(35), free(), 0, 1200);
    assert!(r.expire());
    let open = Stage {
        collapsed: false,
        ..shrinking()
    };
    assert_eq!(r.route(track(), open, 1700, 1200), Route::Drop);
    assert_eq!(r.route(level(30), shrinking(), 1800, 1200), Route::Seal);
}

#[test]
fn unsettled_without_a_brief_goes_to_seal() {
    let mut r = BriefRouter::default();
    assert_eq!(r.route(level(30), shrinking(), 0, 1200), Route::Seal);
}

#[test]
fn expire_clears_once() {
    let mut r = BriefRouter::default();
    r.route(track(), free(), 0, 1200);
    assert!(r.expire());
    assert!(!r.expire());
    r.route(track(), free(), 0, 1200);
    r.drop_shown();
    assert_eq!(r.shown(), None);
}

#[test]
fn track_brief_needs_a_baseline() {
    let a = id("one");
    assert_eq!(track_brief(None, Some(&a)), None);
    assert_eq!(track_brief(Some(&a), Some(&a)), None);
    assert_eq!(
        track_brief(Some(&a), Some(&id("two"))),
        Some(Brief::Track {
            title: "two".to_owned(),
            artist: "A".to_owned()
        })
    );
    assert_eq!(track_brief(Some(&a), Some(&id(""))), None);
}

#[test]
fn track_brief_needs_a_titled_baseline_in_one_source() {
    // A session that only fills in its title is no track change.
    assert_eq!(track_brief(Some(&id("")), Some(&id("two"))), None);
    // Another app taking over the session is no track change either.
    let other = TrackId {
        source: "other".to_owned(),
        ..id("two")
    };
    assert_eq!(track_brief(Some(&id("one")), Some(&other)), None);
}

#[test]
fn output_brief_on_switch_only() {
    assert_eq!(output_brief(None, Some("x"), "X"), None);
    assert_eq!(output_brief(Some("x"), Some("x"), "X"), None);
    assert_eq!(
        output_brief(Some("x"), Some("y"), "Y"),
        Some(Brief::Output {
            name: "Y".to_owned()
        })
    );
}

#[test]
fn a_pause_at_the_very_end_shows_no_time() {
    let time = |left_s| FilmTime {
        left_s,
        length_s: 5400,
    };
    assert_eq!(
        paused_brief(Some(time(2530))),
        Brief::Paused(Some(time(2530)))
    );
    assert_eq!(paused_brief(Some(time(0))), Brief::Paused(None));
    assert_eq!(paused_brief(None), Brief::Paused(None));
}
