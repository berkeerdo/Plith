use super::*;

fn game(exe: &str, exclusive: bool) -> Situation {
    Situation::Game {
        exe: exe.to_owned(),
        exclusive,
    }
}

#[test]
fn desktop_is_shown() {
    let mut p = Presence::new();
    assert_eq!(p.on_situation(&Situation::Desktop, true), Island::Shown);
}

#[test]
fn other_fullscreen_is_away() {
    let mut p = Presence::new();
    assert_eq!(
        p.on_situation(&Situation::OtherFullscreen, true),
        Island::Away
    );
}

#[test]
fn first_game_hints_then_away() {
    let mut p = Presence::new();
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
    assert!(matches!(p.island(), Island::Hint(_)));
    assert_eq!(p.on_hint_timeout(), Island::Away);
    assert!(!matches!(p.island(), Island::Hint(_)));
}

#[test]
fn every_entry_from_the_desktop_hints() {
    let mut p = Presence::new();
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
    assert_eq!(p.hint_serial(), 1);
    p.on_hint_timeout();
    p.on_situation(&Situation::Desktop, true);
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
    assert_eq!(p.hint_serial(), 2);
}

#[test]
fn every_entry_from_another_window_hints() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), true);
    p.on_hint_timeout();
    p.on_situation(&Situation::OtherFullscreen, true);
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
    assert_eq!(p.hint_serial(), 2);
}

#[test]
fn a_game_straight_from_another_window_hints() {
    let mut p = Presence::new();
    p.on_situation(&Situation::OtherFullscreen, true);
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
}

#[test]
fn an_exclusive_game_from_another_window_never_hints() {
    let mut p = Presence::new();
    p.on_situation(&Situation::OtherFullscreen, true);
    assert_eq!(p.on_situation(&game("a.exe", true), true), Island::Away);
    assert_eq!(p.hint_serial(), 0);
}

#[test]
fn game_to_another_game_does_not_hint() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), true);
    p.on_hint_timeout();
    assert_eq!(p.on_situation(&game("b.exe", false), true), Island::Away);
    assert_eq!(p.hint_serial(), 1);
}

#[test]
fn exclusive_game_from_the_desktop_never_hints() {
    let mut p = Presence::new();
    assert_eq!(p.on_situation(&game("a.exe", true), true), Island::Away);
    assert_eq!(p.hint_serial(), 0);
}

#[test]
fn no_hint_without_working_summon() {
    let mut p = Presence::new();
    assert_eq!(p.on_situation(&game("a.exe", false), false), Island::Away);
}

#[test]
fn situation_change_cancels_hint() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), true);
    assert_eq!(p.on_situation(&Situation::Desktop, true), Island::Shown);
    assert!(!matches!(p.island(), Island::Hint(_)));
}

#[test]
fn cancelled_hint_does_not_stop_the_next_one() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), true);
    p.on_situation(&Situation::Desktop, true);
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
}

#[test]
fn same_situation_twice_changes_nothing() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), true);
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
}

#[test]
fn summon_in_game_then_collapse_is_away() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), false);
    assert!(p.on_summon());
    assert_eq!(*p.island(), Island::Summoned);
    assert_eq!(p.on_collapsed(), Island::Away);
}

#[test]
fn summoned_then_desktop_is_shown() {
    let mut p = Presence::new();
    p.on_situation(&Situation::OtherFullscreen, true);
    p.on_summon();
    assert_eq!(p.on_situation(&Situation::Desktop, true), Island::Shown);
}

#[test]
fn summon_refused_in_exclusive() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", true), true);
    assert!(!p.on_summon());
    assert_eq!(*p.island(), Island::Away);
}

#[test]
fn summon_on_desktop_is_noop_true() {
    let mut p = Presence::new();
    assert!(p.on_summon());
    assert_eq!(*p.island(), Island::Shown);
}

#[test]
fn toggle_shows_added_then_away() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), false);
    assert_eq!(
        p.on_toggled("a.exe", true),
        Island::Hint(Hint::Added("a.exe".to_owned()))
    );
    assert_eq!(p.on_hint_timeout(), Island::Away);
    assert_eq!(
        p.on_toggled("a.exe", false),
        Island::Hint(Hint::Removed("a.exe".to_owned()))
    );
}

#[test]
fn toggle_on_desktop_returns_to_shown() {
    let mut p = Presence::new();
    assert_eq!(
        p.on_toggled("a.exe", true),
        Island::Hint(Hint::Added("a.exe".to_owned()))
    );
    assert_eq!(p.on_hint_timeout(), Island::Shown);
}

#[test]
fn toggle_in_exclusive_stays_away() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", true), true);
    assert_eq!(p.on_toggled("a.exe", true), Island::Away);
}

#[test]
fn timeout_without_hint_is_noop() {
    let mut p = Presence::new();
    assert_eq!(p.on_hint_timeout(), Island::Shown);
}

#[test]
fn hint_fits_ctrl_alt_n_turkish() {
    assert!(hint_fits("AÇMAK İÇİN CTRL+ALT+N"));
}

#[test]
fn hint_too_long_is_refused() {
    assert!(!hint_fits("AÇMAK İÇİN CTRL+ALT+SHIFT+PAGE DOWN"));
}

#[test]
fn toggle_while_summoned_keeps_summoned() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), false);
    p.on_summon();
    assert_eq!(p.on_toggled("a.exe", true), Island::Summoned);
    assert!(!matches!(p.island(), Island::Hint(_)));
}

#[test]
fn hint_replacing_hint_bumps_serial() {
    let mut p = Presence::new();
    p.on_toggled("a.exe", true);
    let first = p.hint_serial();
    p.on_toggled("a.exe", false);
    assert_ne!(p.hint_serial(), first);
    assert!(matches!(p.island(), Island::Hint(_)));
}

#[test]
fn unchanged_situation_keeps_summoned() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), false);
    p.on_summon();
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Summoned
    );
}

#[test]
fn summoned_in_a_then_game_b_is_away() {
    let mut p = Presence::new();
    p.on_situation(&game("a.exe", false), false);
    p.on_summon();
    assert_eq!(p.on_situation(&game("b.exe", false), true), Island::Away);
}

#[test]
fn collapse_when_not_summoned_is_noop() {
    let mut p = Presence::new();
    assert_eq!(p.on_collapsed(), Island::Shown);
    p.on_situation(&game("a.exe", false), true);
    assert_eq!(p.on_collapsed(), Island::Hint(Hint::Open));
}

#[test]
fn would_hint_answers_without_changing_anything() {
    let mut p = Presence::new();
    assert!(p.would_hint(&game("a.exe", false), true));
    assert!(!p.would_hint(&game("a.exe", false), false));
    assert!(!p.would_hint(&game("a.exe", true), true));
    assert!(!p.would_hint(&Situation::Desktop, true));
    assert!(
        p.would_hint(&game("a.exe", false), true),
        "asking changed nothing"
    );
    p.on_situation(&game("a.exe", false), true);
    assert!(
        !p.would_hint(&game("b.exe", false), true),
        "not from a game"
    );
    p.on_situation(&Situation::Desktop, true);
    assert!(p.would_hint(&game("a.exe", false), true), "every return");
    p.on_situation(&Situation::OtherFullscreen, true);
    assert!(p.would_hint(&game("a.exe", false), true), "from other");
}

#[test]
fn toggle_does_not_use_up_the_hint() {
    let mut p = Presence::new();
    p.on_toggled("a.exe", true);
    p.on_hint_timeout();
    assert_eq!(
        p.on_situation(&game("a.exe", false), true),
        Island::Hint(Hint::Open)
    );
}

#[test]
fn a_summon_ends_a_desktop_hint() {
    let mut p = Presence::new();
    p.on_toggled("a.exe", false);
    assert!(p.on_summon());
    assert_eq!(*p.island(), Island::Shown);
}

const PLAYING: Situation = Situation::Film { paused: false };
const PAUSED: Situation = Situation::Film { paused: true };

#[test]
fn a_playing_film_is_away() {
    let mut p = Presence::new();
    assert_eq!(p.on_situation(&PLAYING, true), Island::Away);
}

#[test]
fn a_paused_film_shows_the_pill() {
    let mut p = Presence::new();
    p.on_situation(&PLAYING, true);
    assert_eq!(p.on_situation(&PAUSED, true), Island::Paused);
}

#[test]
fn play_hides_it_again() {
    let mut p = Presence::new();
    p.on_situation(&PAUSED, true);
    assert_eq!(p.on_situation(&PLAYING, true), Island::Away);
}

#[test]
fn play_leaves_an_open_island_open() {
    let mut p = Presence::new();
    p.on_situation(&PAUSED, true);
    assert!(p.on_summon());
    assert_eq!(p.on_situation(&PLAYING, true), Island::Summoned);
    assert_eq!(
        p.on_situation(&Situation::OtherFullscreen, true),
        Island::Summoned
    );
    assert_eq!(p.on_situation(&Situation::Desktop, true), Island::Shown);
}

#[test]
fn collapse_after_play_goes_away() {
    let mut p = Presence::new();
    p.on_situation(&PAUSED, true);
    p.on_summon();
    p.on_situation(&PLAYING, true);
    assert_eq!(p.on_collapsed(), Island::Away);
    p.on_situation(&PAUSED, true);
    p.on_summon();
    assert_eq!(p.on_collapsed(), Island::Paused, "back to the pill");
}
