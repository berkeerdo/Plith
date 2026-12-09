use super::*;

const OUTSIDE: Sample = Sample {
    at: None,
    left: false,
    ctrl: false,
    move_size: false,
};

const INSIDE: Sample = Sample {
    at: Some((10.0, 5.0)),
    left: false,
    ctrl: false,
    move_size: false,
};

#[test]
fn the_timer_runs_fast_near_the_island_and_slow_far_away() {
    assert_eq!(rate(true), 10);
    assert_eq!(rate(false), 100);
}

#[test]
fn the_first_sample_is_always_emitted() {
    assert!(should_emit(None, OUTSIDE));
}

#[test]
fn an_unchanged_sample_outside_is_not_emitted() {
    assert!(!should_emit(Some(OUTSIDE), OUTSIDE));
}

#[test]
fn a_sample_inside_is_emitted_every_time() {
    assert!(should_emit(Some(INSIDE), INSIDE));
}

#[test]
fn entering_and_leaving_the_island_is_emitted() {
    assert!(should_emit(Some(INSIDE), OUTSIDE));
    assert!(should_emit(Some(OUTSIDE), INSIDE));
}

#[test]
fn a_button_change_outside_is_emitted() {
    let pressed = Sample {
        left: true,
        ..OUTSIDE
    };
    let ctrl = Sample {
        ctrl: true,
        ..OUTSIDE
    };
    let moving = Sample {
        move_size: true,
        ..OUTSIDE
    };
    assert!(should_emit(Some(OUTSIDE), pressed));
    assert!(should_emit(Some(pressed), OUTSIDE));
    assert!(should_emit(Some(OUTSIDE), ctrl));
    assert!(should_emit(Some(OUTSIDE), moving));
}

#[test]
fn swapped_buttons_read_the_physical_right_key_as_left() {
    assert_eq!(left_button_key(false), VK_LBUTTON.0);
    assert_eq!(left_button_key(true), VK_RBUTTON.0);
}

#[test]
fn near_is_the_window_grown_by_the_margin() {
    let window = (100, 0, 500, 60);
    assert!(is_near((100, 0), window));
    assert!(is_near((60, 0), window));
    assert!(is_near((540, 100), window));
    assert!(!is_near((59, 30), window));
    assert!(!is_near((300, 101), window));
    assert!(!is_near((541, 30), window));
}
