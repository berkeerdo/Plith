//! The material floor (spec `2026-11-26-halka-island-design.md`, sections 3 and 5): the fabric
//! revealed in a circle from the source centre, then the ripple rings and the source disc while
//! a motion runs. Drawn inside the shape's clip, over the collapsed pill, which the painter
//! draws as the island's own gradient.
//!
//! The bitmaps are made once per art (`set` with a new `Arc`) on the first frame that needs
//! them; a frame only moves the fabric brush and issues draw calls.

mod edge;

use super::{f, push_clip, snap};
use edge::{EdgeStrip, mirror_brush};
use plith_core::draw::ArtPixels;
use plith_core::geometry::IslandShape;
use plith_core::material::art::{MaterialArt, ThemePaint};
use plith_core::material::place::{clips_to_reveal, reveal_radius, source_point};
use plith_core::material::{MAX_OVERLAYS, MaterialLayers, Reveal};
use plith_core::theme::pack::{Edge, OverlayAt, Placement, Signature};
use std::sync::Arc;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1, D2D1_ELLIPSE,
    D2D1_INTERPOLATION_MODE_LINEAR, ID2D1Bitmap1, ID2D1BitmapBrush1, ID2D1DeviceContext,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::core::{Error, Result};
use windows_numerics::{Matrix3x2, Vector2};

/// The device objects of one art set.
struct Bitmaps {
    floor: ID2D1BitmapBrush1,
    /// The strip on the island's bottom edge, when the pack has one.
    edge: Option<EdgeStrip>,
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
    let floor = mirror_brush(ctx, &art.floor, dpi)?;
    let edge = art
        .edge
        .as_ref()
        .map(|pixels| EdgeStrip::build(ctx, pixels, art.scale_class, dpi))
        .transpose()?;
    let overlays = art
        .overlays
        .iter()
        .map(|pixels| bitmap(ctx, pixels, dpi))
        .collect::<Result<_>>()?;
    Ok(Bitmaps {
        floor,
        edge,
        overlays,
    })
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

/// An overlay's offset from the source centre; `None` for one measured from the bottom edge.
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

/// The geometry one frame's overlays are placed with.
struct Frame {
    shape: IslandShape,
    origin: (f64, f64),
    source: (f64, f64),
    anchor: (f64, f64),
    scale: f64,
}

impl Frame {
    /// The top-left of the overlay placed `at`, `dy` DIP lower: from the source centre for a
    /// `top` overlay, from the island's current bottom edge for a `bottom` one.
    fn overlay_at(&self, at: &OverlayAt, dy: f64) -> (f64, f64) {
        match top_at(at) {
            Some((x, y)) => overlay_origin(self.source, self.anchor, (x, y + dy), self.scale),
            None => edge::bottom_origin(self.shape, self.origin, (at.x, at.y), dy, self.scale),
        }
    }
}

/// An overlay (a ring, the disc, a band or a wire) with its top-left at `left_top`.
fn overlay(ctx: &ID2D1DeviceContext, bitmap: &ID2D1Bitmap1, left_top: (f64, f64), opacity: f32) {
    if opacity <= 0.0 {
        return;
    }
    // SAFETY: plain getter on a live bitmap.
    let size = unsafe { bitmap.GetSize() };
    let dest = rect(
        left_top.0,
        left_top.1,
        f64::from(size.width),
        f64::from(size.height),
    );
    blit(ctx, bitmap, dest, None, opacity);
}

impl Material {
    /// Takes the theme's art, placement and signature; a different art `Arc` (or none) drops
    /// the bitmaps of the old one.
    pub(super) fn set(&mut self, paint: &ThemePaint) {
        let art = paint.art().cloned();
        self.placement = Arc::clone(paint.placement());
        self.signature = paint.signature();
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

    /// No material: the art and its bitmaps go.
    pub(super) fn clear(&mut self) {
        self.art = None;
        self.bitmaps = None;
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

    /// Draws the floor of `shape` at `origin` with `layers`, bottom to top: the floor at its
    /// offset (a fabric reveal), the edge strip, then the overlays at their places (the pill is
    /// the island's own gradient, drawn by the painter before this). Inside the frame's
    /// `BeginDraw` and the shape's clip; nothing before `ready`.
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
        let dx = layers.floor_dx * shape.width;
        if reveal > 0.0 {
            draw_fabric(ctx, &b.floor, shape, origin, (anchor, reveal, dx), scale);
        }
        let frame = Frame {
            shape,
            origin,
            source,
            anchor,
            scale,
        };
        // Overlay `i` is the `i`th of the pack's `motion.overlays`: its raster, its place and
        // this frame's alpha and offset pair up by that order.
        // No allocation per frame: the passes below walk the indices.
        let count = (self.placement.overlays.len())
            .min(b.overlays.len())
            .min(MAX_OVERLAYS);
        let clipped = |i: usize| clips_to_reveal(self.signature, i, count);
        let draw_one = |i: usize| {
            let (at, state) = (&self.placement.overlays[i], layers.overlays[i]);
            overlay(
                ctx,
                &b.overlays[i],
                frame.overlay_at(at, state.dy),
                state.alpha,
            );
        };
        let strip = self.placement.edge_height.zip(b.edge.as_ref());
        // The edge and the overlays pressed into the fabric are clipped to its circle under a
        // partial reveal (their rasters carry fabric, which must not show on the black base);
        // Halka's last overlay, the source disc, floats over it unclipped. Without the clip's
        // geometry the clipped ones are left out for the frame. With no fabric revealed (a
        // collapsed pill) they cannot show, so no clip layer is pushed for them at all.
        let partial = !matches!(layers.reveal, Reveal::Full);
        let shown = reveal > 0.0
            && (strip.is_some()
                || (0..count).any(|i| clipped(i) && layers.overlays[i].alpha > 0.0));
        if shown && (!partial || push_reveal(ctx, shape, source, reveal)) {
            if let Some((height, strip)) = strip {
                strip.draw(ctx, shape, origin, (height, dx), scale);
            }
            (0..count).filter(|&i| clipped(i)).for_each(draw_one);
            if partial {
                // SAFETY: pairs the PushLayer of `push_reveal`, inside the frame's BeginDraw.
                unsafe { ctx.PopLayer() };
            }
        }
        (0..count).filter(|&i| !clipped(i)).for_each(draw_one);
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
/// source centre lands on the island's (`dx` DIP to the side: the feed's slide), mirrored past
/// its edges.
fn draw_fabric(
    ctx: &ID2D1DeviceContext,
    fabric: &ID2D1BitmapBrush1,
    shape: IslandShape,
    origin: (f64, f64),
    (anchor, reveal, dx): ((f64, f64), f64, f64),
    scale: f64,
) {
    let (sx, sy) = source_point(shape, origin);
    let (fx, fy) = fabric_origin((sx + dx, sy), anchor, scale);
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
