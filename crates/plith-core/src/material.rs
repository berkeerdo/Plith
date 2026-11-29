//! The open and collapse motion of a material theme as pure data: one timeline per signature
//! (`rings`, `layers`, `tension`, `feed`; spec `2026-11-26-theme-worlds-design.md`).
//!
//! Every timeline is driven by the morph's `progress` (height between its start and target, so
//! it follows the spring and its retargets) and by time for holds, fades and the collapse. It
//! fills a [`MaterialLayers`]: the reveal, up to [`MAX_OVERLAYS`] overlays in the pack's
//! `motion.overlays` order (each with an alpha and a vertical offset), the floor's horizontal
//! slide and the pill. The content gate (Berke, 2026-11-26) keeps the page content of an open
//! waiting until the overlays have settled, so no frame shows moving overlays and page text
//! together; [`MaterialMotion::content_gate`] latches open in `advance`.

#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]

pub mod art;
mod feed;
mod layers;
mod line;
pub mod place;
mod rings;
mod staged;
mod tension;

pub use line::MorphLine;
pub use rings::{
    ALL_PRESSED_AT, FADE_MS, HOLD_MS, LIFT_DIP, LIFT_FROM, LIFT_TO, PILL_GONE_AT, PRESS_SPAN,
    REPLAY_BELOW, RIPPLE_FROM, RISE_MS, RISE_STEP_MS,
};

use crate::theme::pack::Signature;
use rings::Rings;
use staged::Staged;

/// The most overlays a signature drives (Halka: three rings and the disc).
pub const MAX_OVERLAYS: usize = 4;
/// The reveal circle reaches the far corner at this morph progress.
pub const REVEAL_FULL_AT: f64 = 0.55;

/// One overlay's look this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay {
    /// Opacity, 0..1.
    pub alpha: f32,
    /// Vertical offset from the overlay's placed position, in DIP (negative is up).
    pub dy: f64,
}

impl Overlay {
    /// Not shown, in place.
    pub const NONE: Self = Self {
        alpha: 0.0,
        dy: 0.0,
    };
}

/// How much of the floor is revealed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reveal {
    /// A circle from the source centre, 0..1 of the far-corner radius (below 1).
    Circle(f64),
    /// The whole shape.
    Full,
}

impl Reveal {
    /// `Full` from 1 on, else the circle at `fraction`.
    #[must_use]
    pub fn of(fraction: f64) -> Self {
        if fraction >= 1.0 {
            Self::Full
        } else {
            Self::Circle(fraction)
        }
    }

    /// The reveal as a 0..1 fraction (`Full` is 1).
    #[must_use]
    pub fn fraction(self) -> f64 {
        match self {
            Self::Circle(r) => r,
            Self::Full => 1.0,
        }
    }
}

/// Everything the painter needs for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialLayers {
    /// How much of the floor is revealed.
    pub reveal: Reveal,
    /// The overlays in `motion.overlays` order; the ones a pack does not have are unused.
    pub overlays: [Overlay; MAX_OVERLAYS],
    /// The floor's horizontal offset as a fraction of the island's current width (0 in place,
    /// -1 a full width to the left); the painter multiplies by the width. Only `feed` moves it.
    pub floor_dx: f64,
    /// Collapsed pill opacity.
    pub pill: f32,
}

impl MaterialLayers {
    /// Halka collapsed: the pill only. A plain theme paints [`Self::OPEN`].
    pub const COLLAPSED: Self = rings::COLLAPSED;
    /// Halka open at rest: the fabric fully revealed, the disc gone.
    pub const OPEN: Self = rings::OPEN;

    /// The layers of `sig` collapsed at rest.
    #[must_use]
    pub fn collapsed(sig: Signature) -> Self {
        match sig {
            Signature::Rings | Signature::Still => Self::COLLAPSED,
            _ => staged::rest(sig, 0.0),
        }
    }

    /// The layers of `sig` open at rest. `layers` and `tension` show their overlays in the
    /// open look (`tension` has its slack wire faded out); `rings` rests with none.
    #[must_use]
    pub fn open(sig: Signature) -> Self {
        match sig {
            Signature::Rings | Signature::Still => Self::OPEN,
            _ => staged::rest(sig, 1.0),
        }
    }
}

/// The idle look's opacity in a frame with the page content at `content`: `1 - content` for a
/// plain theme (`pill` is `None`). With a material it is also never above the material's `pill`
/// opacity, so it leaves with the black pill and never sits over the fabric in the collapsed
/// ink, whatever the page wait (Berke, 2026-11-26).
#[must_use]
pub fn idle_look_alpha(content: f32, pill: Option<f32>) -> f32 {
    let handover = 1.0 - content.clamp(0.0, 1.0);
    pill.map_or(handover, |p| handover.min(p.clamp(0.0, 1.0)))
}

/// Morph progress from the current height: 0 at `rest`, 1 at `open`, clamped; 1 when `open <= rest`.
#[must_use]
pub fn morph_progress(height: f64, rest: f64, open: f64) -> f64 {
    if open <= rest {
        return 1.0;
    }
    ((height - rest) / (open - rest)).clamp(0.0, 1.0)
}

fn ramp(t: f64, from: f64, len: f64) -> f64 {
    ((t - from) / len).clamp(0.0, 1.0)
}

/// The reveal circle's fraction at morph `progress`.
fn reveal_at(progress: f64) -> f64 {
    (progress / REVEAL_FULL_AT).clamp(0.0, 1.0)
}

#[derive(Debug)]
enum Inner {
    Rings(Rings),
    Staged(Staged),
}

/// The material timeline state of one signature.
#[derive(Debug)]
pub struct MaterialMotion {
    sig: Signature,
    inner: Inner,
    /// After a signature switch: the layers stay at the new signature's rest until the next
    /// expand or collapse starts a timeline.
    held: bool,
}

impl MaterialMotion {
    /// A timeline for `sig` at rest, collapsed. `Still` has no timeline of its own and runs
    /// Halka's (it is only used by a pack with a floor but no `motion.open`).
    #[must_use]
    pub fn new(sig: Signature) -> Self {
        let inner = match sig {
            Signature::Rings | Signature::Still => Inner::Rings(Rings::new()),
            _ => Inner::Staged(Staged::new(sig)),
        };
        Self {
            sig,
            inner,
            held: false,
        }
    }

    /// A timeline for `sig` at rest, open (an island that jumped open with no motion, such as a
    /// suppressed scene).
    #[must_use]
    pub fn open(sig: Signature) -> Self {
        let inner = match sig {
            Signature::Rings | Signature::Still => Inner::Rings(Rings::open()),
            _ => Inner::Staged(Staged::open(sig)),
        };
        Self {
            sig,
            inner,
            held: false,
        }
    }

    /// The signature this timeline runs.
    #[must_use]
    pub fn signature(&self) -> Signature {
        self.sig
    }

    /// Switches to `sig` at the rest that matches the current open or collapsed state, with no
    /// timeline running: a theme switch mid-motion starts the new signature from its rest,
    /// never from the middle of a timeline. The layers then stay at that rest, at any morph
    /// progress, until the next expand from collapsed or the next collapse starts a timeline.
    pub fn set_signature(&mut self, sig: Signature) {
        let open = self.is_open();
        *self = if open {
            Self::open(sig)
        } else {
            Self::new(sig)
        };
        self.held = true;
    }

    fn is_open(&self) -> bool {
        match &self.inner {
            Inner::Rings(r) => r.is_open(),
            Inner::Staged(s) => s.is_open(),
        }
    }

    /// Start (or restart) the open sequence; `progress` is the morph progress right now. While
    /// open or opening this is a no-op, so a page switch replays nothing. During a collapse the
    /// overlays replay only if the reveal had shrunk below `REPLAY_BELOW`; either way they
    /// continue from their current values, so nothing jumps.
    pub fn expand(&mut self, now_ms: f64, progress: f64) {
        if !self.is_open() {
            self.held = false;
        }
        match &mut self.inner {
            Inner::Rings(r) => r.expand(now_ms, progress),
            Inner::Staged(s) => s.expand(now_ms, progress),
        }
    }

    /// Records the frame at `now_ms` and `progress` (the latches of the open). Call it every
    /// frame before [`Self::layers`].
    pub fn advance(&mut self, now_ms: f64, progress: f64) {
        match &mut self.inner {
            Inner::Rings(r) => r.advance(now_ms, progress),
            Inner::Staged(s) => s.advance(now_ms, progress),
        }
    }

    /// Start the collapse sequence from the layers' current overlay values.
    pub fn collapse(&mut self, now_ms: f64) {
        self.held = false;
        match &mut self.inner {
            Inner::Rings(r) => r.collapse(now_ms),
            Inner::Staged(s) => s.collapse(now_ms),
        }
    }

    /// The layers at `now_ms` for the morph's current `progress` (0..1), the latches as of the
    /// last [`Self::advance`].
    #[must_use]
    pub fn layers(&self, now_ms: f64, progress: f64) -> MaterialLayers {
        if self.held {
            return if self.is_open() {
                MaterialLayers::open(self.sig)
            } else {
                MaterialLayers::collapsed(self.sig)
            };
        }
        match &self.inner {
            Inner::Rings(r) => r.layers(now_ms, progress),
            Inner::Staged(s) => s.layers(now_ms, progress),
        }
    }

    /// The content gate: false while an open still has overlays to settle, so its page content
    /// must wait (it latches open in [`Self::advance`] and stays open through a page switch).
    /// Always true while collapsed or collapsing.
    #[must_use]
    pub fn content_gate(&self) -> bool {
        match &self.inner {
            Inner::Rings(r) => r.content_gate(),
            Inner::Staged(s) => s.content_gate(),
        }
    }

    /// True when the page content of this frame must be hidden because overlays are moving: in
    /// Halka while any ring shows (the rule of 2026-11-26, also while they fade on a
    /// collapse), in the other signatures while the open's content gate is shut.
    #[must_use]
    pub fn masks_content(&self, layers: &MaterialLayers) -> bool {
        match &self.inner {
            Inner::Rings(_) => layers.overlays[..3].iter().any(|o| o.alpha > 0.0),
            Inner::Staged(s) => !s.content_gate(),
        }
    }

    /// True when nothing is animating: the overlays done (and, while open, the content gate
    /// latched open by an [`Self::advance`]) and the progress at the end of the direction.
    #[must_use]
    pub fn is_settled(&self, now_ms: f64, progress: f64) -> bool {
        match &self.inner {
            Inner::Rings(r) => r.is_settled(now_ms, progress),
            Inner::Staged(s) => s.is_settled(now_ms, progress),
        }
    }
}

#[cfg(test)]
mod tests;
