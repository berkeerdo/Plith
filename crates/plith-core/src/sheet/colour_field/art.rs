//! The artwork of the open colour field: what the app has to deliver to the renderer, and when.
//!
//! The strip never changes; the square changes with the hue (to the whole degree) and with the
//! backdrop it is greyed against, so [`FieldArt::key`] is what the app compares to know whether
//! to regenerate.

use super::{SQUARE, STRIP, backdrop_of};
use crate::draw::{ArtId, ArtPixels};
use crate::sheet::{SheetFacts, SheetView};
use crate::theme::colour::Backdrop;
use crate::theme::field::{hue_strip, sl_art_id, sl_square};
use std::sync::Arc;

/// What the open field's art is made from.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldArt {
    /// The hue of the square.
    pub hue: f64,
    /// What the square is greyed against.
    pub backdrop: Backdrop,
}

impl FieldArt {
    /// The id of the square's art: it changes exactly when the square's pixels do.
    #[must_use]
    pub fn key(&self) -> ArtId {
        sl_art_id(self.hue, &self.backdrop)
    }
}

/// The art the open field needs, or `None` when no field is open.
#[must_use]
pub fn field_art_spec(facts: &SheetFacts, view: &SheetView) -> Option<FieldArt> {
    let state = view.colour_field.as_ref()?;
    Some(FieldArt {
        hue: state.hue,
        backdrop: backdrop_of(state.kind, facts),
    })
}

/// A size in DIP as pixels at `scale`.
fn px(dip: f64, scale: f64) -> u32 {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred
    let n = (dip * scale).round().max(1.0) as u32;
    n
}

/// The square's pixels at `scale` (pixels per DIP).
#[must_use]
pub fn square_art(spec: &FieldArt, scale: f64) -> Arc<ArtPixels> {
    Arc::new(sl_square(
        spec.hue,
        px(SQUARE.0, scale),
        px(SQUARE.1, scale),
        &spec.backdrop,
    ))
}

/// The strip's pixels at `scale`.
#[must_use]
pub fn strip_art(scale: f64) -> Arc<ArtPixels> {
    Arc::new(hue_strip(px(STRIP.0, scale), px(STRIP.1, scale)))
}
