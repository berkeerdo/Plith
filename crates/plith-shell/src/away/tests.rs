use super::*;

#[test]
fn away_hides_a_shown_window_once() {
    let (next, act) = Away::Shown.on_request(true, 7);
    assert_eq!((next, act), (Away::Hidden, Act::Hide));
    assert_eq!(next.on_request(true, 9), (Away::Hidden, Act::Nothing));
}

#[test]
fn back_waits_for_a_frame_newer_than_the_request() {
    let (next, act) = Away::Hidden.on_request(false, 41);
    assert_eq!((next, act), (Away::Showing { after: 41 }, Act::Wait));
    // A frame posted before the request (still queued) shows nothing.
    assert_eq!(next.on_frame(41), (next, Act::Nothing));
    assert_eq!(next.on_frame(42), (Away::Shown, Act::Show));
}

#[test]
fn a_second_back_keeps_the_first_generation() {
    let waiting = Away::Showing { after: 5 };
    assert_eq!(waiting.on_request(false, 6), (waiting, Act::Nothing));
}

#[test]
fn away_again_while_waiting_hides_and_drops_the_wait() {
    let waiting = Away::Showing { after: 5 };
    assert_eq!(waiting.on_request(true, 6), (Away::Hidden, Act::Hide));
    assert_eq!(Away::Hidden.on_frame(9), (Away::Hidden, Act::Nothing));
}

#[test]
fn shown_ignores_frames_and_back_requests() {
    assert_eq!(
        Away::Shown.on_request(false, 3),
        (Away::Shown, Act::Nothing)
    );
    assert_eq!(Away::Shown.on_frame(4), (Away::Shown, Act::Nothing));
}

#[test]
fn the_fallback_shows_unless_locked_or_dark() {
    let waiting = Away::Showing { after: 5 };
    assert_eq!(waiting.on_fallback(false), (Away::Shown, Act::Show));
    assert_eq!(waiting.on_fallback(true), (waiting, Act::Nothing));
    assert_eq!(
        Away::Hidden.on_fallback(false),
        (Away::Hidden, Act::Nothing)
    );
    assert_eq!(Away::Shown.on_fallback(false), (Away::Shown, Act::Nothing));
}

#[test]
fn only_a_shown_window_is_raised() {
    assert!(Away::Shown.raises());
    assert!(!Away::Hidden.raises());
    assert!(!Away::Showing { after: 1 }.raises());
}

#[test]
fn click_through_sets_and_clears_only_the_transparent_bit() {
    let base = isize::try_from(
        (WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP).0,
    )
    .unwrap();
    let bit = isize::try_from(WS_EX_TRANSPARENT.0).unwrap();
    let on = with_click_through(base, true);
    assert_eq!(on, base | bit);
    assert_eq!(with_click_through(on, true), on, "idempotent");
    assert_eq!(with_click_through(on, false), base);
    assert_eq!(with_click_through(base, false), base);
}
