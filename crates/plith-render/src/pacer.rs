//! Frame pacing for any surface: the clock to wait on (opened lazily, demoted down a preference
//! order when it fails or returns without waiting for a vblank), a phase lock on the display's
//! vblank grid, and animation time in whole periods, so a spring never sees a grid snap.
//!
//! The island's render loop paces its motions with it; a surface outside Plith (a menu bar)
//! can write its own short loop on it. The shape of such a loop is the OSD's
//! (`plith-osd/src/render.rs`):
//! - park on your own input until something should move;
//! - call [`FramePacer::restart`] before each motion (back to the best clock, a fresh lock);
//! - per frame call [`FramePacer::next_frame`]; a `None` frame means wait again (a dropped
//!   sample after a demotion, or a wake with no new vblank);
//! - step the springs by `dt`, paint, present, and stop when they settle;
//! - on a display change call [`FramePacer::set_display`] with the new rate and clock order.
//!
//! [`ClockKind`] and [`Tick`] are re-exported here, so a consumer needs no `plith-core` for them.

pub(crate) mod clocks;

use crate::clock::{ClockError, FrameSource};
use clocks::Clocks;
pub use plith_core::clock_choice::ClockKind;
pub use plith_core::timeline::Tick;
use plith_core::timeline::{FrameStamper, VsyncTimeline};

/// One paced frame: the locked vblank and the animation time to step to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PacedFrame {
    /// The locked vblank (`periods` is the whole periods since the previous one).
    pub tick: Tick,
    /// Animation time of the frame: when it is shown, in seconds on the clock's origin.
    pub anim_t: f64,
    /// Seconds to step the springs by: whole periods, never a vblank difference.
    pub dt: f64,
}

/// What one wait gave: always the time waited, and a frame unless the sample was dropped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waited {
    /// Milliseconds the wait took, also when no frame came of it.
    pub wait_ms: f64,
    /// `None` after a demotion (the sample is dropped) or a wake with no new vblank.
    pub frame: Option<PacedFrame>,
}

/// Paces frames on the best clock that works: see the module docs.
pub struct FramePacer<C, O, N> {
    clocks: Clocks<C, O>,
    now: N,
    prev_raw: Option<(ClockKind, f64)>,
    timeline: VsyncTimeline,
    stamper: FrameStamper,
    hz: f64,
    period: f64,
}

impl<C, O, N> FramePacer<C, O, N>
where
    C: FrameSource,
    O: FnMut(ClockKind) -> Result<C, ClockError>,
    N: Fn() -> f64,
{
    /// A pacer that opens kinds from `order` (best first; the last one is never demoted) with
    /// `open`, reads raw seconds from `now` (the origin the clocks use) on a display at `hz`.
    /// `None` for an empty `order`. `hz` must be positive: at zero or below no wake ever
    /// locks, so every frame is `None` and no error says why.
    pub fn new(open: O, order: Vec<ClockKind>, now: N, hz: f64) -> Option<Self> {
        if order.is_empty() {
            return None;
        }
        Some(Self {
            clocks: Clocks::new(open, order),
            now,
            prev_raw: None,
            timeline: VsyncTimeline::new(hz),
            stamper: FrameStamper::default(),
            hz,
            period: 1.0 / hz,
        })
    }

    /// Back to the best clock with fresh health and a fresh phase lock; animation time
    /// restarts at the next frame. Call it before each motion.
    pub fn restart(&mut self) {
        self.clocks.restart();
        self.prev_raw = None;
        self.timeline.reset();
        self.stamper.reset();
    }

    /// Waits for the next tick and paces it. `on_wait` runs as soon as the clock's wait
    /// returns (on an error too), never when no clock could be opened. `wait_ms` also counts
    /// opening a clock when this call had to open one (the first call, after a demotion,
    /// `restart` or `set_display`).
    ///
    /// # Errors
    /// No clock kind opens, or the last kind's wait fails. The pacer stays usable: the next
    /// call waits on the same clock again, and [`FramePacer::restart`] tries from the best kind.
    pub fn next_frame(&mut self, on_wait: impl FnOnce()) -> Result<Waited, String> {
        let began = (self.now)();
        let source = self.clocks.source()?;
        let kind = source.kind();
        let result = source.wait();
        on_wait();
        let wait_ms = ((self.now)() - began) * 1000.0;
        let demote = match &result {
            Ok(raw) => self.observe_tick(kind, *raw),
            Err(_) => true,
        };
        let dropped = Waited {
            wait_ms,
            frame: None,
        };
        let raw = match result {
            // The last clock is never demoted: it keeps its samples.
            Ok(raw) if !demote || self.clocks.is_last() => raw,
            Err(error) if self.clocks.is_last() => {
                return Err(format!("frame clock {} failed: {error}", kind.as_str()));
            }
            _ => {
                self.clocks.demote();
                self.prev_raw = None;
                // A new source has its own phase: lock afresh, keep the animation time running.
                self.timeline.reset();
                return Ok(dropped);
            }
        };
        let Some(tick) = self.timeline.lock(raw) else {
            return Ok(dropped);
        };
        let (anim_t, dt) = self.stamper.stamp(tick);
        Ok(Waited {
            wait_ms,
            frame: Some(PacedFrame { tick, anim_t, dt }),
        })
    }

    /// The display changed: a new rate and clock order (an empty one keeps the old order).
    /// The next wait opens the best kind for it; animation time runs on.
    pub fn set_display(&mut self, hz: f64, order: Vec<ClockKind>) {
        self.hz = hz;
        self.period = 1.0 / hz;
        self.timeline = VsyncTimeline::new(hz);
        self.clocks.replace_order(order);
    }

    /// The clock kind in use, or the one the next wait opens.
    #[must_use]
    pub fn kind(&self) -> ClockKind {
        self.clocks.kind()
    }

    /// The display's nominal refresh rate.
    #[must_use]
    pub fn hz(&self) -> f64 {
        self.hz
    }

    /// The nominal vblank period in seconds.
    #[must_use]
    pub fn period(&self) -> f64 {
        self.period
    }

    /// Raw seconds since the clocks' origin.
    #[must_use]
    pub fn now(&self) -> f64 {
        (self.now)()
    }

    /// Feeds the clock health the interval since the previous wake of the same source; true
    /// means demote. The first wake of a source has nothing to measure against.
    fn observe_tick(&mut self, kind: ClockKind, raw: f64) -> bool {
        let previous = self.prev_raw.replace((kind, raw));
        match previous {
            Some((prev_kind, prev)) if prev_kind == kind => {
                self.clocks.health.observe(raw - prev, self.period)
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests;
