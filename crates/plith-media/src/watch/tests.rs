use super::*;
use std::time::Duration;

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

fn time(s: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + secs(s)
}

fn at(position: u64, stamp: u64) -> Timeline {
    Timeline {
        position: secs(position),
        duration: secs(5400),
        stamp: time(stamp),
    }
}

fn state(id: &str, playing: bool, timeline: Option<Timeline>) -> SourceState {
    SourceState {
        source_id: id.to_owned(),
        playing,
        timeline,
    }
}

#[test]
fn a_playing_position_alone_is_not_sent() {
    let old = [state("Dia", true, Some(at(10, 0)))];
    assert!(!worth_sending(&old, &[state("Dia", true, Some(at(11, 1)))]));
    assert!(!worth_sending(&old, &old));
}

#[test]
fn a_pause_is_sent() {
    let old = [state("Dia", true, Some(at(10, 0)))];
    assert!(worth_sending(&old, &[state("Dia", false, Some(at(10, 0)))]));
}

#[test]
fn a_seek_while_paused_is_sent() {
    let old = [state("Dia", false, Some(at(10, 0)))];
    assert!(worth_sending(&old, &[state("Dia", false, Some(at(90, 1)))]));
    // The stamp alone moves nothing on screen.
    assert!(!worth_sending(
        &old,
        &[state("Dia", false, Some(at(10, 5)))]
    ));
}

#[test]
fn a_closed_session_is_sent() {
    let old = [state("Dia", false, None), state("Spotify", true, None)];
    assert!(worth_sending(&old, &old[..1]));
    assert!(worth_sending(&old, &[]));
}

#[test]
fn a_timeline_that_appears_is_sent() {
    let old = [state("Dia", true, None)];
    assert!(worth_sending(&old, &[state("Dia", true, Some(at(0, 0)))]));
}

#[test]
fn a_pause_without_a_new_position_is_projected_and_kept() {
    let playing = settle(None, "Dia", true, Some(at(100, 50)), time(50));
    let paused = settle(Some(&playing), "Dia", false, Some(at(100, 50)), time(80));
    assert_eq!(paused.state.timeline.expect("time").position, secs(130));
    let again = settle(Some(&paused), "Dia", false, Some(at(100, 50)), time(200));
    assert_eq!(again.state, paused.state);
}

#[test]
fn a_reported_pause_position_is_used_as_it_is() {
    let playing = settle(None, "Dia", true, Some(at(100, 50)), time(50));
    let paused = settle(Some(&playing), "Dia", false, Some(at(129, 79)), time(80));
    assert_eq!(paused.state.timeline, Some(at(129, 79)));
    let first = settle(None, "Dia", false, Some(at(100, 50)), time(80));
    assert_eq!(first.state.timeline, Some(at(100, 50)));
}
