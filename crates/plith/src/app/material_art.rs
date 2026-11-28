//! Decoding a material pack's rasters once per scale, at the size that matches the display.
//!
//! The bytes are the pack's own embedded files (`BuiltinPack::files`); nothing is embedded
//! twice. Decoding runs on the UI thread, which owns COM, and only when the drawn theme has a
//! material.

use plith_core::draw::{ArtId, ArtPixels};
use plith_core::material::art::MaterialArt;
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::pack::{Pack, parse_pack};
use plith_core::theme::registry::ThemeId;
use std::sync::Arc;

/// From this many pixels per DIP on, the 2x files are used.
const TWO_X_FROM: f64 = 1.5;

/// Whether `scale` (pixels per DIP) draws from the 2x files.
#[must_use]
pub fn two_x(scale: f64) -> bool {
    scale >= TWO_X_FROM
}

/// The built-in pack with manifest id `id`.
#[must_use]
pub fn builtin_pack(id: &ThemeId) -> Option<&'static BuiltinPack> {
    BUILTIN
        .iter()
        .find(|b| parse_pack(b.manifest).is_ok_and(|p| p.id == id.as_str()))
}

/// The rasters of `pack` (id `id`, parsed as `parsed`) from the 1x or 2x files by `scale`: the
/// floor, the edge strip when the pack has an `edge.height`, and each of its overlays in
/// `motion.overlays` order. Each picture keeps its own pixel size. Needs COM on the calling
/// thread.
///
/// # Errors
/// `theme art: <pack id> <file>` for the first file that is missing or does not decode.
pub fn load(
    id: &str,
    pack: &BuiltinPack,
    parsed: &Pack,
    scale: f64,
) -> Result<Arc<MaterialArt>, String> {
    let (suffix, scale_class) = if two_x(scale) { ("2x", 2) } else { ("1x", 1) };
    let get = |base: &str| decode(id, pack, &format!("{base}-{suffix}"));
    let floor = get("floor")?;
    let edge = match parsed.placement.edge_height {
        Some(_) => Some(get("edge")?),
        None => None,
    };
    let overlays = parsed
        .overlays
        .iter()
        .map(|name| get(name))
        .collect::<Result<_, _>>()?;
    Ok(Arc::new(MaterialArt {
        floor,
        edge,
        overlays,
        scale_class,
    }))
}

/// One file at its own size (a longest-side cap of `u32::MAX` never scales).
fn decode(id: &str, pack: &BuiltinPack, file: &str) -> Result<Arc<ArtPixels>, String> {
    let fail = || format!("theme art: {id} {file}");
    let bytes = pack
        .files
        .iter()
        .find(|(name, _)| *name == file)
        .map(|(_, bytes)| *bytes)
        .ok_or_else(fail)?;
    let art = plith_media::art::decode_image(bytes, u32::MAX).ok_or_else(fail)?;
    Ok(Arc::new(ArtPixels {
        id: ArtId(art.id),
        width: art.width,
        height: art.height,
        bgra: art.bgra,
    }))
}

/// The decoded art of the drawn theme, kept while the theme and the scale class stay the same,
/// so a palette-only switch reuses the same `Arc`.
#[derive(Debug, Default)]
pub struct ArtCache {
    /// The pack id, the file scale class and the art.
    held: Option<(ThemeId, bool, Arc<MaterialArt>)>,
    /// The parsed manifest of the held pack.
    pack: Option<Arc<Pack>>,
}

impl ArtCache {
    /// The art of pack `drawn` at `scale`: the held one when it matches, else decoded now.
    ///
    /// # Errors
    /// The message of [`load`]; also when `drawn` is not a built-in pack with files.
    pub fn get(&mut self, drawn: &ThemeId, scale: f64) -> Result<Arc<MaterialArt>, String> {
        let class = two_x(scale);
        if let Some((id, held_class, art)) = &self.held
            && id == drawn
            && *held_class == class
        {
            return Ok(Arc::clone(art));
        }
        let pack = builtin_pack(drawn).ok_or_else(|| format!("theme art: {drawn:?} no pack"))?;
        let parsed = parse_pack(pack.manifest).map_err(|e| format!("theme art: {drawn:?} {e}"))?;
        let art = load(drawn.as_str(), pack, &parsed, scale)?;
        self.held = Some((drawn.clone(), class, Arc::clone(&art)));
        self.pack = Some(Arc::new(parsed));
        Ok(art)
    }

    /// The parsed manifest of the pack the last successful [`ArtCache::get`] decoded.
    #[must_use]
    pub fn pack(&self) -> Option<&Pack> {
        self.pack.as_deref()
    }
}

#[cfg(test)]
mod tests;
