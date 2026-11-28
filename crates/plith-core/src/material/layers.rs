//! Firn's `layers` signature: three bands drop into place one after the other (plan 3, part B).
//! Each band is an overlay; it fades in as it falls `DROP_DIP` down onto its resting place.

use super::staged::{Profile, Ramp};
use super::{MAX_OVERLAYS, Overlay};

/// How far above its place a band starts, in DIP.
pub const DROP_DIP: f64 = 10.0;

/// The bands start at progress 0.40, 0.55 and 0.70, each over 0.20 of progress. Tuned only on
/// the console with Berke.
pub(super) const PROFILE: Profile = Profile {
    ramps: &[
        Ramp {
            from: 0.40,
            span: 0.20,
        },
        Ramp {
            from: 0.55,
            span: 0.20,
        },
        Ramp {
            from: 0.70,
            span: 0.20,
        },
    ],
    gate_at: 0.90,
};

/// Band `k` at amount `a`: alpha `a`, `DROP_DIP` up (negative `dy`) at 0 and in place at 1.
pub(super) fn overlays(amounts: [f32; MAX_OVERLAYS]) -> [Overlay; MAX_OVERLAYS] {
    let mut out = [Overlay::NONE; MAX_OVERLAYS];
    for (o, a) in out.iter_mut().zip(amounts).take(PROFILE.ramps.len()) {
        *o = Overlay {
            alpha: a,
            dy: -DROP_DIP * f64::from(1.0 - a),
        };
    }
    out
}
