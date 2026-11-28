//! The custom colour field through the app's input routing: the pointer events become steps, no
//! real pointer is involved.

use super::*;
use plith_core::sheet::{ColourKind, FieldPart};
use plith_core::theme::colour::Rgb;
use plith_core::theme::registry::{AccentPick, ThemeId};

fn look() -> SheetView {
    SheetView {
        section: Section::Look,
        ..SheetView::default()
    }
}

pub(super) fn target(targets: &[SheetTarget], action: &SheetAction) -> SheetTarget {
    targets
        .iter()
        .find(|t| &t.action == action)
        .unwrap()
        .clone()
}

/// A view with the Vurgu field open, reached by clicking ÖZEL.
pub(super) fn opened(facts: &SheetFacts) -> (SheetView, Vec<SheetTarget>) {
    let mut view = look();
    let targets = sheet_build(facts, &view).1;
    let word = target(&targets, &SheetAction::OpenField(ColourKind::Accent));
    let steps = route(click(&word), facts, &mut view, &targets);
    assert_eq!(steps, vec![Step::Redraw]);
    assert_eq!(view.colour_field.as_ref().unwrap().kind, ColourKind::Accent);
    let targets = sheet_build(facts, &view).1;
    (view, targets)
}

fn accent(step: &Step) -> Rgb {
    match step {
        Step::Change(SettingChange::Accent(_, Some(AccentPick::Colour(c)))) => *c,
        other => panic!("not a live accent: {other:?}"),
    }
}

fn changes(steps: &[Step]) -> Vec<&Step> {
    steps
        .iter()
        .filter(|s| matches!(s, Step::Change(_)))
        .collect()
}

#[test]
fn a_press_and_a_drag_apply_live_and_the_release_ends_it() {
    let facts = facts(Settings::default());
    let (mut view, targets) = opened(&facts);
    let square = target(&targets, &SheetAction::Drag(FieldPart::Square)).rect;
    let at = |fx: f64, fy: f64| (square.x + fx * square.w, square.y + fy * square.h);
    let (x, y) = at(0.25, 0.25);
    let down = route(SheetEvent::Down(x, y), &facts, &mut view, &targets);
    assert_eq!(down.len(), 1, "{down:?}");
    let first = accent(&down[0]);
    // Moving while pressed applies each position; the hover does not matter.
    let (x, y) = at(0.75, 0.5);
    let moved = route(SheetEvent::Move(x, y), &facts, &mut view, &targets);
    let live = changes(&moved);
    assert_eq!(live.len(), 1, "{moved:?}");
    assert_ne!(accent(live[0]), first);
    // The release's click is not a click on whatever is under the pointer.
    assert_eq!(
        route(SheetEvent::Click(x, y), &facts, &mut view, &targets),
        Vec::new()
    );
    route(SheetEvent::Up, &facts, &mut view, &targets);
    // After the release a move is only a hover.
    let (x, y) = at(0.1, 0.1);
    let after = route(SheetEvent::Move(x, y), &facts, &mut view, &targets);
    assert!(changes(&after).is_empty(), "{after:?}");
}

#[test]
fn a_drag_that_ends_outside_the_window_still_ends() {
    let facts = facts(Settings::default());
    let (mut view, targets) = opened(&facts);
    let strip = target(&targets, &SheetAction::Drag(FieldPart::Strip)).rect;
    route(
        SheetEvent::Down(strip.x + 10.0, strip.y + 5.0),
        &facts,
        &mut view,
        &targets,
    );
    // Only `Up`: the button was released outside the client area, so no `Click` came.
    route(SheetEvent::Up, &facts, &mut view, &targets);
    let moved = route(
        SheetEvent::Move(strip.x + 100.0, strip.y + 5.0),
        &facts,
        &mut view,
        &targets,
    );
    assert!(changes(&moved).is_empty(), "{moved:?}");
}

#[test]
fn a_press_outside_the_art_starts_nothing() {
    let facts = facts(Settings::default());
    let (mut view, targets) = opened(&facts);
    assert!(route(SheetEvent::Down(300.0, 30.0), &facts, &mut view, &targets).is_empty());
    assert!(route(SheetEvent::Down(10.0, 10.0), &facts, &mut view, &targets).is_empty());
}

#[test]
fn escape_restores_through_the_routing_and_the_hex_box_applies_on_enter() {
    let mut settings = Settings::default();
    let gece = ThemeId::gece();
    let kept = Rgb::parse("#40A0FF").unwrap();
    settings
        .accents
        .insert(gece.clone(), AccentPick::Colour(kept));
    let facts = facts(settings);
    let (mut view, targets) = opened(&facts);
    // Focus the hex box with a click, type a colour and apply it with Enter.
    let hex = target(&targets, &SheetAction::FocusHex);
    route(click(&hex), &facts, &mut view, &targets);
    assert_eq!(view.focus, Some(hex.id));
    let targets = sheet_build(&facts, &view).1;
    route(
        SheetEvent::Key(SheetKey::SelectAll),
        &facts,
        &mut view,
        &targets,
    );
    for c in "#FF8800".chars() {
        route(
            SheetEvent::Key(SheetKey::Char(c)),
            &facts,
            &mut view,
            &targets,
        );
    }
    let applied = route(
        SheetEvent::Key(SheetKey::Enter),
        &facts,
        &mut view,
        &targets,
    );
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(accent(&applied[0]), Rgb::parse("#FF8800").unwrap());
    assert!(view.colour_field.is_some(), "the field stays open");
    // The app applies the change before the next event.
    let mut facts = facts;
    if let Step::Change(change) = &applied[0] {
        plith_core::settings::change::apply_change(&mut facts.settings, change.clone());
    }
    facts.set_colour(&plith_core::theme::registry::Registry::builtin(), None);
    // Escape puts the pick the field found back and closes it.
    let steps = route(
        SheetEvent::Key(SheetKey::Escape),
        &facts,
        &mut view,
        &targets,
    );
    assert_eq!(
        steps,
        vec![Step::Change(SettingChange::Accent(
            gece,
            Some(AccentPick::Colour(kept))
        ))]
    );
    assert!(view.colour_field.is_none());
}

#[test]
fn a_swatch_keeps_the_field_in_step_and_another_section_closes_it() {
    let facts = facts(Settings::default());
    let (mut view, targets) = opened(&facts);
    let swatch = targets
        .iter()
        .find(|t| {
            matches!(
                t.action,
                SheetAction::Change(SettingChange::Accent(_, Some(AccentPick::Colour(_))))
            )
        })
        .unwrap()
        .clone();
    let SheetAction::Change(SettingChange::Accent(_, Some(AccentPick::Colour(c)))) =
        swatch.action.clone()
    else {
        panic!("a colour swatch");
    };
    route(click(&swatch), &facts, &mut view, &targets);
    assert_eq!(view.colour_field.as_ref().unwrap().colour(), c);
    // Another section closes the field; its pick stays.
    let general = target(&targets, &SheetAction::Section(Section::General));
    route(click(&general), &facts, &mut view, &targets);
    assert!(view.colour_field.is_none());
}
