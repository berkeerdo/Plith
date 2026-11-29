//! The thumbnails of the settings window's theme cards: each pack's whole open floor in miniature
//! (`docs/design/settings/r2/gorunum.md`, "Cards"), decoded once when the window opens.
//!
//! A material pack shows the window its open island shows: the floor raster (the 2x file from
//! scale 1.5) placed by its anchor on a 620 DIP island, cropped to it and scaled to the thumbnail.
//! It then lays its edge strip and overlays on it at their `Placement`
//! with the alpha and offset of the signature's open rest (`MaterialLayers::open`): Halka rests
//! with its rings faded out, so its card stays the plain fabric, while the edge packs show their
//! edge. A colour pack fills its two stops top to bottom. The island's bottom corners are cut
//! transparent, the top corners stay square. Decoding needs COM on the calling thread (the UI
//! thread has it).

use crate::app::material_art::two_x;
use plith_core::draw::ArtPixels;
use plith_core::material::MaterialLayers;
use plith_core::material::place::SOURCE_Y;
use plith_core::shapes::PAGES;
use plith_core::sheet::{CardPixels, card_art_id, card_gradient, card_px, cut_bottom_corners};
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::pack::{Edge, Floor, Pack, parse_pack};
use std::sync::Arc;

/// The thumbnails of every built-in pack at `scale` (pixels per DIP). A pack that does not parse
/// has no card and no thumbnail.
#[must_use]
pub fn all_card_art(scale: f64) -> Vec<Arc<ArtPixels>> {
    BUILTIN
        .iter()
        .filter_map(|b| Some(card_art(b, &parse_pack(b.manifest).ok()?, scale)))
        .collect()
}

/// The thumbnail of `pack` (manifest `parsed`) at `scale`: the whole open floor scaled to the
/// card's thumbnail width, cropped from the top, with the edge strip and the overlays of the
/// open rest on it and the bottom corners cut transparent. A floor raster that cannot be decoded
/// gives the pack's flat mean colour.
#[must_use]
pub fn card_art(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Arc<ArtPixels> {
    let mut art = match parsed.open.floor {
        Floor::Colour { top, high } => card_gradient(scale, top, high),
        Floor::Material { mean, .. } => {
            material(pack, parsed, scale).unwrap_or_else(|| card_gradient(scale, mean, mean))
        }
    };
    cut_bottom_corners(&mut art, scale);
    Arc::new(ArtPixels {
        id: card_art_id(&parsed.id),
        width: art.width,
        height: art.height,
        bgra: art.bgra.into(),
    })
}

/// The open island of a material pack in miniature: its floor, then its edge and overlays.
fn material(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Option<CardPixels> {
    let mut card = floor(pack, parsed, scale)?;
    compose(&mut card, pack, parsed, scale);
    Some(card)
}

/// The window the open island shows at `floor_dx` 0 (Ruling B8): the floor raster scaled to the
/// card's pixels per DIP (Fant, by the decoder), placed by its anchor on the source point of a
/// `PAGES[0]` wide island, mirrored past its edges as the island draws it, and cropped to the
/// card; `None` when the raster is missing or does not decode.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred px
fn floor(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Option<CardPixels> {
    let (width, height) = card_px(scale);
    let (suffix, class) = if two_x(scale) {
        ("2x", 2.0)
    } else {
        ("1x", 1.0)
    };
    let k = f64::from(width) / PAGES[0].width;
    let src = picture(pack, &format!("floor-{suffix}"), class, k)?;
    let (ax, ay) = parsed.placement.anchor;
    let ox = round((PAGES[0].width / 2.0 - ax) * k);
    let oy = round((SOURCE_Y - ay) * k);
    let (sw, sh) = (i64::from(src.width), i64::from(src.height));
    let mut bgra = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..i64::from(height) {
        let row = mirror(y - oy, sh) * sw;
        for x in 0..i64::from(width) {
            let at = (row + mirror(x - ox, sw)) as usize * 4;
            bgra.extend_from_slice(&src.bgra[at..at + 4]);
        }
    }
    Some(CardPixels {
        width,
        height,
        bgra,
    })
}

/// The index of `i` in a picture of `len` pixels repeated mirrored past both ends.
fn mirror(i: i64, len: i64) -> i64 {
    let m = i.rem_euclid(2 * len);
    if m < len { m } else { 2 * len - 1 - m }
}

/// Lays the edge strip and the overlays shown in the open rest on `card`, scaled by the card's
/// width over the open island's. A picture that is missing or does not decode is left out.
fn compose(card: &mut CardPixels, pack: &BuiltinPack, parsed: &Pack, scale: f64) {
    let (suffix, class) = if two_x(scale) {
        ("2x", 2.0)
    } else {
        ("1x", 1.0)
    };
    let k = f64::from(card.width) / PAGES[0].width;
    let load = |name: &str| picture(pack, &format!("{name}-{suffix}"), class, k);
    if parsed.placement.edge_height.is_some()
        && let Some(strip) = load("edge")
    {
        // On the bottom edge, centred and mirrored across the width, as the island draws it.
        let (x, y) = (
            (i64::from(card.width) - i64::from(strip.width)) / 2,
            i64::from(card.height) - i64::from(strip.height),
        );
        blend(card, &strip, (x, y), 1.0, true);
    }
    let layers = MaterialLayers::open(parsed.signature);
    for (at, state) in parsed.placement.overlays.iter().zip(layers.overlays) {
        if state.alpha <= 0.0 {
            continue;
        }
        let Some(picture) = load(&at.name) else {
            continue;
        };
        let top = match at.from {
            Edge::Top => SOURCE_Y + at.y + state.dy,
            Edge::Bottom => f64::from(card.height) / k + at.y + state.dy,
        };
        let x = f64::from(card.width) / 2.0 + at.x * k;
        blend(
            card,
            &picture,
            (round(x), round(top * k)),
            state.alpha,
            false,
        );
    }
}

#[allow(clippy::cast_possible_truncation)] // a few hundred
fn round(v: f64) -> i64 {
    v.round() as i64
}

/// The picture `file` (`class` pixels per DIP) scaled by `k` to the card; `None` when it is
/// missing or does not decode. Never enlarged.
fn picture(pack: &BuiltinPack, file: &str, class: f64, k: f64) -> Option<CardPixels> {
    let bytes = pack.files.iter().find(|(n, _)| *n == file)?.1;
    let full = plith_media::art::decode_image(bytes, u32::MAX)?;
    let longest = full.width.max(full.height);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred
    let target = (f64::from(longest) / class * k).round().max(1.0) as u32;
    let art = if target < longest {
        plith_media::art::decode_image(bytes, target)?
    } else {
        full
    };
    Some(CardPixels {
        width: art.width,
        height: art.height,
        bgra: art.bgra.to_vec(),
    })
}

/// Composites `src` (premultiplied) over `card` with its top-left at `at` and `alpha`; with
/// `mirror` the picture repeats mirrored across the whole width instead of stopping at its ends.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred px, 0..=255
fn blend(card: &mut CardPixels, src: &CardPixels, at: (i64, i64), alpha: f32, mirror: bool) {
    let (cw, ch) = (i64::from(card.width), i64::from(card.height));
    let sw = i64::from(src.width);
    let (from, to) = if mirror { (0, cw) } else { (at.0, at.0 + sw) };
    for y in at.1.max(0)..(at.1 + i64::from(src.height)).min(ch) {
        for x in from.max(0)..to.min(cw) {
            let m = (x - at.0).rem_euclid(2 * sw);
            let sx = if m < sw { m } else { 2 * sw - 1 - m };
            let s = ((y - at.1) * sw + sx) as usize * 4;
            let d = (y * cw + x) as usize * 4;
            let sa = f32::from(src.bgra[s + 3]) / 255.0 * alpha;
            for c in 0..4 {
                let over =
                    f32::from(src.bgra[s + c]) * alpha + f32::from(card.bgra[d + c]) * (1.0 - sa);
                card.bgra[d + c] = over.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests;
