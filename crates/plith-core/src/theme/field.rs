//! The pixels of the custom colour field (`docs/design/settings/r2/gorunum.md`, "Özel field"):
//! the hue strip and the saturation and lightness square of one hue, in HSL.
//!
//! Pure: the app turns these into the artwork the sheet names. A square pixel that cannot be read
//! on the backdrop (below 3:1, the bar of an accent) is blended toward the spec 11 grey, so the
//! user sees which colours the solve would have to move.

// HSL uses single-letter names (h, s, l, r, g, b); `max == r` compares a value with itself.
#![allow(clippy::many_single_char_names, clippy::float_cmp)]

use super::colour::{Backdrop, Rgb, worst_contrast_lum};
use crate::draw::{ArtId, ArtPixels};

/// The artwork id of the hue strip: the same for every size.
pub const HUE_STRIP_ART: ArtId = ArtId(0x4855_4553_0000_0001);
/// The tag of the square's artwork ids.
const SQUARE_TAG: u64 = 0x534C_5351_0000_0000;
/// The contrast a square pixel must reach on the backdrop to stay clear.
const BAR: f64 = 3.0;
/// The colour a failing pixel is blended toward (spec 11).
const GREY: [u8; 3] = [0x2B, 0x28, 0x24];
/// How much of [`GREY`] a failing pixel gets.
const GREY_SHARE: f64 = 0.7;

/// The colour at hue `hue` (degrees), saturation `s` and lightness `l` (both 0 to 1), in HSL.
#[must_use]
pub fn pick_at(hue: f64, s: f64, l: f64) -> Rgb {
    Rgb(channels(hue, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0)))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
fn byte(v: f64) -> u8 {
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

fn channels(hue: f64, s: f64, l: f64) -> [u8; 3] {
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let sector = hue.rem_euclid(360.0) / 60.0;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector {
        v if v < 1.0 => (chroma, x, 0.0),
        v if v < 2.0 => (x, chroma, 0.0),
        v if v < 3.0 => (0.0, chroma, x),
        v if v < 4.0 => (0.0, x, chroma),
        v if v < 5.0 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = l - chroma / 2.0;
    [byte(r + m), byte(g + m), byte(b + m)]
}

/// The hue (degrees), saturation and lightness of a colour. The hue of a grey is 0.
#[must_use]
pub fn hsl_of(rgb: Rgb) -> (f64, f64, f64) {
    let [r, g, b] = rgb.0.map(|c| f64::from(c) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = f64::midpoint(max, min);
    let d = max - min;
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

/// Whole degrees of a hue, 0 to 359: the square is drawn for these.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 360
fn whole_degrees(hue: f64) -> u32 {
    (hue.rem_euclid(360.0).round() as u32) % 360
}

/// The artwork id of the square of `hue` over `backdrop`: it changes with the whole degree of the
/// hue and with the backdrop, and with nothing else (not the size).
#[must_use]
pub fn sl_art_id(hue: f64, backdrop: &Backdrop) -> ArtId {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64 ^ u64::from(whole_degrees(hue));
    let mut mix = |v: u64| hash = (hash ^ v).wrapping_mul(0x0100_0000_01B3);
    match backdrop {
        Backdrop::Flat { lums } => {
            mix(1);
            for l in lums {
                mix(l.to_bits());
            }
        }
        Backdrop::Range { min, max } => {
            mix(2);
            mix(min.to_bits());
            mix(max.to_bits());
        }
    }
    // Fold the 64 bits to 32 so that the tag stays clear of the hash.
    ArtId(SQUARE_TAG | ((hash >> 32) ^ (hash & 0xFFFF_FFFF)))
}

fn art(id: ArtId, width: u32, height: u32, bgra: Vec<u8>) -> ArtPixels {
    ArtPixels {
        id,
        width,
        height,
        bgra: bgra.into(),
    }
}

/// The hue strip: every hue left to right at full saturation and mid lightness, opaque.
#[must_use]
pub fn hue_strip(w: u32, h: u32) -> ArtPixels {
    let row: Vec<u8> = (0..w)
        .flat_map(|x| {
            let hue = (f64::from(x) + 0.5) / f64::from(w.max(1)) * 360.0;
            let [r, g, b] = channels(hue, 1.0, 0.5);
            [b, g, r, 255]
        })
        .collect();
    let bgra = (0..h).flat_map(|_| row.iter().copied()).collect();
    art(HUE_STRIP_ART, w, h, bgra)
}

/// The linear value of every 8-bit channel, for a luminance without a power per pixel.
fn linear_table() -> [f64; 256] {
    std::array::from_fn(|i| {
        #[allow(clippy::cast_precision_loss)] // 0 to 255
        let c = i as f64 / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// The square of `hue` (rounded to a whole degree): saturation left to right, lightness from
/// white at the top to black at the bottom, opaque. A pixel below 3:1 on `backdrop`
/// ([`worst_contrast_lum`]) is blended 70% toward `#2B2824`.
#[must_use]
pub fn sl_square(hue: f64, w: u32, h: u32, backdrop: &Backdrop) -> ArtPixels {
    let degrees = f64::from(whole_degrees(hue));
    let table = linear_table();
    let mut bgra = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        let l = 1.0 - (f64::from(y) + 0.5) / f64::from(h.max(1));
        for x in 0..w {
            let s = (f64::from(x) + 0.5) / f64::from(w.max(1));
            let [r, g, b] = channels(degrees, s, l);
            let lum = 0.2126 * table[usize::from(r)]
                + 0.7152 * table[usize::from(g)]
                + 0.0722 * table[usize::from(b)];
            let [r, g, b] = if worst_contrast_lum(lum, backdrop) < BAR {
                greyed([r, g, b])
            } else {
                [r, g, b]
            };
            bgra.extend_from_slice(&[b, g, r, 255]);
        }
    }
    art(sl_art_id(degrees, backdrop), w, h, bgra)
}

fn greyed(c: [u8; 3]) -> [u8; 3] {
    let mut out = [0; 3];
    for ((o, v), grey) in out.iter_mut().zip(c).zip(GREY) {
        *o = byte((f64::from(v) * (1.0 - GREY_SHARE) + f64::from(grey) * GREY_SHARE) / 255.0);
    }
    out
}

#[cfg(test)]
mod tests;
