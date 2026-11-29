//! The window lost activation (Alt+Tab, a click in another window): an open overlay closes the
//! way Escape closes it, the language list with no change and the colour field with its old
//! pick put back. With no overlay open nothing happens: Escape alone would close the window.

use super::{Step, act, close_list, release};
use plith_core::sheet::{KeyOutcome, SheetFacts, SheetKey, SheetView, on_key};

/// The steps for the loss of activation. Only one overlay is ever open (ruling 1).
pub(super) fn route(facts: &SheetFacts, view: &mut SheetView) -> Vec<Step> {
    let mut steps = release(view);
    if !steps.is_empty() {
        steps.push(Step::Redraw);
        return steps;
    }
    if view.open_list.is_some() {
        close_list(view);
        return vec![Step::Redraw];
    }
    if view.colour_field.is_none() {
        return Vec::new();
    }
    match on_key(facts, view, SheetKey::Escape) {
        KeyOutcome::Act(action) => {
            let mut steps = Vec::new();
            act(facts, view, action, &mut steps);
            steps
        }
        _ => vec![Step::Redraw],
    }
}
