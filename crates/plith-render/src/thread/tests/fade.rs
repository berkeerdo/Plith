//! A fade reaches the painter once per change and moves nothing: the compositor runs it.

use super::harness::*;
use plith_core::scene::{Fade, Scene, Suppression};
use std::thread;
use std::time::{Duration, Instant};

fn publish(run: &Run, fade: Fade, away: bool) {
    let _ = run.mailbox.update(|scene| Scene {
        fade,
        suppression: Suppression {
            away,
            ..scene.suppression
        },
        ..scene
    });
}

fn wait_fades(run: &Run, want: &[Fade]) {
    let deadline = Instant::now() + BOUND;
    while *lock(&run.fades) != want {
        assert!(Instant::now() < deadline, "{:?}", lock(&run.fades));
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_fade_alone_starts_no_motion() {
    let run = start(Setup::default());
    run.wait_frames(1);
    publish(&run, Fade::Out, false);
    wait_fades(&run, &[Fade::Out]);
    run.assert_parked();
    assert_eq!(run.harness.total(), 0, "no clock wait for a fade");
    assert!(run.reports.try_recv().is_err(), "and no motion line");
    let _ = run.stop();
}

#[test]
fn a_hidden_window_takes_its_fade_at_once() {
    let run = start(Setup::default());
    run.wait_frames(1);
    publish(&run, Fade::None, true);
    publish(&run, Fade::Out, true);
    wait_fades(&run, &[Fade::Out]);
    publish(&run, Fade::In, true);
    wait_fades(&run, &[Fade::Out, Fade::In]);
    publish(&run, Fade::In, false);
    run.assert_parked();
    assert_eq!(*lock(&run.fades), [Fade::Out, Fade::In], "once per change");
    let _ = run.stop();
}

#[test]
fn a_note_of_a_fade_is_logged_at_once() {
    let run = start(Setup::default());
    run.wait_frames(1);
    publish(&run, Fade::Out, false);
    wait_fades(&run, &[Fade::Out]);
    run.assert_parked();
    let notes: Vec<String> = run.notes.try_iter().collect();
    assert!(notes.iter().any(|n| n == "fade: Out"), "{notes:?}");
    let _ = run.stop();
}
