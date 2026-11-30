//! The bottom edge strip and the bottom anchored overlays of a material (plan 3, part B): the
//! strip follows the island's bottom while it grows, a `bottom` overlay is placed from that
//! same edge. Both are measured from the island's current shape each frame; nothing is cached
//! by height.

use super::{bitmap, f, rect, snap};
use plith_core::draw::ArtPixels;
use plith_core::geometry::IslandShape;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_BRUSH_PROPERTIES1, D2D1_EXTEND_MODE_MIRROR, D2D1_INTERPOLATION_MODE_LINEAR,
    ID2D1BitmapBrush1, ID2D1DeviceContext,
};
use windows::core::Result;
use windows_numerics::Matrix3x2;

/// A brush over a raster that mirrors past its edges, so a picture narrower or shorter than the
/// area it fills still covers it.
pub(super) fn mirror_brush(
    ctx: &ID2D1DeviceContext,
    pixels: &ArtPixels,
    dpi: f32,
) -> Result<ID2D1BitmapBrush1> {
    let bitmap = bitmap(ctx, pixels, dpi)?;
    let props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
        extendModeX: D2D1_EXTEND_MODE_MIRROR,
        extendModeY: D2D1_EXTEND_MODE_MIRROR,
        interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
    };
    // SAFETY: the bitmap and `props` are live for the call.
    unsafe { ctx.CreateBitmapBrush(&bitmap, Some(&raw const props), None) }
}

/// The edge strip's device objects.
pub(super) struct EdgeStrip {
    brush: ID2D1BitmapBrush1,
    /// The raster's width in DIP.
    width: f64,
}

impl EdgeStrip {
    /// The strip of `pixels` (`scale_class` pixels per DIP) at `dpi`.
    pub(super) fn build(
        ctx: &ID2D1DeviceContext,
        pixels: &ArtPixels,
        scale_class: u32,
        dpi: f32,
    ) -> Result<Self> {
        Ok(Self {
            brush: mirror_brush(ctx, pixels, dpi)?,
            width: f64::from(pixels.width) / f64::from(scale_class.max(1)),
        })
    }

    /// Draws the strip, `height` DIP tall, on the island's bottom edge across its whole width:
    /// the raster is centred, shifted by the floor's slide `dx` and mirrored past its ends.
    pub(super) fn draw(
        &self,
        ctx: &ID2D1DeviceContext,
        shape: IslandShape,
        origin: (f64, f64),
        (height, dx): (f64, f64),
        scale: f64,
    ) {
        let top = origin.1 + shape.height - height;
        let left = strip_left(shape, origin, self.width, dx, scale);
        let place = Matrix3x2::translation(f(left), f(top));
        let area = rect(origin.0, top, shape.width, height);
        // SAFETY: plain state change and draw call inside the frame's BeginDraw/EndDraw on a
        // live brush; the transform and rect are live locals.
        unsafe {
            self.brush.SetTransform(&raw const place);
            ctx.FillRectangle(&raw const area, &self.brush);
        }
    }
}

/// The strip raster's left edge: `width` DIP centred on the island, moved by the floor's slide
/// `dx` (Şerit's feed carries its holes in with the tape; 0 for every other signature), snapped
/// to device pixels.
pub(super) fn strip_left(
    shape: IslandShape,
    origin: (f64, f64),
    width: f64,
    dx: f64,
    scale: f64,
) -> f64 {
    snap(origin.0 + (shape.width - width) / 2.0 + dx, scale)
}

/// The top-left of an overlay placed `at` from the island's bottom edge (`y` up is negative),
/// `x` from the island's centre, shifted down by `dy`. Only `x` is snapped: the height changes
/// every frame of a motion, and a snapped `y` would step instead of glide.
pub(super) fn bottom_origin(
    shape: IslandShape,
    origin: (f64, f64),
    at: (f64, f64),
    dy: f64,
    scale: f64,
) -> (f64, f64) {
    let x = snap(origin.0 + shape.width / 2.0 + at.0, scale);
    (x, origin.1 + shape.height + at.1 + dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bottom_overlay_follows_the_island_height() {
        let shape = |height| IslandShape {
            width: 300.0,
            height,
            radius: 24.0,
        };
        let at = |height, dy| bottom_origin(shape(height), (10.0, 4.0), (-2.0, -8.0), dy, 1.0);
        assert_eq!(at(120.0, 0.0), (158.0, 116.0));
        assert_eq!(at(200.0, 0.0), (158.0, 196.0));
        assert_eq!(at(120.0, -4.0), (158.0, 112.0));
    }

    #[test]
    fn the_strip_is_centred_and_slides_with_the_floor() {
        let shape = IslandShape {
            width: 620.0,
            height: 232.0,
            radius: 24.0,
        };
        let left = |dx, scale| strip_left(shape, (10.0, 4.0), 1240.0, dx, scale);
        let near = |got: f64, want: f64| assert!((got - want).abs() < 1e-9, "{got} != {want}");
        // At rest the 1240 wide raster is centred on the island.
        near(left(0.0, 1.0), -300.0);
        // At the feed's start the floor sits one island width to the left; the strip with it.
        near(left(-620.0, 1.0), -920.0);
        // Snapped to device pixels at scale 2.
        near(left(-0.3, 2.0), -300.5);
    }
}
