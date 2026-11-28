//! The pictures a material theme draws with and the paint the app sends to the render thread.
//!
//! Pure data: the app decodes the pack's PNGs once per scale and shares them by `Arc`; the
//! render thread turns them into bitmaps on its own device. The pixel format is that of
//! [`ArtPixels`]: premultiplied BGRA, `width * 4` bytes per row, the format the renderer already
//! uses for album art, so bitmap creation needs no conversion.

use crate::draw::ArtPixels;
use crate::theme::Palette;
use crate::theme::pack::{FlowStyle, Pack, Placement, Signature};
use crate::theme::registry::ThemeId;
use std::sync::Arc;

/// The decoded rasters of a material pack (spec `2026-11-26-theme-worlds-design.md`, section 4.1).
/// Each picture keeps its own pixel size.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialArt {
    /// The floor (opaque).
    pub floor: Arc<ArtPixels>,
    /// The strip that follows the bottom edge, when the pack has one.
    pub edge: Option<Arc<ArtPixels>>,
    /// The overlays, in the pack's `motion.overlays` order.
    pub overlays: Vec<Arc<ArtPixels>>,
    /// The file scale class the pictures were decoded from (1 for the 1x files, 2 for the 2x
    /// files): a picture's DIP size is its pixel size over this.
    pub scale_class: u32,
}

impl MaterialArt {
    /// A set of pictures with no edge strip, `scale_class` as for [`MaterialArt::scale_class`].
    #[must_use]
    pub fn without_edge(
        floor: Arc<ArtPixels>,
        overlays: Vec<Arc<ArtPixels>>,
        scale_class: u32,
    ) -> Self {
        Self {
            floor,
            edge: None,
            overlays,
            scale_class,
        }
    }

    /// The floor's DIP width: its 1x file's pixel width.
    #[must_use]
    pub fn floor_dip_width(&self) -> f64 {
        f64::from(self.floor.width) / f64::from(self.scale_class.max(1))
    }
}

/// What the render thread paints a theme with: the two palettes and, for a material theme, its
/// pictures and where they land.
///
/// The fields are private and only the constructors build one: a material paint always carries
/// the placement of its pack and has exactly one picture per placed overlay; a paint without a
/// material (`plain`, `colour`) has nothing to place, which is a valid state.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemePaint {
    drawn: ThemeId,
    open: Palette,
    collapsed: Palette,
    material: Option<Arc<MaterialArt>>,
    placement: Arc<Placement>,
    signature: Signature,
    flow_style: FlowStyle,
}

impl ThemePaint {
    /// A plain theme drawn as Gece: one palette for both faces, no material.
    #[must_use]
    pub fn plain(palette: Palette) -> Self {
        Self::colour(ThemeId::gece(), palette, palette)
    }

    /// A colour theme `drawn` with the two palettes of a resolved theme: no material, so
    /// nothing to place.
    #[must_use]
    pub fn colour(drawn: ThemeId, open: Palette, collapsed: Palette) -> Self {
        Self {
            drawn,
            open,
            collapsed,
            material: None,
            placement: Arc::default(),
            signature: Signature::Still,
            flow_style: FlowStyle::Fill,
        }
    }

    /// A material theme: the pack `drawn`, the two palettes of a resolved theme, its pictures
    /// and the placement, signature and flow style of `pack`.
    ///
    /// # Errors
    /// A message when `art` does not have exactly one overlay picture per overlay the pack
    /// places (the material is refused; the caller falls back to a plain paint).
    pub fn material(
        drawn: ThemeId,
        open: Palette,
        collapsed: Palette,
        art: Arc<MaterialArt>,
        pack: &Pack,
    ) -> Result<Self, String> {
        let (have, want) = (art.overlays.len(), pack.placement.overlays.len());
        if have != want {
            return Err(format!(
                "theme {}: {have} overlay pictures for {want} placed overlays",
                pack.id
            ));
        }
        Ok(Self {
            drawn,
            open,
            collapsed,
            material: Some(art),
            placement: Arc::new(pack.placement.clone()),
            signature: pack.signature,
            flow_style: pack.flow_style,
        })
    }

    /// The pack drawn (the motion log line names it).
    #[must_use]
    pub fn drawn(&self) -> &ThemeId {
        &self.drawn
    }

    /// The open island's colours.
    #[must_use]
    pub fn open(&self) -> Palette {
        self.open
    }

    /// The collapsed pill's colours.
    #[must_use]
    pub fn collapsed(&self) -> Palette {
        self.collapsed
    }

    /// The material's pictures; `None` for a colour theme.
    #[must_use]
    pub fn art(&self) -> Option<&Arc<MaterialArt>> {
        self.material.as_ref()
    }

    /// Where the material's pictures land.
    #[must_use]
    pub fn placement(&self) -> &Arc<Placement> {
        &self.placement
    }

    /// The motion the pack opens with.
    #[must_use]
    pub fn signature(&self) -> Signature {
        self.signature
    }

    /// How the flow colour is drawn.
    #[must_use]
    pub fn flow_style(&self) -> FlowStyle {
        self.flow_style
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::ArtId;
    use crate::theme::builtin::BUILTIN;
    use crate::theme::pack::parse_pack;

    fn pixels(id: u64) -> Arc<ArtPixels> {
        Arc::new(ArtPixels {
            id: ArtId(id),
            width: 1,
            height: 1,
            bgra: Arc::from([0u8, 0, 0, 255]),
        })
    }

    #[test]
    fn plain_paint_has_one_palette_and_no_material() {
        let paint = ThemePaint::plain(Palette::default());
        assert_eq!(paint.open, paint.collapsed);
        assert!(paint.material.is_none());
        assert_eq!(paint.drawn, ThemeId::gece());
    }

    #[test]
    fn material_paint_keeps_its_art() {
        let art = Arc::new(MaterialArt {
            floor: pixels(1),
            edge: None,
            overlays: vec![pixels(2), pixels(3), pixels(4), pixels(5)],
            scale_class: 1,
        });
        let halka = ThemeId::parse("halka").expect("id");
        let pack = parse_pack(BUILTIN[1].manifest).expect("halka parses");
        let paint = ThemePaint::material(
            halka.clone(),
            Palette::default(),
            Palette::setup(),
            Arc::clone(&art),
            &pack,
        )
        .expect("a matching set builds");
        assert_eq!(paint.drawn, halka);
        assert_eq!(
            *paint.placement, pack.placement,
            "placement is part of construction"
        );
        assert_eq!(paint.signature, Signature::Rings);
        assert!(Arc::ptr_eq(paint.material.as_ref().unwrap(), &art));
        assert_ne!(paint.open, paint.collapsed);
    }

    #[test]
    fn a_material_with_the_wrong_picture_count_is_refused() {
        let art = Arc::new(MaterialArt::without_edge(pixels(1), vec![pixels(2)], 1));
        let halka = ThemeId::parse("halka").expect("id");
        let pack = parse_pack(BUILTIN[1].manifest).expect("halka parses");
        let paint = ThemePaint::material(halka, Palette::default(), Palette::setup(), art, &pack);
        assert!(paint.is_err(), "one picture for four placed overlays");
    }
}
