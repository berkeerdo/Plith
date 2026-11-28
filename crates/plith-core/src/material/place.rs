//! The source centre of the material island, which sits at `(width / 2, 33)` DIP of the island.
//! Where each pack's pictures land relative to it is pack data (`theme::pack::Placement`).

use crate::geometry::IslandShape;
use crate::theme::pack::Signature;

/// The source centre's height below the island's top edge.
pub const SOURCE_Y: f64 = 33.0;

/// The source centre of an island of `shape` whose top-left is `origin`.
#[must_use]
pub fn source_point(shape: IslandShape, origin: (f64, f64)) -> (f64, f64) {
    (origin.0 + shape.width / 2.0, origin.1 + SOURCE_Y)
}

/// The reveal circle's radius: `reveal` (0..1) of the distance from the source centre to the
/// island's farthest corner.
#[must_use]
pub fn reveal_radius(shape: IslandShape, reveal: f64) -> f64 {
    let dx = shape.width / 2.0;
    let dy = SOURCE_Y.max(shape.height - SOURCE_Y);
    reveal.clamp(0.0, 1.0) * dx.hypot(dy)
}

/// Whether overlay `index` (of `count` in the pack's `motion.overlays`) is pressed into the
/// fabric and so drawn clipped to the reveal circle: every overlay, except Halka's last one
/// (the source disc), which floats over the reveal unclipped.
#[must_use]
pub fn clips_to_reveal(signature: Signature, index: usize, count: usize) -> bool {
    match signature {
        Signature::Rings | Signature::Still => index + 1 < count,
        Signature::Layers | Signature::Tension | Signature::Feed => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::{REST, REST_HIDDEN};

    fn shape(width: f64, height: f64) -> IslandShape {
        IslandShape {
            width,
            height,
            radius: 24.0,
        }
    }

    #[test]
    fn the_source_sits_top_centre() {
        assert_eq!(source_point(REST, (10.0, 4.0)), (110.0, 37.0));
    }

    #[test]
    fn full_reveal_reaches_the_far_corner() {
        let s = shape(600.0, 433.0);
        assert!((reveal_radius(s, 1.0) - 300.0_f64.hypot(400.0)).abs() < 1e-9);
        assert!((reveal_radius(s, 0.5) - 250.0).abs() < 1e-9);
        assert!(reveal_radius(s, -1.0).abs() < 1e-12);
    }

    #[test]
    fn only_the_halka_disc_floats_over_the_reveal() {
        let clipped = |sig, count| -> Vec<bool> {
            (0..count).map(|i| clips_to_reveal(sig, i, count)).collect()
        };
        assert_eq!(clipped(Signature::Rings, 4), [true, true, true, false]);
        assert_eq!(clipped(Signature::Layers, 3), [true; 3]);
        assert_eq!(clipped(Signature::Tension, 2), [true; 2]);
        assert!(clipped(Signature::Feed, 0).is_empty());
    }

    #[test]
    fn a_short_island_measures_to_its_top_corner() {
        // The source is 33 below the top: the top corners are the far ones at a 3 DIP sliver.
        let r = reveal_radius(REST_HIDDEN, 1.0);
        assert!((r - 100.0_f64.hypot(33.0)).abs() < 1e-9);
    }
}
