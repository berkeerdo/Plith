//! The pixel work of a theme card thumbnail that needs no decoder: the artwork id, the pixel
//! size, a two stop fill and the cut of the island's bottom corners. The app and the render
//! example add the decoding of a material pack's floor raster on top.

use super::{CARD_CORNER, CARD_THUMB_H, CARD_THUMB_W};
use crate::draw::ArtId;
use crate::theme::colour::Rgb;

/// Premultiplied BGRA rows being built.
#[derive(Debug, Clone, PartialEq)]
pub struct CardPixels {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height * 4` bytes.
    pub bgra: Vec<u8>,
}

/// The artwork id of the card of pack `pack_id`: the same at every scale, so the id in the
/// window's lists never depends on the monitor.
#[must_use]
pub fn card_art_id(pack_id: &str) -> ArtId {
    // FNV-1a over the id, under a tag that keeps the ids clear of the other artwork.
    let hash = pack_id.bytes().fold(0x811C_9DC5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    ArtId(0x4341_5244_0000_0000 | u64::from(hash))
}

/// A scale that can be used: finite and positive, else 1.
fn usable(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// The thumbnail's size in pixels at `scale` (pixels per DIP).
#[must_use]
pub fn card_px(scale: f64) -> (u32, u32) {
    let px = |dip: f64| {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred
        let n = (dip * usable(scale)).round().max(1.0) as u32;
        n
    };
    (px(CARD_THUMB_W), px(CARD_THUMB_H))
}

/// An opaque fill of two stops, top to bottom, of the thumbnail's size at `scale`.
#[must_use]
pub fn card_gradient(scale: f64, top: Rgb, bottom: Rgb) -> CardPixels {
    let (width, height) = card_px(scale);
    let mut bgra = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        let t = (f64::from(y) + 0.5) / f64::from(height);
        let at = |i: usize| {
            let (a, b) = (f64::from(top.0[i]), f64::from(bottom.0[i]));
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
            let v = (a + (b - a) * t).round() as u8;
            v
        };
        let (r, g, b) = (at(0), at(1), at(2));
        for _ in 0..width {
            bgra.extend_from_slice(&[b, g, r, 255]);
        }
    }
    CardPixels {
        width,
        height,
        bgra,
    }
}

/// Makes the two bottom corners of the island's radius at `scale` transparent, anti-aliased.
pub fn cut_bottom_corners(art: &mut CardPixels, scale: f64) {
    let radius = CARD_CORNER * usable(scale);
    let (w, h) = (f64::from(art.width), f64::from(art.height));
    for y in 0..art.height {
        let cy = f64::from(y) + 0.5;
        if cy <= h - radius {
            continue;
        }
        for x in 0..art.width {
            let cx = f64::from(x) + 0.5;
            let dx = if cx < radius {
                radius - cx
            } else if cx > w - radius {
                cx - (w - radius)
            } else {
                continue;
            };
            let coverage = (radius - dx.hypot(cy - (h - radius)) + 0.5).clamp(0.0, 1.0);
            if coverage >= 1.0 {
                continue;
            }
            let i = (y as usize * art.width as usize + x as usize) * 4;
            for byte in &mut art.bgra[i..i + 4] {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
                let v = (f64::from(*byte) * coverage).round() as u8;
                *byte = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_follows_the_scale_and_a_bad_scale_counts_as_one() {
        assert_eq!(card_px(1.0), (87, 49));
        assert_eq!(card_px(2.0), (174, 98));
        assert_eq!(card_px(f64::NAN), (87, 49));
        assert_eq!(card_px(-3.0), (87, 49));
    }

    #[test]
    fn only_the_bottom_corners_are_cut() {
        let mut art = card_gradient(2.0, Rgb([200, 100, 50]), Rgb([200, 100, 50]));
        cut_bottom_corners(&mut art, 2.0);
        let alpha =
            |x: u32, y: u32| art.bgra[(y as usize * art.width as usize + x as usize) * 4 + 3];
        assert_eq!(alpha(0, 0), 255);
        assert_eq!(alpha(art.width - 1, 0), 255);
        assert_eq!(alpha(0, art.height - 1), 0);
        assert_eq!(alpha(art.width - 1, art.height - 1), 0);
        assert_eq!(alpha(art.width / 2, art.height - 1), 255);
    }
}
