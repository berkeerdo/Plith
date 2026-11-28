//! Halka layers by role, for tests that build a frame by hand.

use plith_core::material::{MaterialLayers, Overlay, Reveal};

/// The reveal, the three rings, the disc (opacity, lift up in DIP) and the pill.
pub fn halka_layers(
    reveal: f64,
    rings: [f32; 3],
    (disc, lift): (f32, f64),
    pill: f32,
) -> MaterialLayers {
    let ring = |alpha| Overlay { alpha, dy: 0.0 };
    MaterialLayers {
        reveal: Reveal::of(reveal),
        overlays: [
            ring(rings[0]),
            ring(rings[1]),
            ring(rings[2]),
            Overlay {
                alpha: disc,
                dy: -lift,
            },
        ],
        floor_dx: 0.0,
        pill,
    }
}
