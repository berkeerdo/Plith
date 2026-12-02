use super::*;

const WAITING: Away = Away::Showing {
    after: 5,
    at_ms: 1000,
};

#[test]
fn away_hides_a_shown_window_once() {
    let (next, act) = Away::Shown.on_request(true, 7, 0);
    assert_eq!((next, act), (Away::Hidden, Act::Hide));
    assert_eq!(next.on_request(true, 9, 0), (Away::Hidden, Act::Nothing));
}

#[test]
fn back_waits_for_a_frame_newer_than_the_request() {
    let (next, act) = Away::Hidden.on_request(false, 41, 500);
    let waiting = Away::Showing {
        after: 41,
        at_ms: 500,
    };
    assert_eq!((next, act), (waiting, Act::Wait));
    // A frame posted before the request (still queued) shows nothing.
    assert_eq!(next.on_frame(41, 503), (next, Act::Nothing));
    let shown = Act::Show {
        frame: Some(42),
        ms: 9,
    };
    assert_eq!(next.on_frame(42, 509), (Away::Shown, shown));
}

#[test]
fn a_second_back_keeps_the_first_generation() {
    assert_eq!(WAITING.on_request(false, 6, 1200), (WAITING, Act::Nothing));
}

#[test]
fn away_again_while_waiting_hides_and_drops_the_wait() {
    assert_eq!(WAITING.on_request(true, 6, 1200), (Away::Hidden, Act::Hide));
    assert_eq!(Away::Hidden.on_frame(9, 1300), (Away::Hidden, Act::Nothing));
}

#[test]
fn shown_ignores_frames_and_back_requests() {
    assert_eq!(
        Away::Shown.on_request(false, 3, 0),
        (Away::Shown, Act::Nothing)
    );
    assert_eq!(Away::Shown.on_frame(4, 0), (Away::Shown, Act::Nothing));
}

#[test]
fn the_fallback_shows_unless_locked_or_dark_and_says_so() {
    let shown = Act::Show {
        frame: None,
        ms: 400,
    };
    assert_eq!(WAITING.on_fallback(false, 1400), (Away::Shown, shown));
    assert_eq!(WAITING.on_fallback(true, 1400), (WAITING, Act::Nothing));
    assert_eq!(
        Away::Hidden.on_fallback(false, 1400),
        (Away::Hidden, Act::Nothing)
    );
    assert_eq!(
        Away::Shown.on_fallback(false, 1400),
        (Away::Shown, Act::Nothing)
    );
}

#[test]
fn only_a_shown_window_is_raised() {
    assert!(Away::Shown.raises());
    assert!(!Away::Hidden.raises());
    assert!(!WAITING.raises());
}

#[test]
fn click_through_sets_and_clears_only_the_transparent_bit() {
    let base = isize::try_from(
        (WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP).0,
    )
    .unwrap();
    let bit = isize::try_from(WS_EX_TRANSPARENT.0).unwrap();
    let on = with_click_through(base, true, false);
    assert_eq!(on, base | bit);
    assert_eq!(with_click_through(on, true, false), on, "idempotent");
    assert_eq!(with_click_through(on, false, false), base);
    assert_eq!(with_click_through(base, false, false), base);
}

#[test]
fn layered_click_through_sets_and_clears_both_bits() {
    let base = isize::try_from((WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP).0).unwrap();
    let both = isize::try_from((WS_EX_TRANSPARENT | WS_EX_LAYERED).0).unwrap();
    let on = with_click_through(base, true, true);
    assert_eq!(on, base | both);
    assert_eq!(with_click_through(on, false, true), base);
}
