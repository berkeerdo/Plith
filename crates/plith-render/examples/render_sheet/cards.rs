//! The theme card thumbnails of the render: what the app's `card_art` makes (each pack's whole
//! open floor in miniature, placed by its anchor, with the edge strip and the overlays of the
//! open rest on it), built from the same pixel helpers of `plith-core` with the decoder of
//! `plith-media`.

use plith_core::draw::ArtPixels;
use plith_core::material::MaterialLayers;
use plith_core::material::place::SOURCE_Y;
use plith_core::shapes::PAGES;
use plith_core::sheet::{CardPixels, card_art_id, card_gradient, card_px, cut_bottom_corners};
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::pack::{Edge, Floor, Pack, parse_pack};
use std::sync::Arc;

/// The thumbnails of every built-in pack at `scale`.
pub fn card_arts(scale: f64) -> Vec<Arc<ArtPixels>> {
    BUILTIN
        .iter()
        .filter_map(|pack| {
            let parsed = parse_pack(pack.manifest).ok()?;
            let mut art = match parsed.open.floor {
                Floor::Colour { top, high } => card_gradient(scale, top, high),
                Floor::Material { mean, .. } => material(pack, &parsed, scale)
                    .unwrap_or_else(|| card_gradient(scale, mean, mean)),
            };
            cut_bottom_corners(&mut art, scale);
            Some(Arc::new(ArtPixels {
                id: card_art_id(&parsed.id),
                width: art.width,
                height: art.height,
                bgra: art.bgra.into(),
            }))
        })
        .collect()
}

/// The file suffix and scale class of `scale`.
fn class(scale: f64) -> (&'static str, f64) {
    if scale >= 1.5 {
        ("2x", 2.0)
    } else {
        ("1x", 1.0)
    }
}

/// The open island of a material pack in miniature: its floor, then its edge and overlays.
fn material(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Option<CardPixels> {
    let mut card = floor(pack, parsed, scale)?;
    compose(&mut card, pack, parsed, scale);
    Some(card)
}

#[allow(clippy::cast_possible_truncation)] // a few hundred
fn round(v: f64) -> i64 {
    v.round() as i64
}

/// The index of `i` in a picture of `len` pixels repeated mirrored past both ends.
fn mirror(i: i64, len: i64) -> i64 {
    let m = i.rem_euclid(2 * len);
    if m < len { m } else { 2 * len - 1 - m }
}

/// The window the open island shows: the floor raster scaled to the card's pixels per DIP,
/// placed by its anchor on the source point of a `PAGES[0]` wide island, mirrored past its
/// edges and cropped to the card.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred px
fn floor(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Option<CardPixels> {
    let (width, height) = card_px(scale);
    let (suffix, class) = class(scale);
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

/// Lays the edge strip and the overlays shown in the open rest on `card`.
fn compose(card: &mut CardPixels, pack: &BuiltinPack, parsed: &Pack, scale: f64) {
    let (suffix, class) = class(scale);
    let k = f64::from(card.width) / PAGES[0].width;
    let load = |name: &str| picture(pack, &format!("{name}-{suffix}"), class, k);
    if parsed.placement.edge_height.is_some()
        && let Some(strip) = load("edge")
    {
        let x = (i64::from(card.width) - i64::from(strip.width)) / 2;
        let y = i64::from(card.height) - i64::from(strip.height);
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
        let place = (round(x), round(top * k));
        blend(card, &picture, place, state.alpha, false);
    }
}

/// The picture `file` (`class` pixels per DIP) scaled by `k` to the card, never enlarged.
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
/// `repeat` the picture repeats mirrored across the whole width.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few hundred px, 0..=255
fn blend(card: &mut CardPixels, src: &CardPixels, at: (i64, i64), alpha: f32, repeat: bool) {
    let (cw, ch) = (i64::from(card.width), i64::from(card.height));
    let sw = i64::from(src.width);
    let (from, to) = if repeat { (0, cw) } else { (at.0, at.0 + sw) };
    for y in at.1.max(0)..(at.1 + i64::from(src.height)).min(ch) {
        for x in from.max(0)..to.min(cw) {
            let s = ((y - at.1) * sw + mirror(x - at.0, sw)) as usize * 4;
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
