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
/// pictures.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemePaint {
    /// The pack drawn (the motion log line names it).
    pub drawn: ThemeId,
    /// The open island's colours.
    pub open: Palette,
    /// The collapsed pill's colours.
    pub collapsed: Palette,
    /// The material's pictures; `None` for a plain colour theme.
    pub material: Option<Arc<MaterialArt>>,
    /// Where the material's pictures land.
    pub placement: Arc<Placement>,
    /// The motion the pack opens with.
    pub signature: Signature,
    /// How the flow colour is drawn.
    pub flow_style: FlowStyle,
}

impl ThemePaint {
    /// A plain theme drawn as Gece: one palette for both faces, no material.
    #[must_use]
    pub fn plain(palette: Palette) -> Self {
        Self {
            drawn: ThemeId::gece(),
            open: palette,
            collapsed: palette,
            material: None,
            placement: Arc::default(),
            signature: Signature::Still,
            flow_style: FlowStyle::Fill,
        }
    }

    /// The pack `drawn`, the two palettes of a resolved theme and its pictures (`None` for a
    /// plain theme).
    #[must_use]
    pub fn new(
        drawn: ThemeId,
        open: Palette,
        collapsed: Palette,
        material: Option<Arc<MaterialArt>>,
    ) -> Self {
        Self {
            drawn,
            open,
            collapsed,
            material,
            placement: Arc::default(),
            signature: Signature::Still,
            flow_style: FlowStyle::Fill,
        }
    }

    /// This paint with the placement, signature and flow style of `pack`.
    #[must_use]
    pub fn with_pack(mut self, pack: &Pack) -> Self {
        self.placement = Arc::new(pack.placement.clone());
        self.signature = pack.signature;
        self.flow_style = pack.flow_style;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::ArtId;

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
        let paint = ThemePaint::new(
            halka.clone(),
            Palette::default(),
            Palette::setup(),
            Some(Arc::clone(&art)),
        );
        assert_eq!(paint.drawn, halka);
        assert!(Arc::ptr_eq(paint.material.as_ref().unwrap(), &art));
        assert_ne!(paint.open, paint.collapsed);
    }
}
