//! Whether the collapsed island takes the pointer or lets clicks pass through to the window under it.
//! Pure logic: the app feeds it pointer readings and applies the answer.

/// How long the pointer must rest on the island before it takes input, in milliseconds, until
/// the app sets the chosen rest (`Gate::set_rest_ms`, ADR 0038).
pub const REST_MS: u64 = 200;
/// How far the pointer may drift and still count as resting, in DIP.
pub const REST_SLOP: f64 = 4.0;

/// One reading of the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Island DIP, `Some` only inside the drawn shape.
    pub at: Option<(f64, f64)>,
    /// The left button is down.
    pub left: bool,
    /// Ctrl is held.
    pub ctrl: bool,
    /// A window is being moved or resized somewhere on the desktop.
    pub move_size: bool,
}

/// What made the island ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The pointer rested on the island.
    Rest,
    /// Ctrl is held over the island.
    Ctrl,
}

/// What the island does with the pointer right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateState {
    /// Clicks pass through to the window under the island.
    Through,
    /// The island will take the next click and shows a cue.
    Ready(Why),
    /// A button already down came onto the island (a drag from outside) and it keeps the pointer
    /// until release.
    Drag,
}

impl GateState {
    /// Whether the island takes pointer input in this state.
    #[must_use]
    pub fn takes_input(self) -> bool {
        matches!(self, Self::Ready(_) | Self::Drag)
    }

    /// Whether the island shows the ready cue.
    #[must_use]
    pub fn cue(self) -> bool {
        matches!(self, Self::Ready(_))
    }

    fn word(self) -> &'static str {
        match self {
            Self::Through => "through",
            Self::Ready(Why::Rest) => "ready (rest)",
            Self::Ready(Why::Ctrl) => "ready (ctrl)",
            Self::Drag => "drag",
        }
    }
}

/// The pointer gate state machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    state: GateState,
    /// Where the current rest began, and when.
    rest: Option<((f64, f64), u64)>,
    /// The last reading was outside the shape with the button down.
    entered_held: bool,
    /// How long a rest must last, in milliseconds.
    rest_ms: u64,
}

impl Default for Gate {
    fn default() -> Self {
        Self::new()
    }
}

impl Gate {
    /// Starts letting clicks through, with no rest in progress.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: GateState::Through,
            rest: None,
            entered_held: false,
            rest_ms: REST_MS,
        }
    }

    /// How long a rest must last, in milliseconds.
    #[must_use]
    pub fn rest_ms(&self) -> u64 {
        self.rest_ms
    }

    /// Sets how long a rest must last; a rest in progress is judged by the new time.
    pub fn set_rest_ms(&mut self, ms: u64) {
        self.rest_ms = ms;
    }

    /// How long the current rest has lasted at `now_ms`; `None` without a rest.
    #[must_use]
    pub fn waited(&self, now_ms: u64) -> Option<u64> {
        self.rest.map(|(_, t)| now_ms.saturating_sub(t))
    }

    /// The current state.
    #[must_use]
    pub fn state(&self) -> GateState {
        self.state
    }

    /// Forgets the rest and lets clicks through.
    pub fn reset(&mut self) -> GateState {
        self.rest = None;
        self.entered_held = false;
        self.state = GateState::Through;
        self.state
    }

    /// Feeds one pointer reading taken at `now_ms` and returns the new state.
    pub fn on_sample(&mut self, s: Sample, now_ms: u64) -> GateState {
        let was_ready = matches!(self.state, GateState::Ready(_));
        self.state = match s.at {
            // A click that began while ready runs to its end, wherever the pointer goes.
            _ if was_ready && s.left => self.state,
            None => {
                self.rest = None;
                GateState::Through
            }
            Some(_) if s.left => {
                self.rest = None;
                // Only a button that was already down as the pointer came onto the shape is a
                // drag from outside. A press that begins on the shape stays a click for the
                // window below, until release.
                let arrived_held = self.state == GateState::Drag || self.entered_held;
                if s.move_size || !arrived_held {
                    GateState::Through
                } else {
                    GateState::Drag
                }
            }
            Some(p) => self.resting(p, s.ctrl, now_ms),
        };
        self.entered_held = s.at.is_none() && s.left;
        self.state
    }

    /// The state for a pointer inside the shape with the button up.
    fn resting(&mut self, p: (f64, f64), ctrl: bool, now_ms: u64) -> GateState {
        let moved = self.rest.is_none_or(|(a, _)| dist(a, p) > REST_SLOP);
        if moved {
            self.rest = Some((p, now_ms));
        }
        let since = self.rest.map_or(now_ms, |(_, t)| t);
        match self.state {
            GateState::Ready(Why::Rest) => GateState::Ready(Why::Rest),
            _ if ctrl => GateState::Ready(Why::Ctrl),
            _ if now_ms.saturating_sub(since) >= self.rest_ms => GateState::Ready(Why::Rest),
            _ => GateState::Through,
        }
    }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The log line for a state change, e.g. `gate: through -> ready (rest)`.
#[must_use]
pub fn gate_line(from: GateState, to: GateState) -> String {
    format!("gate: {} -> {}", from.word(), to.word())
}

#[cfg(test)]
mod tests;
