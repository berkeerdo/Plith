use super::art::field_art_spec;
use super::*;
use crate::draw::{DisplayList, Node};
use crate::lang::Lang;
use crate::sheet::tests::{facts, facts_in, view};
use crate::sheet::{
    KeyOutcome, Section, SheetKey, close_list, on_key, open_list, sheet_build, sheet_hit,
};
use crate::theme::colour::worst_contrast;
use crate::theme::registry::{Registry, ThemeId};

fn gece() -> ThemeId {
    ThemeId::gece()
}

fn rgb(text: &str) -> Rgb {
    Rgb::parse(text).unwrap()
}

/// Facts on `theme` with the colour facts recomputed.
fn on(theme: &str, edit: impl FnOnce(&mut SheetFacts)) -> SheetFacts {
    let mut f = facts();
    f.settings.theme = ThemeId::parse(theme).unwrap();
    edit(&mut f);
    f.set_colour(&Registry::builtin(), None);
    f
}

fn look() -> SheetView {
    view(Section::Look)
}

fn open(f: &SheetFacts, kind: ColourKind) -> SheetView {
    let mut v = look();
    open_field(f, &mut v, kind);
    v
}

fn built(f: &SheetFacts, v: &SheetView) -> (DisplayList, Vec<SheetTarget>) {
    sheet_build(f, v)
}

fn target(targets: &[SheetTarget], action: &SheetAction) -> Rect {
    targets.iter().find(|t| &t.action == action).unwrap().rect
}

fn centre(r: Rect) -> (f64, f64) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

/// Applies a change the way the app does, then recomputes the colour facts.
fn apply(f: &mut SheetFacts, change: SettingChange) {
    crate::settings::change::apply_change(&mut f.settings, change);
    f.set_colour(&Registry::builtin(), None);
}

fn accent_colour(change: &SettingChange) -> Rgb {
    match change {
        SettingChange::Accent(_, Some(AccentPick::Colour(c))) => *c,
        other => panic!("not a colour accent: {other:?}"),
    }
}

#[test]
fn drag_applies_live() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    let (_, targets) = built(&f, &v);
    let square = target(&targets, &SheetAction::Drag(FieldPart::Square));
    let strip = target(&targets, &SheetAction::Drag(FieldPart::Strip));
    assert_eq!((square.w, square.h), SQUARE);
    assert_eq!((strip.w, strip.h), STRIP);
    // A press on the strip a quarter across picks hue 90 and applies at once.
    let at = (strip.x + strip.w / 4.0, strip.y + 6.0);
    let change = pointer_down(&f, &mut v, &targets, at).expect("a press on the strip applies");
    assert!(dragging(&v));
    assert!((v.colour_field.as_ref().unwrap().hue - 90.0).abs() < 0.5);
    let SettingChange::Accent(theme, Some(AccentPick::Colour(first))) = change else {
        panic!("{change:?}");
    };
    assert_eq!(theme, gece());
    // The hue moves the next pick: dragging on the square applies each step.
    let top_right = (square.x + square.w - 1.0, square.y + 1.0);
    let (s_before, l_before) = {
        let state = v.colour_field.as_ref().unwrap();
        (state.s, state.l)
    };
    let moved = pointer_move(&f, &mut v, &targets, (strip.x + 150.0, strip.y + 40.0));
    // A drag started on the strip stays on the strip until the release.
    let hue_only = accent_colour(&moved.expect("a drag moves live"));
    assert_ne!(hue_only, first);
    let state = v.colour_field.as_ref().unwrap();
    assert_eq!((state.s, state.l), (s_before, l_before));
    assert!((state.hue - 270.0).abs() < 0.5);
    assert!(pointer_up(&mut v));
    assert!(!dragging(&v));
    assert!(pointer_move(&f, &mut v, &targets, top_right).is_none());
    // A press on the square sets saturation and lightness from the position.
    let change = pointer_down(&f, &mut v, &targets, (square.x + 100.0, square.y + 25.0))
        .expect("a press on the square applies");
    let state = v.colour_field.clone().unwrap();
    assert!((state.s - 0.5).abs() < 1e-9 && (state.l - 0.75).abs() < 1e-9);
    assert_eq!(accent_colour(&change), pick_at(state.hue, 0.5, 0.75));
    assert_eq!(state.hex.text, state.colour().to_hex());
    // Outside the part, the pointer clamps to its edge.
    let far = pointer_move(&f, &mut v, &targets, (square.x - 500.0, square.y + 900.0)).unwrap();
    assert_eq!(accent_colour(&far), pick_at(state.hue, 0.0, 0.0));
}

#[test]
fn a_floor_field_applies_a_floor_change() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Floor);
    let (_, targets) = built(&f, &v);
    let square = target(&targets, &SheetAction::Drag(FieldPart::Square));
    let change = pointer_down(&f, &mut v, &targets, centre(square)).unwrap();
    assert!(
        matches!(change, SettingChange::Floor(_, Some(_))),
        "{change:?}"
    );
}

#[test]
fn a_press_outside_the_art_changes_nothing() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    let (_, targets) = built(&f, &v);
    assert!(pointer_down(&f, &mut v, &targets, (5.0, 5.0)).is_none());
    assert!(!dragging(&v));
}

/// Focuses the hex box with a click, as the window does.
fn focus_box(f: &SheetFacts, v: &mut SheetView) -> Vec<SheetTarget> {
    let (_, targets) = built(f, v);
    let hex = targets
        .iter()
        .find(|t| t.action == SheetAction::FocusHex)
        .unwrap();
    v.focus = Some(hex.id);
    focus_hex(v);
    targets
}

fn type_text(f: &SheetFacts, v: &mut SheetView, text: &str) {
    on_key(f, v, SheetKey::SelectAll);
    for c in text.chars() {
        on_key(f, v, SheetKey::Char(c));
    }
}

#[test]
fn partial_hex_changes_nothing() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    let before = v.colour_field.as_ref().unwrap().colour();
    focus_box(&f, &mut v);
    for typed in ["#", "#12", "#12AB", "#12AB3", "12AB3", "#12AB3G"] {
        type_text(&f, &mut v, typed);
        let out = on_key(&f, &mut v, SheetKey::Enter);
        assert_eq!(out, KeyOutcome::Nothing, "{typed}");
    }
    // Typing alone never applies either, and the field keeps the colour it showed.
    let out = on_key(&f, &mut v, SheetKey::Char('F'));
    assert!(!matches!(out, KeyOutcome::Act(_)), "{out:?}");
    assert_eq!(v.colour_field.as_ref().unwrap().colour(), before);
}

#[test]
fn enter_applies_valid_hex() {
    let f = on("gece", |_| {});
    for typed in ["#40A0FF", "40A0FF", "#40a0ff"] {
        let mut v = open(&f, ColourKind::Accent);
        focus_box(&f, &mut v);
        type_text(&f, &mut v, typed);
        let out = on_key(&f, &mut v, SheetKey::Enter);
        let want = SheetAction::Change(SettingChange::Accent(
            gece(),
            Some(AccentPick::Colour(rgb("#40A0FF"))),
        ));
        assert_eq!(out, KeyOutcome::Act(want), "{typed}");
    }
    // After the app applies it, the field follows: square, strip and box show the colour.
    let mut v = open(&f, ColourKind::Accent);
    sync_field(
        &f,
        &mut v,
        &SettingChange::Accent(gece(), Some(AccentPick::Colour(rgb("#40A0FF")))),
    );
    let state = v.colour_field.as_ref().unwrap();
    assert_eq!(state.colour(), rgb("#40A0FF"));
    assert_eq!(state.hex.text, "#40A0FF");
}

#[test]
fn the_hex_box_takes_only_hex_and_seven_characters() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    focus_box(&f, &mut v);
    on_key(&f, &mut v, SheetKey::SelectAll);
    on_key(&f, &mut v, SheetKey::Paste("zz#12 34gAB5678".into()));
    assert_eq!(v.colour_field.as_ref().unwrap().hex.text, "#1234AB");
    on_key(&f, &mut v, SheetKey::Char('9'));
    assert_eq!(v.colour_field.as_ref().unwrap().hex.text, "#1234AB");
    on_key(&f, &mut v, SheetKey::Char('x'));
    assert_eq!(v.colour_field.as_ref().unwrap().hex.text, "#1234AB");
}

#[test]
fn esc_restores_previous() {
    // A pick existed: Escape puts it back and closes the field.
    let mut f = on("gece", |f| {
        f.settings
            .accents
            .insert(gece(), AccentPick::Colour(rgb("#40A0FF")));
    });
    let mut v = open(&f, ColourKind::Accent);
    let (_, targets) = built(&f, &v);
    let square = target(&targets, &SheetAction::Drag(FieldPart::Square));
    let change = pointer_down(&f, &mut v, &targets, centre(square)).unwrap();
    apply(&mut f, change);
    assert_ne!(f.picks.0, Some(AccentPick::Colour(rgb("#40A0FF"))));
    let out = on_key(&f, &mut v, SheetKey::Escape);
    let want = SheetAction::Change(SettingChange::Accent(
        gece(),
        Some(AccentPick::Colour(rgb("#40A0FF"))),
    ));
    assert_eq!(out, KeyOutcome::Act(want));
    assert!(v.colour_field.is_none());
    // No pick before: Escape removes it.
    let mut f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    let (_, targets) = built(&f, &v);
    let change = pointer_down(
        &f,
        &mut v,
        &targets,
        centre(target(&targets, &SheetAction::Drag(FieldPart::Square))),
    )
    .unwrap();
    apply(&mut f, change);
    let out = on_key(&f, &mut v, SheetKey::Escape);
    assert_eq!(
        out,
        KeyOutcome::Act(SheetAction::Change(SettingChange::Accent(gece(), None)))
    );
    // A Windows pick comes back as Windows, not as nothing.
    let mut f = on("gece", |f| {
        f.settings.accents.insert(gece(), AccentPick::Windows);
    });
    let mut v = open(&f, ColourKind::Accent);
    let (_, targets) = built(&f, &v);
    let change = pointer_down(
        &f,
        &mut v,
        &targets,
        centre(target(&targets, &SheetAction::Drag(FieldPart::Square))),
    )
    .unwrap();
    apply(&mut f, change);
    assert_eq!(
        on_key(&f, &mut v, SheetKey::Escape),
        KeyOutcome::Act(SheetAction::Change(SettingChange::Accent(
            gece(),
            Some(AccentPick::Windows)
        )))
    );
}

#[test]
fn escape_with_nothing_changed_only_closes_the_field() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    assert_eq!(on_key(&f, &mut v, SheetKey::Escape), KeyOutcome::Redraw);
    assert!(v.colour_field.is_none());
    // With the field closed, Escape closes the window again.
    assert_eq!(on_key(&f, &mut v, SheetKey::Escape), KeyOutcome::Close);
}

#[test]
fn the_field_pushes_the_rows_below_it_down() {
    let f = on("gece", |_| {});
    let rules = |v: &SheetView| -> Vec<f64> {
        let (list, _) = built(&f, v);
        list.nodes
            .iter()
            .filter_map(|n| match n {
                Node::Stroke { points, .. }
                    if points.len() == 2 && (points[0].1 - points[1].1).abs() < f64::EPSILON =>
                {
                    Some(points[0].1)
                }
                _ => None,
            })
            .collect()
    };
    let closed = rules(&look());
    let open_accent = rules(&open(&f, ColourKind::Accent));
    // One extra rule (the field's own) and the Zemin rule moved down by the field's height.
    assert_eq!(open_accent.len(), closed.len() + 1);
    let lowest = |r: &[f64]| r.iter().copied().fold(0.0, f64::max);
    let grown = lowest(&open_accent) - lowest(&closed);
    assert!((120.0..=170.0).contains(&grown), "{grown}");
    // The whole field stays inside the sheet: nothing scrolls.
    let (list, targets) = built(&f, &open(&f, ColourKind::Floor));
    for t in &targets {
        assert!(t.rect.y + t.rect.h <= 560.0, "{:?}", t.action);
    }
    assert!(list.nodes.iter().all(|n| match n {
        Node::Text { rect, .. } => rect.y + rect.h <= 560.0,
        _ => true,
    }));
}

#[test]
fn the_field_names_its_art() {
    let f = on("halka", |_| {});
    let v = open(&f, ColourKind::Accent);
    let (list, _) = built(&f, &v);
    let spec = field_art_spec(&f, &v).unwrap();
    let named: Vec<_> = list
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Image { art, .. } => Some(*art),
            _ => None,
        })
        .collect();
    assert!(named.contains(&spec.key()));
    assert!(named.contains(&crate::theme::field::HUE_STRIP_ART));
    assert!(field_art_spec(&f, &look()).is_none());
    // The delivered pixels carry the id the list names, at any scale.
    for scale in [1.0, 2.0] {
        assert_eq!(art::square_art(&spec, scale).id, spec.key());
        assert_eq!(art::strip_art(scale).id, crate::theme::field::HUE_STRIP_ART);
    }
    assert_eq!(art::square_art(&spec, 2.0).width, 400);
    assert_eq!(art::strip_art(2.0).height, 24);
    // The backdrop is the pack's: Halka's greys differ from Gece's.
    let g = on("gece", |_| {});
    let other = field_art_spec(&g, &open(&g, ColourKind::Accent)).unwrap();
    assert_ne!(other.key(), spec.key());
}

#[test]
fn only_one_overlay_is_open_at_a_time() {
    let f = facts_in(Lang::Tr);
    let mut v = view(Section::General);
    open_list(&f, &mut v, 0);
    assert!(v.open_list.is_some());
    v.section = Section::Look;
    open_field(&f, &mut v, ColourKind::Accent);
    assert!(v.colour_field.is_some() && v.open_list.is_none());
    v.section = Section::General;
    open_list(&f, &mut v, 0);
    assert!(v.colour_field.is_none() && v.open_list.is_some());
    close_list(&mut v);
    // Opening the open field closes it; the other row's field replaces it.
    v.section = Section::Look;
    open_field(&f, &mut v, ColourKind::Accent);
    open_field(&f, &mut v, ColourKind::Floor);
    assert_eq!(v.colour_field.as_ref().unwrap().kind, ColourKind::Floor);
    open_field(&f, &mut v, ColourKind::Floor);
    assert!(v.colour_field.is_none());
}

#[test]
fn a_swatch_or_reset_while_open_moves_the_field_and_a_theme_closes_it() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    sync_field(
        &f,
        &mut v,
        &SettingChange::Accent(gece(), Some(AccentPick::Colour(rgb("#FF0000")))),
    );
    assert_eq!(v.colour_field.as_ref().unwrap().colour(), rgb("#FF0000"));
    sync_field(&f, &mut v, &SettingChange::Accent(gece(), None));
    assert_eq!(
        v.colour_field.as_ref().unwrap().colour(),
        f.pack.flow_default
    );
    sync_field(
        &f,
        &mut v,
        &SettingChange::Theme(ThemeId::parse("halka").unwrap()),
    );
    assert!(v.colour_field.is_none());
}

#[test]
fn the_square_and_strip_are_not_tab_stops_and_the_hex_box_is() {
    let f = on("gece", |_| {});
    let mut v = open(&f, ColourKind::Accent);
    let mut seen = Vec::new();
    for _ in 0..40 {
        on_key(&f, &mut v, SheetKey::Tab);
        seen.push(v.focus);
    }
    let (_, targets) = built(&f, &v);
    let hex = targets
        .iter()
        .find(|t| t.action == SheetAction::FocusHex)
        .unwrap();
    assert!(seen.contains(&Some(hex.id)));
    for t in targets
        .iter()
        .filter(|t| matches!(t.action, SheetAction::Drag(_)))
    {
        assert!(!seen.contains(&Some(t.id)), "{:?}", t.action);
    }
}

#[test]
fn clicking_a_target_inside_the_field_finds_the_part() {
    let f = on("gece", |_| {});
    let v = open(&f, ColourKind::Accent);
    let (_, targets) = built(&f, &v);
    let square = target(&targets, &SheetAction::Drag(FieldPart::Square));
    let (x, y) = centre(square);
    assert_eq!(
        sheet_hit(&targets, x, y).unwrap().action,
        SheetAction::Drag(FieldPart::Square)
    );
}

#[test]
fn the_square_greys_against_the_floor_the_user_picked() {
    let default = on("gece", |_| {});
    let light = on("gece", |f| {
        f.settings.floors.insert(gece(), rgb("#F3F2ED"));
    });
    let spec = |f: &SheetFacts| field_art_spec(f, &open(f, ColourKind::Accent)).unwrap();
    let (white, black) = (rgb("#FFFFFF"), rgb("#000000"));
    let bar = 3.0;
    // Default Gece is black: white is readable, black is greyed.
    let d = spec(&default).backdrop;
    assert!(worst_contrast(white, &d) >= bar && worst_contrast(black, &d) < bar);
    // A light floor flips it: the light colour is greyed and the dark one is not.
    let l = spec(&light).backdrop;
    assert!(worst_contrast(white, &l) < bar, "{l:?}");
    assert!(worst_contrast(black, &l) >= bar, "{l:?}");
    assert_ne!(spec(&default).key(), spec(&light).key());
}

#[test]
fn the_worst_look_page_fits_in_every_language() {
    for lang in Lang::ALL {
        for kind in [ColourKind::Accent, ColourKind::Floor] {
            let mut f = facts_in(lang);
            f.settings.theme = gece();
            f.settings.accents.insert(gece(), AccentPick::Windows);
            f.settings.floors.insert(gece(), rgb("#F3F2ED"));
            f.set_colour(&Registry::builtin(), Some(rgb("#808080")));
            assert_eq!(
                f.resolved.accent_shift,
                crate::theme::solve::Shift::Fallback
            );
            let (list, targets) = built(&f, &open(&f, kind));
            let line =
                crate::lang::sheet::sheet_text(crate::lang::sheet::SheetText::ShiftFallback, lang);
            let head: String = line.chars().take(12).collect();
            let has_line = list.nodes.iter().any(|n| match n {
                Node::Text { text, .. } => text.starts_with(&head),
                _ => false,
            });
            assert!(has_line, "{lang:?} {kind:?}: the shift line is drawn");
            let mut end = 0.0_f64;
            for n in &list.nodes {
                if let Node::Text { rect, .. } = n {
                    end = end.max(rect.y + rect.h);
                }
            }
            for t in &targets {
                end = end.max(t.rect.y + t.rect.h);
            }
            assert!(end <= 560.0, "{lang:?} {kind:?}: ends at {end}");
        }
    }
}
