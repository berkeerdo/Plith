//! The theme card thumbnails of the render: what the app's `card_art` makes, built from the same
//! pixel helpers of `plith-core` with the decoder of `plith-media`.

use plith_core::draw::ArtPixels;
use plith_core::sheet::{CardPixels, card_art_id, card_gradient, card_px, cut_bottom_corners};
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::pack::{Floor, parse_pack};
use std::sync::Arc;

/// The thumbnails of every built-in pack at `scale`.
pub fn card_arts(scale: f64) -> Vec<Arc<ArtPixels>> {
    BUILTIN
        .iter()
        .filter_map(|pack| {
            let parsed = parse_pack(pack.manifest).ok()?;
            let mut art = match parsed.open.floor {
                Floor::Colour { top, high } => card_gradient(scale, top, high),
                Floor::Material { mean, .. } => {
                    floor(pack, scale).unwrap_or_else(|| card_gradient(scale, mean, mean))
                }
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

/// The floor raster scaled to the thumbnail width, its top rows.
fn floor(pack: &BuiltinPack, scale: f64) -> Option<CardPixels> {
    let (width, height) = card_px(scale);
    let name = if scale >= 1.5 { "floor-2x" } else { "floor-1x" };
    let bytes = pack.files.iter().find(|(n, _)| *n == name)?.1;
    let art = plith_media::art::decode_image(bytes, width)?;
    let rows = height.min(art.height);
    let bgra = art
        .bgra
        .get(..rows as usize * art.width as usize * 4)?
        .to_vec();
    Some(CardPixels {
        width: art.width,
        height: rows,
        bgra,
    })
}
