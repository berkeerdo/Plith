//! The custom colour field's side of the window: its pointer events as steps, and the delivery of
//! its art to the render thread.
//!
//! The strip never changes; the square is made again only when the hue (to the whole degree) or
//! the backdrop it is greyed against changes, or when the window's scale does.

use super::Step;
use plith_core::draw::ArtId;
use plith_core::sheet::{
    SheetFacts, SheetTarget, SheetView, dragging, field_art_spec, pointer_down, pointer_move,
    pointer_up, square_art, strip_art,
};
use plith_render::sheet::SheetRender;

/// What the render thread was last given: the square's art id and the scale it was made at.
pub(super) type Delivered = Option<(ArtId, u64)>;

/// The left button went down: a press on the square or the strip starts a drag and applies.
pub(super) fn down(
    facts: &SheetFacts,
    view: &mut SheetView,
    targets: &[SheetTarget],
    at: (f64, f64),
) -> Vec<Step> {
    pointer_down(facts, view, targets, at)
        .map(Step::Change)
        .into_iter()
        .collect()
}

/// The pointer moved: the live change while a drag is on.
pub(super) fn moved(
    facts: &SheetFacts,
    view: &mut SheetView,
    targets: &[SheetTarget],
    at: (f64, f64),
) -> Vec<Step> {
    pointer_move(facts, view, targets, at)
        .map(Step::Change)
        .into_iter()
        .collect()
}

/// Whether a click is the release of a drag: it is not a click on what is under the pointer.
pub(super) fn is_drag_release(view: &SheetView) -> bool {
    dragging(view)
}

/// The release ends the drag; the view changed, so the window redraws.
pub(super) fn released(view: &mut SheetView) -> Vec<Step> {
    if pointer_up(view) {
        vec![Step::Redraw]
    } else {
        Vec::new()
    }
}

/// Gives the render thread the open field's art when it is not there yet: the strip with every
/// square (the renderer keeps the newest few), the square for the hue and backdrop now.
pub(super) fn deliver(
    render: &SheetRender,
    delivered: &mut Delivered,
    facts: &SheetFacts,
    view: &SheetView,
    scale: f64,
) {
    let Some(spec) = field_art_spec(facts, view) else {
        return;
    };
    let key = (spec.key(), scale.to_bits());
    if *delivered == Some(key) {
        return;
    }
    render.set_art(vec![strip_art(scale), square_art(&spec, scale)]);
    *delivered = Some(key);
}
