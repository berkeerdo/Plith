//! The material floor (spec `2026-11-26-halka-island-design.md`, sections 3 and 5): the fabric
//! revealed in a circle from the source centre, then the ripple rings and the source disc while
//! a motion runs. Drawn inside the shape's clip, over the collapsed pill, which the painter
//! draws as the island's own gradient.
//!
//! The bitmaps are made once per art (`set` with a new `Arc`) on the first frame that needs
//! them; a frame only moves the fabric brush and issues draw calls.

use super::{f, push_clip, snap};
use plith_core::draw::ArtPixels;
use plith_core::geometry::IslandShape;
use plith_core::material::art::{MaterialArt, ThemePaint};
use plith_core::material::place::{reveal_radius, source_point};
use plith_core::material::{MaterialLayers, Reveal};
use plith_core::theme::pack::{Edge, OverlayAt, Placement, Signature};
use std::sync::Arc;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_BRUSH_PROPERTIES1, D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_MIRROR, D2D1_INTERPOLATION_MODE_LINEAR, ID2D1Bitmap1, ID2D1BitmapBrush1,
    ID2D1DeviceContext,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::core::{Error, Result};
use windows_numerics::{Matrix3x2, Vector2};

/// The device objects of one art set.
struct Bitmaps {
    floor: ID2D1BitmapBrush1,
    /// In `motion.overlays` order.
    overlays: Vec<ID2D1Bitmap1>,
}

/// The current material and its bitmaps, made lazily on the render thread.
#[derive(Default)]
pub(super) struct Material {
    art: Option<Arc<MaterialArt>>,
    placement: Arc<Placement>,
    signature: Signature,
    bitmaps: Option<Bitmaps>,
    builds: u64,
}

/// A device bitmap of `pixels` at `dpi` (so its DIP size is the art's, whatever the file scale).
fn bitmap(ctx: &ID2D1DeviceContext, pixels: &ArtPixels, dpi: f32) -> Result<ID2D1Bitmap1> {
    let pitch = pixels.width.saturating_mul(4);
    let needed = u64::from(pitch) * u64::from(pixels.height);
    if pixels.width == 0 || pixels.height == 0 || (pixels.bgra.len() as u64) < needed {
        return Err(Error::from(E_INVALIDARG));
    }
    let props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: dpi,
        dpiY: dpi,
        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
        colorContext: std::mem::ManuallyDrop::new(None),
    };
    let size = D2D_SIZE_U {
        width: pixels.width,
        height: pixels.height,
    };
    // SAFETY: the buffer holds at least `pitch * height` bytes (checked above) and outlives the
    // call, which copies it; `props` is live.
    unsafe {
        ctx.CreateBitmap(
            size,
            Some(pixels.bgra.as_ptr().cast()),
            pitch,
            &raw const props,
        )
    }
}

fn build(ctx: &ID2D1DeviceContext, art: &MaterialArt) -> Result<Bitmaps> {
    // Every file of a set shares one scale class: the floor's width over its DIP width (its 1x
    // file's pixel width).
    let dpi = f(96.0 * f64::from(art.floor.width) / art.floor_dip_width());
    let floor = bitmap(ctx, &art.floor, dpi)?;
    let props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
        extendModeX: D2D1_EXTEND_MODE_MIRROR,
        extendModeY: D2D1_EXTEND_MODE_MIRROR,
        interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
    };
    // SAFETY: the bitmap and `props` are live for the call.
    let floor = unsafe { ctx.CreateBitmapBrush(&floor, Some(&raw const props), None)? };
    let overlays = art
        .overlays
        .iter()
        .map(|pixels| bitmap(ctx, pixels, dpi))
        .collect::<Result<_>>()?;
    Ok(Bitmaps { floor, overlays })
}

fn rect(left: f64, top: f64, width: f64, height: f64) -> D2D_RECT_F {
    D2D_RECT_F {
        left: f(left),
        top: f(top),
        right: f(left + width),
        bottom: f(top + height),
    }
}

/// Draws `bitmap` (or its `src` part) into `dest` at `opacity`.
fn blit(
    ctx: &ID2D1DeviceContext,
    bitmap: &ID2D1Bitmap1,
    dest: D2D_RECT_F,
    src: Option<D2D_RECT_F>,
    opacity: f32,
) {
    let src = src.as_ref().map(std::ptr::from_ref);
    // SAFETY: a draw call inside the frame's BeginDraw/EndDraw on a live bitmap; the rects
    // are live locals.
    unsafe {
        ctx.DrawBitmap(
            bitmap,
            Some(&raw const dest),
            opacity,
            D2D1_INTERPOLATION_MODE_LINEAR,
            src,
            None,
        );
    }
}

/// The floor brush's top-left: the source centre minus the floor's anchor, snapped to device
/// pixels.
fn fabric_origin((sx, sy): (f64, f64), anchor: (f64, f64), scale: f64) -> (f64, f64) {
    (snap(sx - anchor.0, scale), snap(sy - anchor.1, scale))
}

/// An overlay's offset from the source centre; `None` for one measured from the bottom edge,
/// which no pack uses until the edge strip is drawn (plan 3, task B2).
fn top_at(overlay: &OverlayAt) -> Option<(f64, f64)> {
    (overlay.from == Edge::Top).then_some((overlay.x, overlay.y))
}

/// An overlay's top-left, `at` from the source centre, measured from the snapped fabric origin
/// and not snapped again: the overlays then resample with the fabric's own phase at any scale
/// (a separate snap moves them up to half a device pixel against the weave at 1.25 or 1.75).
fn overlay_origin(
    source: (f64, f64),
    anchor: (f64, f64),
    at: (f64, f64),
    scale: f64,
) -> (f64, f64) {
    let (fx, fy) = fabric_origin(source, anchor, scale);
    (fx + anchor.0 + at.0, fy + anchor.1 + at.1)
}

/// An overlay (a ring or the disc) at `at` from the source centre.
fn overlay(
    ctx: &ID2D1DeviceContext,
    bitmap: &ID2D1Bitmap1,
    (source, anchor): ((f64, f64), (f64, f64)),
    at: (f64, f64),
    opacity: f32,
    scale: f64,
) {
    if opacity <= 0.0 {
        return;
    }
    // SAFETY: plain getter on a live bitmap.
    let size = unsafe { bitmap.GetSize() };
    let (left, top) = overlay_origin(source, anchor, at, scale);
    let dest = rect(left, top, f64::from(size.width), f64::from(size.height));
    blit(ctx, bitmap, dest, None, opacity);
}

impl Material {
    /// Takes the theme's art, placement and signature; a different art `Arc` (or none) drops
    /// the bitmaps of the old one.
    pub(super) fn set(&mut self, paint: ThemePaint) {
        let ThemePaint {
            material: art,
            placement,
            signature,
            ..
        } = paint;
        self.placement = placement;
        self.signature = signature;
        let same = match (&self.art, &art) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.bitmaps = None;
        }
        self.art = art;
    }

    /// Whether the theme has a material.
    pub(super) fn is_set(&self) -> bool {
        self.art.is_some()
    }

    /// How many bitmap sets were built.
    pub(super) fn builds(&self) -> u64 {
        self.builds
    }

    /// Makes the bitmaps of the current art if they are missing.
    ///
    /// # Errors
    /// Returns the failing bitmap or brush creation.
    pub(super) fn ready(&mut self, ctx: &ID2D1DeviceContext) -> Result<()> {
        if let (Some(art), None) = (&self.art, &self.bitmaps) {
            self.bitmaps = Some(build(ctx, art)?);
            self.builds += 1;
        }
        Ok(())
    }

    /// Draws the floor of `shape` at `origin` with `layers`, bottom to top: fabric reveal,
    /// rings, disc (the pill is the island's own gradient, drawn by the painter before this).
    /// Inside the frame's `BeginDraw` and the shape's clip; nothing before `ready`.
    pub(super) fn draw(
        &self,
        ctx: &ID2D1DeviceContext,
        shape: IslandShape,
        origin: (f64, f64),
        layers: &MaterialLayers,
        scale: f64,
    ) {
        let Some(b) = &self.bitmaps else {
            return;
        };
        let source = source_point(shape, origin);
        let anchor = self.placement.anchor;
        let reveal = layers.reveal.fraction();
        if reveal > 0.0 {
            draw_fabric(ctx, &b.floor, shape, origin, (anchor, reveal), scale);
        }
        // Overlay `i` is the `i`th of the pack's `motion.overlays`: its raster, its place and
        // this frame's alpha and offset pair up by that order. The edge strip, the bottom
        // anchored overlays and `floor_dx` are drawn from plan 3, task B3.
        let items: Vec<_> = (b.overlays.iter().zip(&self.placement.overlays))
            .zip(layers.overlays)
            .enumerate()
            .filter_map(|(i, ((bitmap, at), state))| {
                let (x, y) = top_at(at)?;
                Some((i, bitmap, (x, y + state.dy), state.alpha))
            })
            .collect();
        // Overlays pressed into the fabric are clipped to its circle under a partial reveal
        // (their rasters carry fabric, which must not show on the black base); Halka's last
        // overlay, the source disc, floats over it unclipped. Without the clip's geometry the
        // clipped ones are left out for the frame.
        let pressed = |i: usize| i < clipped(self.signature, self.placement.overlays.len());
        let partial = !matches!(layers.reveal, Reveal::Full);
        let shown = items
            .iter()
            .any(|(i, _, _, alpha)| pressed(*i) && *alpha > 0.0)
            && (!partial || push_reveal(ctx, shape, source, reveal));
        if shown {
            for (_, bitmap, at, alpha) in items.iter().filter(|item| pressed(item.0)) {
                overlay(ctx, bitmap, (source, anchor), *at, *alpha, scale);
            }
            if partial {
                // SAFETY: pairs the PushLayer of `push_reveal`, inside the frame's BeginDraw.
                unsafe { ctx.PopLayer() };
            }
        }
        for (_, bitmap, at, alpha) in items.iter().filter(|item| !pressed(item.0)) {
            overlay(ctx, bitmap, (source, anchor), *at, *alpha, scale);
        }
    }
}

/// How many leading overlays (of `count`) are pressed into the fabric and so clipped to the
/// reveal circle: all of them, except Halka's last one (the source disc).
fn clipped(signature: Signature, count: usize) -> usize {
    match signature {
        Signature::Rings | Signature::Still => count.saturating_sub(1),
        _ => count,
    }
}

/// Pushes a layer clipped to the reveal circle of `shape` at `reveal`; false (and nothing
/// pushed) when the circle's geometry cannot be made.
fn push_reveal(
    ctx: &ID2D1DeviceContext,
    shape: IslandShape,
    (sx, sy): (f64, f64),
    reveal: f64,
) -> bool {
    let r = f(reveal_radius(shape, reveal));
    let circle = D2D1_ELLIPSE {
        point: Vector2 { X: f(sx), Y: f(sy) },
        radiusX: r,
        radiusY: r,
    };
    // SAFETY: plain factory calls on the live context; `circle` is a live local.
    let geometry = unsafe {
        ctx.GetFactory()
            .and_then(|factory| factory.CreateEllipseGeometry(&raw const circle))
    };
    match geometry {
        Ok(geometry) => {
            push_clip(ctx, geometry.into());
            true
        }
        Err(_) => false,
    }
}

/// The fabric over the reveal circle (the whole shape at a full reveal), anchored so its
/// source centre lands on the island's, mirrored past its edges.
fn draw_fabric(
    ctx: &ID2D1DeviceContext,
    fabric: &ID2D1BitmapBrush1,
    shape: IslandShape,
    origin: (f64, f64),
    (anchor, reveal): ((f64, f64), f64),
    scale: f64,
) {
    let (sx, sy) = source_point(shape, origin);
    let (fx, fy) = fabric_origin((sx, sy), anchor, scale);
    let shift = Matrix3x2::translation(f(fx), f(fy));
    // SAFETY: plain state change and draw calls inside the frame's BeginDraw/EndDraw on a live
    // brush; the transform and shapes are live locals.
    unsafe {
        fabric.SetTransform(&raw const shift);
        if reveal >= 1.0 {
            let whole = rect(origin.0, origin.1, shape.width, shape.height);
            ctx.FillRectangle(&raw const whole, fabric);
        } else {
            let r = f(reveal_radius(shape, reveal));
            let circle = D2D1_ELLIPSE {
                point: Vector2 { X: f(sx), Y: f(sy) },
                radiusX: r,
                radiusY: r,
            };
            ctx.FillEllipse(&raw const circle, fabric);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plith_core::theme::builtin::BUILTIN;
    use plith_core::theme::pack::parse_pack;

    #[test]
    fn overlays_sit_on_the_fabric_grid_at_any_scale() {
        let placement = parse_pack(BUILTIN[1].manifest)
            .expect("halka parses")
            .placement;
        let anchor = placement.anchor;
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            for source in [(310.0, 33.0), (310.3, 33.4), (311.7, 34.9)] {
                let fabric = fabric_origin(source, anchor, scale);
                for at in placement.overlays.iter().filter_map(top_at) {
                    let o = overlay_origin(source, anchor, at, scale);
                    let want = (anchor.0 + at.0, anchor.1 + at.1);
                    let got = (o.0 - fabric.0, o.1 - fabric.1);
                    assert!(
                        (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9,
                        "scale {scale}, source {source:?}, at {at:?}: {got:?} vs {want:?}"
                    );
                }
            }
        }
    }
}
