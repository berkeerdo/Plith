//! Serit's `feed` signature: the floor slides in from the left between progress 0.10 and 0.80,
//! ease out cubic (plan 3, part B). It has no overlays; the slide is `floor_dx`.

use super::ramp;
use super::staged::Profile;

/// The slide starts here.
pub const SLIDE_FROM: f64 = 0.10;
/// The slide spans this much progress (it ends at 0.80).
pub const SLIDE_SPAN: f64 = 0.70;

/// No overlays; the open is done when the slide ends. Tuned only on the console with Berke.
pub(super) const PROFILE: Profile = Profile {
    ramps: &[],
    gate_at: SLIDE_FROM + SLIDE_SPAN,
};

/// The floor's offset as a fraction of the island's width: -1 (a full width to the left) before
/// the slide, 0 once it is in place. The painter multiplies by the island's current width, so
/// the pure timeline needs no width.
pub(super) fn floor_dx(progress: f64) -> f64 {
    let t = ramp(progress, SLIDE_FROM, SLIDE_SPAN);
    -(1.0 - t).powi(3)
}
