//! The punch flow style: with `flow.style=punch` every flow-ink fill, stroke, station, meter,
//! trace and seek is drawn as a row of round holes in the primary ink instead of a flow-colour
//! fill (a paper tape, not a lit line).
//!
//! A hole is 3 DIP across (the thickness plus 1 when the shape is thinner than 2), spaced 5 DIP
//! apart along the long axis; a station is one 6 DIP hole. No row allocates: the holes are
//! iterators, and the live nodes draw them every frame.

use crate::list::{ListKit, floor_at};
use crate::paint::f;
use plith_core::draw::{Ink, Node, Rect, StationMark};
use plith_core::material::art::ThemePaint;
use plith_core::theme::Palette;
use plith_core::theme::pack::FlowStyle;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext;
use windows_numerics::Vector2;

#[cfg(test)]
mod tests;

/// The distance between two hole centres along a row, in DIP.
pub(crate) const PITCH: f64 = 5.0;
/// The widest hole's diameter, in DIP.
const MAX_HOLE: f64 = 3.0;
/// The diameter of a station's one hole, in DIP.
const STATION_HOLE: f64 = 6.0;
/// The diameter of the open centre of a hollow station, in DIP.
const OPEN_CENTRE: f64 = 2.0;

/// One hole: centre x, centre y, radius.
pub(crate) type Hole = (f64, f64, f64);

/// Whether `paint` draws its flow as punched holes.
pub(crate) fn is_punch(paint: &ThemePaint) -> bool {
    paint.flow_style() == FlowStyle::Punch
}

/// A hole's diameter on a shape `thickness` thick: 3 DIP, or the thickness plus 1 when that is
/// less.
fn diameter(thickness: f64) -> f64 {
    (thickness.max(0.0) + 1.0).min(MAX_HOLE)
}

/// The holes of a row `long` long and `thickness` thick, centred on `centre` and running along
/// `dir` (a unit vector): as many whole holes at `pitch` as fit, the row centred in `long`.
// Allowed: the hole count is a small non-negative whole number.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn row(
    centre: (f64, f64),
    dir: (f64, f64),
    (long, thickness): (f64, f64),
    pitch: f64,
) -> impl Iterator<Item = Hole> {
    let d = diameter(thickness);
    let fits = long.is_finite() && thickness.is_finite() && pitch > 0.0 && long >= d;
    let n = if fits {
        ((long - d) / pitch).floor() as usize + 1
    } else {
        0
    };
    let half_span = n.saturating_sub(1) as f64 * pitch / 2.0;
    let first = (centre.0 - dir.0 * half_span, centre.1 - dir.1 * half_span);
    (0..n).map(move |i| {
        let t = i as f64 * pitch;
        (first.0 + dir.0 * t, first.1 + dir.1 * t, d / 2.0)
    })
}

/// The holes of `rect` along its long axis (the width when it is at least the height): centred
/// on the short axis, `pitch` apart, the row centred in the long axis.
pub(crate) fn holes_along(rect: Rect, pitch: f64) -> impl Iterator<Item = Hole> {
    let centre = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    if rect.w >= rect.h {
        row(centre, (1.0, 0.0), (rect.w, rect.h), pitch)
    } else {
        row(centre, (0.0, 1.0), (rect.h, rect.w), pitch)
    }
}

/// The holes along the segment `a` to `b` of a line `width` thick, `pitch` apart, centred on
/// the segment.
pub(crate) fn holes_between(
    a: (f64, f64),
    b: (f64, f64),
    width: f64,
    pitch: f64,
) -> impl Iterator<Item = Hole> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    let dir = if len > 0.0 {
        (dx / len, dy / len)
    } else {
        (1.0, 0.0)
    };
    row(
        (f64::midpoint(a.0, b.0), f64::midpoint(a.1, b.1)),
        dir,
        (len, width),
        pitch,
    )
}

/// The one hole of a station at `(x, y)`.
pub(crate) fn station_hole(x: f64, y: f64) -> Hole {
    (x, y, STATION_HOLE / 2.0)
}

/// Fills `holes` with `rgba` at the kit's alpha, inside an open `BeginDraw`.
pub(crate) fn draw(
    ctx: &ID2D1DeviceContext,
    kit: &ListKit,
    holes: impl Iterator<Item = Hole>,
    rgba: [f32; 4],
) {
    kit.set_ink(rgba);
    for (x, y, r) in holes {
        let ellipse = D2D1_ELLIPSE {
            point: Vector2 { X: f(x), Y: f(y) },
            radiusX: f(r),
            radiusY: f(r),
        };
        // SAFETY: a draw call inside a BeginDraw/EndDraw on a live context.
        unsafe { ctx.FillEllipse(&raw const ellipse, &kit.brush) };
    }
}

/// Draws `node` as holes when the kit punches and the node is a flow-ink fill, stroke or
/// station; false (nothing drawn) otherwise. A dashed stroke punches in the muted ink; a hollow
/// station is a ring (its 2 DIP centre in the floor colour at its height, `height` the list's).
pub(crate) fn draw_node(
    ctx: &ID2D1DeviceContext,
    kit: &ListKit,
    node: &Node,
    (palette, height): (&Palette, f64),
) -> bool {
    if !kit.punch {
        return false;
    }
    let rgba = palette.ink;
    match node {
        Node::Fill {
            rect,
            ink: Ink::Flow,
            ..
        } => draw(ctx, kit, holes_along(*rect, PITCH), rgba),
        Node::Stroke {
            points,
            width,
            ink: Ink::Flow,
            dashed,
        } => {
            let rgba = if *dashed { palette.muted } else { rgba };
            for pair in points.windows(2) {
                let holes = holes_between(pair[0], pair[1], *width, PITCH);
                draw(ctx, kit, holes, rgba);
            }
        }
        Node::Station {
            x,
            y,
            mark,
            ink: Ink::Flow,
        } => {
            draw(ctx, kit, std::iter::once(station_hole(*x, *y)), rgba);
            if *mark == StationMark::Hollow {
                let floor = floor_at(palette, *y / height);
                let open = (*x, *y, OPEN_CENTRE / 2.0);
                draw(ctx, kit, std::iter::once(open), floor);
            }
        }
        _ => return false,
    }
    true
}
