//! Losing activation (Alt+Tab, a click in another window) closes the open overlay the way Esc
//! does, and never closes the window itself.

use super::field::{opened, target};
use super::*;
use plith_core::sheet::FieldPart;
use plith_core::theme::colour::Rgb;
use plith_core::theme::registry::{AccentPick, ThemeId};

#[test]
fn deactivation_closes_the_language_list_without_a_change() {
    let facts = facts(Settings::default());
    let mut view = SheetView {
        section: Section::General,
        ..SheetView::default()
    };
    let targets = sheet_build(&facts, &view).1;
    let open = target(&targets, &SheetAction::OpenList(0));
    route(click(&open), &facts, &mut view, &targets);
    assert_eq!(view.open_list, Some(0));
    let targets = sheet_build(&facts, &view).1;
    let steps = route(SheetEvent::Deactivated, &facts, &mut view, &targets);
    assert_eq!(steps, vec![Step::Redraw]);
    assert_eq!(view.open_list, None);
}

#[test]
fn deactivation_closes_the_colour_field_and_puts_the_old_pick_back() {
    let kept = Rgb::parse("#40A0FF").unwrap();
    for before in [None, Some(kept)] {
        let mut settings = Settings::default();
        if let Some(c) = before {
            settings
                .accents
                .insert(ThemeId::gece(), AccentPick::Colour(c));
        }
        let facts = facts(settings.clone());
        let (mut view, targets) = opened(&facts);
        // A press on the square applies a live pick; the app has applied it by the next event.
        let square = target(&targets, &SheetAction::Drag(FieldPart::Square)).rect;
        let down = route(
            SheetEvent::Down(square.x + square.w * 0.3, square.y + square.h * 0.3),
            &facts,
            &mut view,
            &targets,
        );
        let Some(Step::Change(live)) = down.first() else {
            panic!("no live pick: {down:?}");
        };
        plith_core::settings::change::apply_change(&mut settings, live.clone());
        let facts = super::facts(settings);
        let targets = sheet_build(&facts, &view).1;
        let steps = route(SheetEvent::Deactivated, &facts, &mut view, &targets);
        let back = SettingChange::Accent(ThemeId::gece(), before.map(AccentPick::Colour));
        assert!(steps.contains(&Step::Change(back)), "{before:?}: {steps:?}");
        assert!(!steps.contains(&Step::Close));
        assert!(view.colour_field.is_none());
    }
}

#[test]
fn deactivation_with_nothing_open_does_nothing() {
    let facts = facts(Settings::default());
    let mut view = SheetView::default();
    let targets = sheet_build(&facts, &view).1;
    assert!(route(SheetEvent::Deactivated, &facts, &mut view, &targets).is_empty());
}
