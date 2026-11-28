//! The thumbnails of the settings window's theme cards: each pack's whole open floor in miniature
//! (`docs/design/settings/r2/gorunum.md`, "Cards"), decoded once when the window opens.
//!
//! A material pack scales its floor raster (the 2x file from scale 1.5) to the thumbnail width and
//! crops the height from the top; a colour pack fills its two stops top to bottom. The island's
//! bottom corners are cut transparent, the top corners stay square. Decoding needs COM on the
//! calling thread (the UI thread has it).

use crate::app::material_art::two_x;
use plith_core::draw::ArtPixels;
use plith_core::sheet::{CardPixels, card_art_id, card_gradient, card_px, cut_bottom_corners};
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::pack::{Floor, Pack, parse_pack};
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
/// card's thumbnail width, cropped from the top, with the bottom corners cut transparent. A floor
/// raster that cannot be decoded gives the pack's flat mean colour.
#[must_use]
pub fn card_art(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Arc<ArtPixels> {
    let mut art = match parsed.open.floor {
        Floor::Colour { top, high } => card_gradient(scale, top, high),
        Floor::Material { mean, .. } => {
            material(pack, scale).unwrap_or_else(|| card_gradient(scale, mean, mean))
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

/// The floor raster of the pack scaled to the thumbnail width (Fant, by the decoder) and its top
/// rows; `None` when the raster is missing or does not decode.
fn material(pack: &BuiltinPack, scale: f64) -> Option<CardPixels> {
    let (width, height) = card_px(scale);
    let name = if two_x(scale) { "floor-2x" } else { "floor-1x" };
    let bytes = pack.files.iter().find(|(n, _)| *n == name)?.1;
    let art = plith_media::art::decode_image(bytes, width)?;
    // The island is wider than tall, so the width is the longest side the decoder fitted.
    let rows = height.min(art.height);
    let row_bytes = art.width as usize * 4;
    let bgra = art.bgra.get(..rows as usize * row_bytes)?.to_vec();
    Some(CardPixels {
        width: art.width,
        height: rows,
        bgra,
    })
}

#[cfg(test)]
mod tests;
