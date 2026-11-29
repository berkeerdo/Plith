//! The timeline `layers`, `tension` and `feed` share: each overlay has an amount (0 to 1) that
//! ramps with the morph progress while opening, never goes back down while opening, and fades
//! back to 0 in reverse order on collapse. What an amount looks like (alpha, drop) is the
//! signature's own mapping (`layers`, `tension`, `feed` modules); the floor slide of `feed` is a
//! pure function of the progress.
//!
//! These signatures rest open with their overlays shown (the edge is the world), so unlike the
//! rings there is no hold and fade: the content gate of an open latches when the progress first
//! passes the end of the last ramp.

#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]

use super::rings::{RISE_MS, RISE_STEP_MS};
use super::{MAX_OVERLAYS, MaterialLayers, Overlay, ramp, reveal_at};
use crate::theme::pack::Signature;

/// Where an overlay's amount ramps: from `from` over `span` of progress.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ramp {
    pub from: f64,
    pub span: f64,
}

/// A signature's schedule.
#[derive(Clone, Copy, Debug)]
pub(super) struct Profile {
    /// One ramp per overlay in use (the overlays in `motion.overlays` order).
    pub ramps: &'static [Ramp],
    /// The progress where the open is done and its page content may come in.
    pub gate_at: f64,
}

type Amounts = [f32; MAX_OVERLAYS];

/// Progress tolerance for "at the end" in `is_settled`.
const PROGRESS_EPS: f64 = 1e-3;
/// A reopen during a collapse replays the overlays only if the reveal had shrunk below this.
const REPLAY_BELOW: f64 = 0.10;

fn profile(sig: Signature) -> Profile {
    match sig {
        Signature::Layers => super::layers::PROFILE,
        Signature::Tension => super::tension::PROFILE,
        _ => super::feed::PROFILE,
    }
}

fn overlays(sig: Signature, amounts: Amounts) -> [Overlay; MAX_OVERLAYS] {
    match sig {
        Signature::Layers => super::layers::overlays(amounts),
        Signature::Tension => super::tension::overlays(amounts),
        _ => [Overlay::NONE; MAX_OVERLAYS],
    }
}

/// How far the floor is slid out to the left, as a fraction (0 to 1) of the island's width.
fn floor_dx(sig: Signature, progress: f64) -> f64 {
    match sig {
        Signature::Feed => super::feed::floor_dx(progress),
        _ => 0.0,
    }
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Collapsed,
    /// Opening or open. Each overlay's amount runs from its `base` (0 on a fresh open, the
    /// current value on a replay) to 1 as the latched progress `peak` passes its ramp. `content`
    /// latches true when `peak` passes the end of the last ramp.
    Expanding {
        base: Amounts,
        peak: f64,
        content: bool,
    },
    /// `collapse` was called at `since`; the amounts fade from `from`, last overlay first.
    Collapsing {
        since: f64,
        from: Amounts,
    },
    /// A reopen that does not replay: the amounts rise from `from` to 1 over `RISE_MS` from
    /// `since`, and the content is not held back.
    Restoring {
        since: f64,
        from: Amounts,
    },
}

/// A staged timeline state.
#[derive(Debug)]
pub(super) struct Staged {
    sig: Signature,
    phase: Phase,
}

impl Staged {
    pub(super) fn new(sig: Signature) -> Self {
        Self {
            sig,
            phase: Phase::Collapsed,
        }
    }

    pub(super) fn open(sig: Signature) -> Self {
        Self {
            sig,
            phase: Phase::Expanding {
                base: [0.0; MAX_OVERLAYS],
                peak: 1.0,
                content: true,
            },
        }
    }

    pub(super) fn is_open(&self) -> bool {
        matches!(
            self.phase,
            Phase::Expanding { .. } | Phase::Restoring { .. }
        )
    }

    fn used(&self) -> usize {
        profile(self.sig).ramps.len()
    }

    fn amounts_at(&self, now_ms: f64) -> Amounts {
        match self.phase {
            Phase::Collapsed => [0.0; MAX_OVERLAYS],
            Phase::Expanding { base, peak, .. } => self.grown(base, peak),
            Phase::Collapsing { since, from } => {
                let used = self.used();
                let t = now_ms - since;
                let mut out = from;
                for (k, a) in out.iter_mut().enumerate().take(used) {
                    let delay = (used - 1 - k) as f64 * RISE_STEP_MS;
                    *a = from[k] * (1.0 - ramp(t, delay, RISE_MS)) as f32;
                }
                out
            }
            Phase::Restoring { since, from } => {
                let r = ramp(now_ms - since, 0.0, RISE_MS) as f32;
                let mut out = from;
                for a in out.iter_mut().take(self.used()) {
                    *a += (1.0 - *a) * r;
                }
                out
            }
        }
    }

    /// The amounts at the latched progress `peak`, rising from `base`; exactly `base` before a
    /// ramp and exactly 1 at its end.
    fn grown(&self, base: Amounts, peak: f64) -> Amounts {
        let mut out = [0.0; MAX_OVERLAYS];
        for (k, r) in profile(self.sig).ramps.iter().enumerate() {
            let x = ramp(peak, r.from, r.span) as f32;
            out[k] = if x >= 1.0 {
                1.0
            } else {
                base[k] + (1.0 - base[k]) * x
            };
        }
        out
    }

    fn collapse_done_ms(&self) -> f64 {
        match self.used() {
            0 => 0.0,
            used => (used - 1) as f64 * RISE_STEP_MS + RISE_MS,
        }
    }

    /// Start (or restart) the open; a no-op while open or opening. During a collapse the
    /// overlays replay (rise from their current amounts, the content held back) only if the
    /// reveal had shrunk below `REPLAY_BELOW`; otherwise they rise back at once, with the
    /// content not held. Either way nothing jumps.
    pub(super) fn expand(&mut self, now_ms: f64, progress: f64) {
        match self.phase {
            Phase::Expanding { .. } | Phase::Restoring { .. } => {}
            Phase::Collapsed => {
                self.phase = Phase::Expanding {
                    base: [0.0; MAX_OVERLAYS],
                    peak: progress,
                    content: false,
                }
            }
            Phase::Collapsing { .. } => {
                let left = self.amounts_at(now_ms);
                self.phase = if reveal_at(progress) < REPLAY_BELOW {
                    Phase::Expanding {
                        base: left,
                        peak: progress,
                        content: false,
                    }
                } else {
                    Phase::Restoring {
                        since: now_ms,
                        from: left,
                    }
                };
            }
        }
    }

    /// Latches the highest progress so far while expanding, and the content gate with it.
    pub(super) fn advance(&mut self, _now_ms: f64, progress: f64) {
        let gate_at = profile(self.sig).gate_at;
        if let Phase::Expanding { peak, content, .. } = &mut self.phase {
            *peak = peak.max(progress);
            *content |= *peak >= gate_at;
        }
    }

    /// Start the collapse from the current amounts.
    pub(super) fn collapse(&mut self, now_ms: f64) {
        if let Phase::Collapsed | Phase::Collapsing { .. } = self.phase {
            return;
        }
        self.phase = Phase::Collapsing {
            since: now_ms,
            from: self.amounts_at(now_ms),
        };
    }

    pub(super) fn layers(&self, now_ms: f64, progress: f64) -> MaterialLayers {
        let pill = 1.0 - ramp(progress, 0.0, super::rings::PILL_GONE_AT);
        MaterialLayers {
            reveal: super::Reveal::of(reveal_at(progress)),
            overlays: overlays(self.sig, self.amounts_at(now_ms)),
            floor_dx: floor_dx(self.sig, progress),
            pill: pill as f32,
        }
    }

    pub(super) fn content_gate(&self) -> bool {
        match self.phase {
            Phase::Expanding { content, .. } => content,
            Phase::Restoring { .. } | Phase::Collapsed | Phase::Collapsing { .. } => true,
        }
    }

    pub(super) fn is_settled(&self, now_ms: f64, progress: f64) -> bool {
        match self.phase {
            Phase::Collapsed => progress <= PROGRESS_EPS,
            Phase::Expanding { content, .. } => content && progress >= 1.0 - PROGRESS_EPS,
            Phase::Restoring { since, .. } => {
                now_ms - since >= RISE_MS && progress >= 1.0 - PROGRESS_EPS
            }
            Phase::Collapsing { since, .. } => {
                now_ms - since >= self.collapse_done_ms() && progress <= PROGRESS_EPS
            }
        }
    }
}

/// The layers of `sig` at rest: every overlay at amount `amount` (0 collapsed, 1 open), the
/// floor in place.
pub(super) fn rest(sig: Signature, amount: f32) -> MaterialLayers {
    let used = profile(sig).ramps.len();
    let mut amounts = [0.0; MAX_OVERLAYS];
    for a in amounts.iter_mut().take(used) {
        *a = amount;
    }
    let progress = f64::from(amount);
    MaterialLayers {
        reveal: super::Reveal::of(reveal_at(progress)),
        overlays: overlays(sig, amounts),
        floor_dx: floor_dx(sig, progress),
        pill: 1.0 - amount,
    }
}
