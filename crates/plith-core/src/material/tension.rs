//! Kablo's `tension` signature: the slack wire (`overlays[0]`, `wire-slack`) fades out while
//! the taut wire (`overlays[1]`, `wire-taut`) fades in (plan 3, part B).

use super::staged::{Profile, Ramp};
use super::{MAX_OVERLAYS, Overlay};

/// Both wires cross between progress 0.50 and 0.85. Tuned only on the console with Berke.
pub(super) const PROFILE: Profile = Profile {
    ramps: &[
        Ramp {
            from: 0.50,
            span: 0.35,
        },
        Ramp {
            from: 0.50,
            span: 0.35,
        },
    ],
    gate_at: 0.85,
};

/// Amount 0 is the collapsed look (slack shown, taut hidden), 1 the open look.
pub(super) fn overlays(amounts: [f32; MAX_OVERLAYS]) -> [Overlay; MAX_OVERLAYS] {
    let mut out = [Overlay::NONE; MAX_OVERLAYS];
    out[0].alpha = 1.0 - amounts[0];
    out[1].alpha = amounts[1];
    out
}
