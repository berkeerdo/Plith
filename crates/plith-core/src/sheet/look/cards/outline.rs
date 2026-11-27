//! The 1 DIP frame around a card thumbnail, so a dark thumbnail reads against its card. It
//! follows the thumbnail's shape: square top corners and bottom corners of `CARD_CORNER`.

use super::CARD_CORNER;
use crate::draw::{Ink, Node, Rect};
use std::f64::consts::FRAC_PI_2;

/// Segments of one corner arc.
const ARC_STEPS: usize = 8;

/// The `Border` outline of the thumbnail at `at`, drawn on the thumbnail's outer 1 DIP.
#[must_use]
#[allow(clippy::cast_precision_loss)] // a handful of arc steps
pub(super) fn thumb_outline(at: Rect) -> Node {
    let (x0, y0, x1, y1) = (at.x + 0.5, at.y + 0.5, at.x + at.w - 0.5, at.y + at.h - 0.5);
    let r = CARD_CORNER - 0.5;
    let mut points = vec![(x0, y0), (x1, y0)];
    // Bottom right corner, then bottom left, both clockwise on screen.
    for (cx, cy, from) in [(x1 - r, y1 - r, 0.0), (x0 + r, y1 - r, FRAC_PI_2)] {
        for i in 0..=ARC_STEPS {
            let a = from + FRAC_PI_2 * i as f64 / ARC_STEPS as f64;
            points.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    points.push((x0, y0));
    Node::Stroke {
        points,
        width: 1.0,
        ink: Ink::Border,
        dashed: false,
    }
}
