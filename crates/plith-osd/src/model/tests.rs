use super::*;
use crate::app::SURFACE_DIP;
use plith_ipc::{Message, Meter};

const FRAME: f64 = 1.0 / 240.0;

fn level(meter: Meter, percent: u8, muted: bool, label: &str) -> Message {
    Message::Level {
        meter,
        percent,
        muted,
        label: label.to_string(),
        muted_word: String::from("STUMM"),
    }
}

fn hello() -> Message {
    Message::Hello { client_pid: 7 }
}

fn volume(percent: u8) -> Message {
    level(Meter::Volume, percent, false, "Speakers")
}

fn speakers(percent: u8, muted: bool) -> OsdLevel {
    level_of(Meter::Volume, percent, muted, "Speakers", "STUMM")
}

/// Steps from `from` (exclusive) to `to` (inclusive) at 240 Hz; returns the last `step` result.
fn run(model: &mut OsdModel, from: f64, to: f64) -> bool {
    let mut animating = false;
    let mut t = from;
    while t + FRAME <= to + 1e-9 {
        t += FRAME;
        animating = model.step(t);
    }
    animating
}

fn height(model: &OsdModel) -> f64 {
    model.frame().shape.height
}

#[test]
fn a_level_from_hidden_starts_at_the_rest_line() {
    let mut model = OsdModel::new();
    assert_eq!(model.frame().shape, SEAL_REST, "starts hidden");
    model.apply(&hello(), 0.0);
    model.apply(&volume(40), 0.0);
    assert_eq!(
        model.frame().shape,
        SEAL_REST,
        "no jump before the first step"
    );
    assert!(model.is_showing());
    assert!(model.step(FRAME), "the grow animates");
    assert!(height(&model) > 0.0);
}

#[test]
fn a_level_grows_to_the_brief_and_settles_exactly() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    assert!(
        !run(&mut model, 0.0, 1.4),
        "the grow settles before the hide"
    );
    assert_eq!(model.frame().shape, BRIEF);
    assert!(!model.is_moving());
}

#[test]
fn the_list_is_the_island_brief() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    let expected = brief_pill(&Brief::Level(speakers(40, false)), Lang::En);
    assert_eq!(*model.frame().list, expected);
}

#[test]
fn the_level_list_is_the_same_in_every_language() {
    let level = speakers(55, false);
    let english = brief_pill(&Brief::Level(level.clone()), Lang::En);
    for lang in Lang::ALL {
        assert_eq!(
            brief_pill(&Brief::Level(level.clone()), lang),
            english,
            "{lang:?}"
        );
    }
}

#[test]
fn mute_and_brightness_lists_are_the_island_briefs() {
    let mut model = OsdModel::new();
    model.apply(&level(Meter::Volume, 35, true, "Speakers"), 0.0);
    let muted = brief_pill(&Brief::Level(speakers(35, true)), Lang::En);
    assert_eq!(*model.frame().list, muted);
    model.apply(&level(Meter::Brightness, 70, false, "Display"), 0.1);
    let display = level_of(Meter::Brightness, 70, false, "Display", "STUMM");
    assert_eq!(
        *model.frame().list,
        brief_pill(&Brief::Level(display), Lang::En)
    );
}

#[test]
fn the_hold_shrinks_it_back_to_nothing() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.49);
    assert_eq!(model.frame().shape, BRIEF, "held until 1.5 s");
    assert!(model.step(1.5), "the shrink starts at 1.5 s");
    assert!(!model.is_showing());
    run(&mut model, 1.5, 3.5);
    assert!(model.is_hidden());
    assert_eq!(model.frame().shape, SEAL_REST);
    assert!(height(&model).abs() < f64::EPSILON, "height 0");
    assert_eq!(model.deadline(), None, "nothing is due once hidden");
}

#[test]
fn a_level_while_shrinking_grows_from_the_shape_on_screen() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.0);
    model.apply(&Message::Hide, 1.0);
    run(&mut model, 1.0, 1.06);
    let on_screen = height(&model);
    assert!(
        on_screen > 0.0 && on_screen < BRIEF.height,
        "mid shrink: {on_screen}"
    );
    model.apply(&volume(45), 1.06);
    let mut t = 1.06;
    let first = model.step(t + FRAME);
    assert!(first && height(&model) > on_screen, "it rises at once");
    t += FRAME;
    while t < 2.0 {
        t += FRAME;
        model.step(t);
        let now = height(&model);
        assert!(now >= on_screen, "below the shape on screen at {t}: {now}");
    }
    assert_eq!(model.frame().shape, BRIEF);
}

#[test]
fn a_held_key_swaps_the_list_without_a_new_grow() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.0);
    let before = model.frame().list;
    model.apply(&volume(42), 1.0);
    assert_eq!(model.frame().shape, BRIEF, "no new grow");
    assert!(!model.is_moving());
    assert!(!Arc::ptr_eq(&before, &model.frame().list), "a new list");
    assert!(model.step(1.0 + FRAME), "one repaint");
    assert!(!model.step(1.0 + 2.0 * FRAME), "then it rests");
    assert_eq!(model.frame().shape, BRIEF);
}

#[test]
fn the_same_level_keeps_the_list_arc() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.0);
    let before = model.frame().list;
    model.apply(&volume(40), 1.0);
    assert!(Arc::ptr_eq(&before, &model.frame().list));
    assert!(!model.step(1.0 + FRAME), "nothing to repaint");
}

#[test]
fn new_level_rearms_the_timer() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.0);
    model.apply(&volume(50), 1.0);
    assert_eq!(model.deadline(), Some(2.5));
    run(&mut model, 1.0, 2.45);
    assert_eq!(model.frame().shape, BRIEF, "still shown at 2.45 s");
    assert!(model.step(2.5), "the shrink starts at 2.5 s");
}

#[test]
fn hide_shrinks_at_once() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.0);
    model.apply(&Message::Hide, 1.0);
    assert!(!model.is_showing());
    assert_eq!(model.deadline(), None, "the hide timer is disarmed");
    assert!(model.step(1.0 + FRAME));
    assert!(model.step(1.0 + 2.0 * FRAME));
    assert!(
        height(&model) < BRIEF.height,
        "shrinking on the next frames"
    );
}

#[test]
fn rest_reports_not_animating() {
    let mut model = OsdModel::new();
    assert!(!model.step(0.0), "a new model rests");
    assert_eq!(
        model.deadline(),
        Some(START_GRACE_S),
        "only the start grace is due"
    );
    model.apply(&hello(), 0.0);
    assert_eq!(model.deadline(), None);
    model.apply(&volume(40), 0.0);
    assert!(!run(&mut model, 0.0, 1.0));
    assert!(!model.step(1.1), "a settled show rests");
    assert_eq!(model.deadline(), Some(1.5));
}

#[test]
fn bye_and_lost_client_exit() {
    let mut model = OsdModel::new();
    model.apply(&Message::Hello { client_pid: 7 }, 0.0);
    assert!(!model.should_exit(0.0));
    model.apply(&Message::Bye, 1.0);
    assert!(model.should_exit(1.0), "Bye exits at once");

    let mut model = OsdModel::new();
    model.apply(&Message::Hello { client_pid: 7 }, 0.0);
    model.client_gone(5.0);
    assert_eq!(model.deadline(), Some(7.0));
    assert!(!model.should_exit(6.99));
    assert!(model.should_exit(7.0), "2 s without a client");

    let mut model = OsdModel::new();
    model.client_gone(5.0);
    model.apply(&Message::Hello { client_pid: 8 }, 6.0);
    assert!(!model.should_exit(8.0), "a reconnect disarms the exit");
}

#[test]
fn disconnect_then_2s_exits() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.disconnected(3.0);
    assert_eq!(model.deadline(), Some(5.0));
    assert!(!model.should_exit(4.99));
    assert!(model.should_exit(5.0));
}

#[test]
fn reconnect_within_2s_stays() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.disconnected(3.0);
    model.apply(&hello(), 4.0);
    assert_eq!(model.deadline(), None);
    assert!(!model.should_exit(6.0));
}

#[test]
fn no_hello_in_10s_exits() {
    let model = OsdModel::new();
    assert_eq!(model.deadline(), Some(10.0));
    assert!(!model.should_exit(9.99));
    assert!(model.should_exit(10.0));
    let mut model = OsdModel::new();
    model.apply(&hello(), 1.0);
    assert!(!model.should_exit(20.0), "a Hello ends the start grace");
}

#[test]
fn bye_shrinks_and_exits_within_bye_shrink_s() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 1.0);
    model.apply(&Message::Bye, 1.0);
    assert!(!model.is_showing(), "Bye starts the shrink");
    assert!(!model.should_exit(1.0), "not while visible");
    let mut t = 1.0;
    while !model.should_exit(t) {
        t += FRAME;
        model.step(t);
        assert!(
            t <= 1.0 + BYE_SHRINK_S + 1e-9,
            "exit within the shrink time"
        );
    }
    assert!(
        model.is_hidden(),
        "the shrink ended before the time ran out"
    );
    assert!(height(&model).abs() < f64::EPSILON);
    model.apply(&volume(60), t);
    assert!(model.is_hidden(), "nothing shows after Bye");
}

#[test]
fn bye_exits_after_half_a_second_at_most() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.apply(&volume(40), 0.0);
    run(&mut model, 0.0, 0.5);
    model.apply(&Message::Bye, 0.5);
    assert_eq!(model.deadline(), Some(1.0));
    assert!(!model.should_exit(0.99));
    assert!(model.should_exit(1.0), "even if no frame was stepped");
}

#[test]
fn the_shape_never_leaves_the_320_by_40_surface() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    let mut t = 0.0;
    let mut regrown = false;
    while t < 4.0 {
        t += FRAME;
        if !regrown && t >= 1.6 {
            // A key pressed again in the middle of the shrink.
            model.apply(&volume(50), t);
            regrown = true;
        }
        model.step(t);
        let shape = model.frame().shape;
        assert!(shape.width <= SURFACE_DIP.0, "width {} at {t}", shape.width);
        assert!(
            shape.height <= SURFACE_DIP.1,
            "height {} at {t}",
            shape.height
        );
        assert!(shape.height >= 0.0 && shape.radius >= 0.0);
    }
}

#[test]
fn a_change_without_motion_asks_for_one_frame() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    assert!(!run(&mut model, 0.0, 1.0));
    model.apply(&level(Meter::Volume, 40, true, "Speakers"), 1.0);
    assert!(model.step(1.0 + FRAME), "the mute flag needs a repaint");
    assert!(!model.step(1.0 + 2.0 * FRAME), "then it rests");
    model.apply(&level(Meter::Brightness, 70, false, "Display"), 1.1);
    assert!(model.step(1.1 + FRAME), "a meter switch repaints");
    assert!(!model.step(1.1 + 2.0 * FRAME));
}

#[test]
fn only_shape_moves_are_moving() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    assert!(model.is_moving(), "a show grows");
    run(&mut model, 0.0, 1.0);
    assert!(!model.is_moving());
    model.apply(&volume(90), 1.0);
    assert!(model.step(1.0 + FRAME), "the list changes");
    assert!(!model.is_moving(), "but the shape does not");
    model.apply(&Message::Hide, 1.1);
    assert!(model.is_moving(), "a hide shrinks");
}

#[test]
fn warm_frames_cover_both_slots() {
    let frames = warm_frames("Speakers", "STUMM");
    for frame in &frames {
        assert_eq!(frame.shape, REST_HIDDEN);
    }
    let plain = brief_pill(&Brief::Level(speakers(100, false)), Lang::En);
    let muted = brief_pill(&Brief::Level(speakers(100, true)), Lang::En);
    assert_eq!(*frames[0].list, plain);
    assert_eq!(*frames[1].list, muted);
}

#[test]
fn warm_words_fall_back_to_defaults() {
    let mut model = OsdModel::new();
    assert_eq!(model.warm_words(), ("VOLUME", "MUTED"));
    model.apply(&volume(40), 0.0);
    assert_eq!(model.warm_words(), ("Speakers", "STUMM"));
}

#[test]
fn prewarm_only_while_hidden() {
    let mut model = OsdModel::new();
    assert!(model.wants_prewarm(), "the first build warms");
    model.apply(&hello(), 0.0);
    model.apply(&volume(40), 0.0);
    assert!(model.step(FRAME));
    assert!(
        !model.wants_prewarm(),
        "a rebuild while the OSD shows skips the warm draws"
    );
    run(&mut model, FRAME, 4.0);
    assert!(model.is_hidden());
    assert!(model.wants_prewarm(), "a hidden rebuild warms again");
}

fn prefs(hold_ms: u16) -> Message {
    Message::Prefs {
        display: String::new(),
        hold_ms,
        look: plith_ipc::Look {
            roles: plith_core::theme::Palette::pill_default().to_rgba8(),
            punch: false,
        },
    }
}

#[test]
fn hold_three_seconds_hides_at_three() {
    let mut model = OsdModel::new();
    model.apply(&hello(), 0.0);
    model.apply(&prefs(3000), 0.0);
    model.apply(&volume(40), 10.0);
    run(&mut model, 10.0, 12.9);
    assert_eq!(model.frame().shape, BRIEF, "still shown at 12.9 s");
    assert!(model.step(13.0), "the shrink starts at 13.0 s");
}

#[test]
fn set_hold_snaps_and_keeps_a_pending_hide() {
    let mut model = OsdModel::new();
    model.apply(&volume(40), 0.0);
    assert_eq!(model.deadline(), Some(1.5));
    model.set_hold(4500);
    assert_eq!(model.hold_ms(), 5000, "4500 snaps to the nearest choice");
    assert_eq!(model.deadline(), Some(1.5), "the shown OSD keeps its hide");
    model.set_hold(10);
    assert_eq!(model.hold_ms(), 1500);
    model.apply(&prefs(3000), 0.5);
    assert_eq!(model.hold_ms(), 3000, "a Prefs message sets the hold");
    model.apply(&volume(50), 1.0);
    assert_eq!(model.deadline(), Some(4.0), "the next Level uses it");
}
