//! The app side of the pointer gate: it owns `plith_core::gate::Gate`, feeds it the sampler's
//! readings and is the only place that sets the window's click-through bit and sampler.

use super::state::App;
use plith_core::demo::DemoStep;
use plith_core::gate::{Gate, GateState, Sample, Why, gate_line};
use plith_core::presence::Island;
use plith_core::shapes::REST;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

/// The gate and what was last applied to the window.
#[derive(Default)]
pub(super) struct GateHost {
    gate: Gate,
    /// The state last logged, so a change is logged once.
    logged: Option<GateState>,
    /// The click-through bit and the sampling switch last sent; `None` before the first sync.
    through: Option<bool>,
    sampling: Option<bool>,
    /// Whether a reading, and one inside the island, arrived since sampling last started.
    heard: (bool, bool),
    /// How long the rest had lasted at the last reading, for the `ready (rest)` log line.
    waited: Option<u64>,
}

/// Makes the demo's step channel and attaches its receiving end only on a demo run: an attached
/// demo stops the pointer sampler, so a normal run must never attach one.
pub(super) fn attach_demo_channel(app: &mut App, demo: bool) -> Sender<DemoStep> {
    let (steps, demo_steps) = mpsc::channel();
    if demo {
        app.attach_demo(demo_steps);
    }
    steps
}

impl GateHost {
    /// The gate's state, for tests.
    #[cfg(test)]
    pub(super) fn gate_state(&self) -> GateState {
        self.gate.state()
    }
}

impl App {
    /// One pointer reading from the sampler. Ignored while sampling is off (a reading that was
    /// already queued when it stopped).
    pub(super) fn on_pointer(&mut self, sample: Sample) {
        self.on_pointer_at(sample, self.now_ms());
    }

    /// `on_pointer` for a reading taken at `now_ms` on the app clock.
    pub(super) fn on_pointer_at(&mut self, sample: Sample, now_ms: u64) {
        if !self.gate_wants().1 {
            return;
        }
        if !self.gate.heard.0 {
            self.gate.heard.0 = true;
            self.log.line("gate: first reading");
        }
        if let Some((x, y)) = sample.at
            && !self.gate.heard.1
        {
            self.gate.heard.1 = true;
            self.log
                .line(&format!("gate: first reading inside at {x:.0},{y:.0}"));
        }
        self.feed_gate(sample, now_ms);
    }

    /// Feeds the gate one reading and applies the answer.
    /// The rest time is the live setting, so a change applies to the rest in progress.
    fn feed_gate(&mut self, sample: Sample, now_ms: u64) {
        let rest_ms = u64::from(self.settings.display.rest.ms());
        self.gate.gate.set_rest_ms(rest_ms);
        self.gate.gate.on_sample(sample, now_ms);
        self.gate.waited = self.gate.gate.waited(now_ms);
        self.sync_gate();
    }

    /// The demo's `rest` step: it stands in for the pointer while no sampler runs. `on` feeds two
    /// readings the rest time apart at the pill's centre, so the gate is ready at once; off feeds one
    /// reading outside the pill. Real pointer readings still pass the sampling guard of
    /// `on_pointer_at`.
    pub(super) fn demo_rest(&mut self, on: bool) {
        let now = self.now_ms();
        let sample = Sample {
            at: on.then_some((REST.width / 2.0, REST.height / 2.0)),
            left: false,
            ctrl: false,
            move_size: false,
        };
        self.feed_gate(sample, now);
        if on {
            let rest_ms = u64::from(self.settings.display.rest.ms());
            self.feed_gate(sample, now + rest_ms);
        }
    }

    /// Forgets the rest, lets clicks through and applies it.
    pub(super) fn reset_gate(&mut self) {
        self.gate.gate.reset();
        self.sync_gate();
    }

    /// A click that reaches a collapsed island the gate lets through was queued before the flip
    /// and must not open it.
    pub(super) fn gate_drops_click(&self) -> bool {
        !self.mailbox.latest().scene.expanded
            && !matches!(self.gate.gate.state(), GateState::Ready(_))
    }

    /// The window is attached: the first sync sends both settings.
    pub(super) fn gate_attached(&mut self) {
        self.gate.through = None;
        self.gate.sampling = None;
        self.sync_gate();
    }

    /// What the window should get now: click-through, and whether the sampler runs.
    fn gate_wants(&self) -> (bool, bool) {
        let state = self.gate.gate.state();
        let island = self.applied_island();
        let scene = self.mailbox.latest().scene;
        let shown = matches!(island, Island::Shown | Island::Paused) && !scene.expanded;
        let through = matches!(island, Island::Hint(_))
            || self.presence.fading
            || (shown && !state.takes_input());
        let sampling = shown && !scene.suppression.any() && self.demo.is_none();
        (through, sampling)
    }

    /// Applies the click-through bit and the sampling switch the state asks for, each only when
    /// it changed, and logs a gate change.
    pub(super) fn sync_gate(&mut self) {
        let state = self.gate.gate.state();
        if let Some(from) = self.gate.logged.replace(state)
            && from != state
        {
            let mut line = gate_line(from, state);
            if state == GateState::Ready(Why::Rest)
                && let Some(ms) = self.gate.waited
            {
                line = format!("{line} after {ms} ms");
            }
            self.log.line(&line);
        }
        let (through, sampling) = self.gate_wants();
        if let Some(window) = self.presence.window.as_deref() {
            if self.gate.through != Some(through) {
                self.gate.through = Some(through);
                window.set_click_through(through);
            }
            if self.gate.sampling != Some(sampling) {
                self.gate.sampling = Some(sampling);
                self.gate.heard = (false, false);
                self.log.line(if sampling {
                    "gate: sampling on"
                } else {
                    "gate: sampling off"
                });
                if !window.set_sampling(sampling) {
                    // The timer did not start: forget the switch so the next sync retries.
                    self.gate.sampling = None;
                    self.log.line("gate: sampling failed to start");
                }
            }
        }
        // The window takes input before the cue shows: a pill that looks ready must be ready.
        // The feed republishes only when the flag changed, so this runs on every sync.
        if let Some(feed) = &mut self.feed {
            feed.set_ready(state.cue(), &self.mailbox);
        }
    }

    /// Milliseconds on the app clock, the one tests drive.
    pub(super) fn now_ms(&self) -> u64 {
        Duration::try_from_secs_f64((self.now)())
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }
}

#[cfg(test)]
mod tests;
