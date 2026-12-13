//! The pacer on a scripted clock: every wait pops a scripted result and advances the shared
//! time by a scripted amount before it returns.

use super::{FramePacer, PacedFrame, Waited};
use crate::clock::{ClockError, FrameSource};
use plith_core::clock_choice::ClockKind;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

const HZ: f64 = 240.0;
const P: f64 = 1.0 / HZ;

/// One wait: seconds the wait takes, then its result (a raw time or an error).
type Step = (f64, Result<f64, ClockError>);

#[derive(Default)]
struct World {
    time: Cell<f64>,
    scripts: RefCell<Vec<(ClockKind, VecDeque<Step>)>>,
    refuse: RefCell<Vec<ClockKind>>,
}

impl World {
    /// Appends `steps` to `kind`'s script.
    fn script(&self, kind: ClockKind, steps: Vec<Step>) {
        let mut scripts = self.scripts.borrow_mut();
        match scripts.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, queue)) => queue.extend(steps),
            None => scripts.push((kind, steps.into())),
        }
    }
}

struct Scripted {
    kind: ClockKind,
    world: Rc<World>,
}

impl FrameSource for Scripted {
    fn wait(&mut self) -> Result<f64, ClockError> {
        let step = self
            .world
            .scripts
            .borrow_mut()
            .iter_mut()
            .find(|(kind, _)| *kind == self.kind)
            .and_then(|(_, steps)| steps.pop_front())
            .expect("a scripted wait");
        self.world.time.set(self.world.time.get() + step.0);
        step.1
    }

    fn kind(&self) -> ClockKind {
        self.kind
    }
}

type Pacer = FramePacer<
    Scripted,
    Box<dyn FnMut(ClockKind) -> Result<Scripted, ClockError>>,
    Box<dyn Fn() -> f64>,
>;

fn pacer(world: &Rc<World>, order: Vec<ClockKind>) -> Option<Pacer> {
    let opener = Rc::clone(world);
    let open: Box<dyn FnMut(ClockKind) -> Result<Scripted, ClockError>> = Box::new(move |kind| {
        if opener.refuse.borrow().contains(&kind) {
            return Err(ClockError::NoOutput);
        }
        Ok(Scripted {
            kind,
            world: Rc::clone(&opener),
        })
    });
    let clock = Rc::clone(world);
    let now: Box<dyn Fn() -> f64> = Box::new(move || clock.time.get());
    FramePacer::new(open, order, now, HZ)
}

fn ok(raw: f64) -> Step {
    (0.0, Ok(raw))
}

fn frame(waited: Waited) -> PacedFrame {
    waited.frame.expect("a paced frame")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn new_refuses_an_empty_order() {
    let world = Rc::new(World::default());
    assert!(pacer(&world, vec![]).is_none());
}

#[test]
fn first_frame_anchors_one_period_after_its_wake() {
    let world = Rc::new(World::default());
    world.script(ClockKind::Dcomp, vec![ok(1.0)]);
    let mut pacer = pacer(&world, vec![ClockKind::Dcomp]).unwrap();
    let got = frame(pacer.next_frame(|| {}).unwrap());
    assert!(near(got.tick.vblank, 1.0));
    assert_eq!(got.tick.periods, 1);
    assert!(near(got.anim_t, 1.0 + P));
    assert!(near(got.dt, P));
}

#[test]
fn wait_is_reported_on_a_dropped_sample() {
    let world = Rc::new(World::default());
    world.script(ClockKind::Dcomp, vec![(0.005, Err(ClockError::Timeout))]);
    let mut pacer = pacer(&world, vec![ClockKind::Dcomp, ClockKind::Timer]).unwrap();
    let waited = pacer.next_frame(|| {}).unwrap();
    assert!(waited.frame.is_none());
    assert!((waited.wait_ms - 5.0).abs() < 1e-6, "{}", waited.wait_ms);
    assert_eq!(pacer.kind(), ClockKind::Timer);
}

/// Four Dcomp wakes whose last three intervals are fast (the third demotes), then Timer.
fn demoted(world: &Rc<World>) -> (Pacer, Vec<Option<PacedFrame>>) {
    world.script(
        ClockKind::Dcomp,
        vec![ok(1.0), ok(1.0001), ok(1.0002), ok(1.0003)],
    );
    world.script(ClockKind::Timer, vec![ok(1.01), ok(2.0)]);
    let mut pacer = pacer(world, vec![ClockKind::Dcomp, ClockKind::Timer]).unwrap();
    let frames = (0..5)
        .map(|_| pacer.next_frame(|| {}).unwrap().frame)
        .collect();
    (pacer, frames)
}

#[test]
fn demotion_keeps_animation_time() {
    let world = Rc::new(World::default());
    let (pacer, frames) = demoted(&world);
    assert!(frames[0].is_some());
    assert!(frames[1..4].iter().all(Option::is_none), "{frames:?}");
    assert_eq!(pacer.kind(), ClockKind::Timer);
    let after = frames[4].expect("a frame on the timer");
    assert!(near(after.tick.vblank, 1.01));
    assert!(near(after.anim_t, 1.0 + 2.0 * P), "{}", after.anim_t);
}

#[test]
fn restart_goes_back_to_the_first_kind() {
    let world = Rc::new(World::default());
    let (mut pacer, _) = demoted(&world);
    world.script(ClockKind::Dcomp, vec![ok(2.0)]);
    pacer.restart();
    assert_eq!(pacer.kind(), ClockKind::Dcomp);
    let got = frame(pacer.next_frame(|| {}).unwrap());
    assert!(near(got.anim_t, 2.0 + P), "{}", got.anim_t);
}

#[test]
fn set_display_reopens_at_the_new_rate() {
    let world = Rc::new(World::default());
    world.script(ClockKind::Dcomp, vec![ok(1.0)]);
    world.script(ClockKind::Timer, vec![ok(1.5)]);
    let mut pacer = pacer(&world, vec![ClockKind::Dcomp]).unwrap();
    let first = frame(pacer.next_frame(|| {}).unwrap());
    pacer.set_display(120.0, vec![ClockKind::Timer]);
    assert_eq!(pacer.kind(), ClockKind::Timer);
    assert!(near(pacer.hz(), 120.0));
    assert!(near(pacer.period(), 1.0 / 120.0));
    let next = frame(pacer.next_frame(|| {}).unwrap());
    assert!(near(next.dt, 1.0 / 120.0));
    assert!(
        near(next.anim_t, first.anim_t + 1.0 / 120.0),
        "{}",
        next.anim_t
    );
}

#[test]
fn last_clock_is_never_demoted() {
    // The last three intervals are fast (under 0.15 period); the last wake is also a new vblank
    // (0.8 period after the anchor plus the late allowance), so it must still make a frame.
    let world = Rc::new(World::default());
    let wakes = [0.0, 0.5, 0.6, 0.7, 0.8].map(|n| ok(1.0 + n * P));
    world.script(ClockKind::Timer, wakes.into());
    let mut pacer = pacer(&world, vec![ClockKind::Timer]).unwrap();
    let frames: Vec<_> = (0..5)
        .map(|_| pacer.next_frame(|| {}).unwrap().frame)
        .collect();
    assert_eq!(pacer.kind(), ClockKind::Timer);
    let last = frames[4].expect("the last clock keeps its sample");
    // An early wake snaps the grid to it (`VsyncTimeline::lock`).
    assert!(
        near(last.tick.vblank, 1.0 + 0.8 * P),
        "{}",
        last.tick.vblank
    );
    assert_eq!(last.tick.periods, 1);
}

#[test]
fn last_clock_error_is_an_error() {
    let world = Rc::new(World::default());
    world.script(ClockKind::Timer, vec![(0.0, Err(ClockError::Timeout))]);
    let mut pacer = pacer(&world, vec![ClockKind::Timer]).unwrap();
    let error = pacer.next_frame(|| {}).unwrap_err();
    assert!(error.starts_with("frame clock timer failed"), "{error}");
}

#[test]
fn on_wait_runs_on_a_clock_error() {
    let world = Rc::new(World::default());
    world.script(ClockKind::Timer, vec![(0.0, Err(ClockError::Timeout))]);
    let mut pacer = pacer(&world, vec![ClockKind::Timer]).unwrap();
    let waits = Cell::new(0);
    let _ = pacer.next_frame(|| waits.set(waits.get() + 1));
    assert_eq!(waits.get(), 1);
}

#[test]
fn failed_open_does_not_call_on_wait() {
    let world = Rc::new(World::default());
    world.refuse.borrow_mut().push(ClockKind::Timer);
    let mut pacer = pacer(&world, vec![ClockKind::Timer]).unwrap();
    let waits = Cell::new(0);
    let error = pacer.next_frame(|| waits.set(waits.get() + 1)).unwrap_err();
    assert!(error.starts_with("no frame clock: timer"), "{error}");
    assert_eq!(waits.get(), 0);
}

#[test]
fn now_reads_the_clock_it_was_given() {
    let world = Rc::new(World::default());
    world.time.set(3.25);
    let pacer = pacer(&world, vec![ClockKind::Timer]).unwrap();
    assert!(near(pacer.now(), 3.25));
}
