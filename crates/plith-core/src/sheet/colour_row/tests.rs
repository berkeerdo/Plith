use super::{ACCENT_ROW, FLOOR_ROW};
use crate::draw::{DisplayList, Ink, Node, Rect};
use crate::settings::change::{SettingChange, apply_change};
use crate::settings::{parse, serialize};
use crate::sheet::tests::{facts, texts, view};
use crate::sheet::{
    FocusId, Section, SheetAction, SheetFacts, SheetTarget, sheet_build, sheet_hit,
};
use crate::theme::builtin::BUILTIN;
use crate::theme::colour::Rgb;
use crate::theme::pack::parse_pack;
use crate::theme::registry::{AccentPick, Registry, ThemeId};
use crate::theme::solve::Shift;

const FLOOR_FIXED: &str = "Bu temanın zemini malzemenin kendisi, değişmez";
const ACCENT_FIXED: &str = "Bu temada işaretin rengi malzemenin kendisi";

fn id(text: &str) -> ThemeId {
    ThemeId::parse(text).unwrap()
}

fn hex(text: &str) -> Rgb {
    Rgb::parse(text).unwrap()
}

/// Facts on `theme` with the colour facts recomputed from the registry.
fn on(theme: &str, edit: impl FnOnce(&mut SheetFacts)) -> SheetFacts {
    let mut f = facts();
    f.settings.theme = id(theme);
    edit(&mut f);
    f.set_colour(&Registry::builtin(), None);
    f
}

fn build(f: &SheetFacts) -> (DisplayList, Vec<SheetTarget>) {
    sheet_build(f, &view(Section::Look))
}

fn row_targets(targets: &[SheetTarget], row: u8) -> Vec<&SheetTarget> {
    targets
        .iter()
        .filter(|t| matches!(t.id, FocusId::Row(r, _) if r == row))
        .collect()
}

fn text_ink(list: &DisplayList, text: &str) -> Option<Ink> {
    list.nodes.iter().find_map(|n| match n {
        Node::Text { text: t, ink, .. } if &**t == text => Some(*ink),
        _ => None,
    })
}

fn click(f: &SheetFacts, target: &SheetTarget) -> SheetAction {
    let (_, targets) = build(f);
    let (x, y) = (
        target.rect.x + target.rect.w / 2.0,
        target.rect.y + target.rect.h / 2.0,
    );
    sheet_hit(&targets, x, y).unwrap().action.clone()
}

fn apply(f: &mut SheetFacts, action: SheetAction) {
    let SheetAction::Change(change) = action else {
        panic!("not a change: {action:?}");
    };
    apply_change(&mut f.settings, change);
    f.set_colour(&Registry::builtin(), None);
}

/// The action of the last change target of `row`: SIFIRLA when it is shown.
fn last_change(targets: &[SheetTarget], row: u8) -> SheetAction {
    row_targets(targets, row)
        .into_iter()
        .rfind(|t| matches!(t.action, SheetAction::Change(_)))
        .unwrap()
        .action
        .clone()
}

fn has_fill(list: &DisplayList, rect: Rect, ink: Ink) -> bool {
    list.nodes.iter().any(|n| {
        matches!(n, Node::Fill { rect: r, ink: i, .. }
            if *i == ink && (r.x - rect.x).abs() < 1e-9 && (r.w - rect.w).abs() < 1e-9
                && (r.y - rect.y).abs() < 1e-9)
    })
}

#[test]
fn halka_zemin_is_dimmed() {
    let f = on("halka", |_| {});
    let (list, targets) = build(&f);
    assert!(row_targets(&targets, FLOOR_ROW).is_empty());
    let all = texts(&list);
    assert!(all.iter().any(|t| t == FLOOR_FIXED));
    assert_eq!(text_ink(&list, "Zemin"), Some(Ink::Muted));
    assert!(!row_targets(&targets, ACCENT_ROW).is_empty());
    assert_eq!(text_ink(&list, "Vurgu"), Some(Ink::Ink));
}

#[test]
fn gece_has_both() {
    let f = on("gece", |_| {});
    let (list, targets) = build(&f);
    let accent = row_targets(&targets, ACCENT_ROW);
    let floor = row_targets(&targets, FLOOR_ROW);
    // The default square, five swatches and WINDOWS change the accent; ÖZEL opens the field.
    let changes = |t: &[&SheetTarget]| {
        t.iter()
            .filter(|t| matches!(t.action, SheetAction::Change(_)))
            .count()
    };
    assert_eq!(changes(&accent), 7);
    assert!(
        accent
            .iter()
            .any(|t| matches!(t.action, SheetAction::OpenField(_)))
    );
    // The floor offers its default and ÖZEL, and no WINDOWS.
    assert_eq!(changes(&floor), 1);
    assert!(
        floor
            .iter()
            .any(|t| matches!(t.action, SheetAction::OpenField(_)))
    );
    let all = texts(&list);
    for word in ["Vurgu", "Zemin", "WINDOWS", "ÖZEL"] {
        assert!(all.iter().any(|t| t == word), "{word}");
    }
    assert_eq!(all.iter().filter(|t| *t == "WINDOWS").count(), 1);
    assert!(!all.iter().any(|t| t == FLOOR_FIXED || t == ACCENT_FIXED));
}

#[test]
fn serit_has_both_dimmed() {
    let text = BUILTIN[0]
        .manifest
        .replace("id=gece", "id=serit")
        .replace("flow.adjustable=true", "flow.adjustable=false")
        .replace("floor.adjustable=true", "floor.adjustable=false");
    let registry = Registry::from_packs(vec![parse_pack(&text).unwrap()]);
    let mut f = facts();
    f.settings.theme = id("serit");
    f.set_colour(&registry, None);
    let (list, targets) = build(&f);
    assert!(row_targets(&targets, ACCENT_ROW).is_empty());
    assert!(row_targets(&targets, FLOOR_ROW).is_empty());
    let all = texts(&list);
    assert!(all.iter().any(|t| t == FLOOR_FIXED));
    assert!(all.iter().any(|t| t == ACCENT_FIXED));
    assert_eq!(text_ink(&list, "Vurgu"), Some(Ink::Muted));
    assert_eq!(text_ink(&list, "Zemin"), Some(Ink::Muted));
}

#[test]
fn swatch_click_sets_accent() {
    let mut f = on("gece", |_| {});
    let (_, targets) = build(&f);
    // Default square, then the swatches (the default lime is not repeated): the first is #FFB224.
    let second = row_targets(&targets, ACCENT_ROW)[1];
    let action = click(&f, second);
    let want = SettingChange::Accent(id("gece"), Some(AccentPick::Colour(hex("#FFB224"))));
    assert_eq!(action, SheetAction::Change(want));
    apply(&mut f, action);
    assert_eq!(
        f.settings.accents.get(&id("gece")),
        Some(&AccentPick::Colour(hex("#FFB224")))
    );
    assert_eq!(f.picks.0, Some(AccentPick::Colour(hex("#FFB224"))));
    // The Windows word picks the Windows accent.
    let (_, targets) = build(&f);
    let windows = row_targets(&targets, ACCENT_ROW)[6];
    assert_eq!(
        click(&f, windows),
        SheetAction::Change(SettingChange::Accent(id("gece"), Some(AccentPick::Windows)))
    );
}

#[test]
fn reset_only_when_pick_set() {
    let mut f = on("gece", |_| {});
    let (list, _) = build(&f);
    assert!(!texts(&list).iter().any(|t| t == "SIFIRLA"));
    let (_, targets) = build(&f);
    let before = row_targets(&targets, ACCENT_ROW).len();
    f.settings
        .accents
        .insert(id("gece"), AccentPick::Colour(hex("#FFB224")));
    f.set_colour(&Registry::builtin(), None);
    let (list, targets) = build(&f);
    assert_eq!(texts(&list).iter().filter(|t| *t == "SIFIRLA").count(), 1);
    assert_eq!(row_targets(&targets, ACCENT_ROW).len(), before + 1);
    assert_eq!(
        last_change(&targets, ACCENT_ROW),
        SheetAction::Change(SettingChange::Accent(id("gece"), None))
    );
    // A floor pick gives the Zemin row its own SIFIRLA and leaves the Vurgu one alone.
    f.settings.floors.insert(id("gece"), hex("#1C2420"));
    f.set_colour(&Registry::builtin(), None);
    let (list, _) = build(&f);
    assert_eq!(texts(&list).iter().filter(|t| *t == "SIFIRLA").count(), 2);
}

#[test]
fn reset_touches_only_active_theme() {
    let mut f = on("gece", |f| {
        f.settings
            .accents
            .insert(id("gece"), AccentPick::Colour(hex("#FFB224")));
        f.settings
            .accents
            .insert(id("halka"), AccentPick::Colour(hex("#141A05")));
        f.settings.floors.insert(id("gece"), hex("#1C2420"));
    });
    let (_, targets) = build(&f);
    let reset = last_change(&targets, ACCENT_ROW);
    let target = row_targets(&targets, ACCENT_ROW)
        .into_iter()
        .rfind(|t| t.action == reset)
        .unwrap();
    let action = click(&f, target);
    apply(&mut f, action);
    assert!(!f.settings.accents.contains_key(&id("gece")));
    assert!(f.settings.accents.contains_key(&id("halka")));
    assert!(f.settings.floors.contains_key(&id("gece")));
    let text = serialize(&f.settings);
    assert!(!text.contains("accent.gece"));
    assert!(text.contains("accent.halka=#141A05"));
    assert!(text.contains("floor.gece=#1C2420"));
}

#[test]
fn york_user_resets_to_gece() {
    let (settings, _) = parse("theme=york\n");
    let mut f = facts();
    f.settings = settings;
    f.set_colour(&Registry::builtin(), None);
    assert_eq!(f.settings.theme, id("gece"));
    assert_eq!(f.picks.1, Some(hex("#1C2420")));
    let (list, targets) = build(&f);
    // The pick is no swatch of a floor row, so ÖZEL is the filled word: it holds the ring.
    let custom = row_targets(&targets, FLOOR_ROW)
        .into_iter()
        .find(|t| matches!(t.action, SheetAction::OpenField(_)))
        .unwrap();
    assert!(has_fill(&list, custom.rect, Ink::Ink));
    assert!(texts(&list).iter().any(|t| t == "SIFIRLA"));
    let reset = last_change(&targets, FLOOR_ROW);
    assert_eq!(
        reset,
        SheetAction::Change(SettingChange::Floor(id("gece"), None))
    );
    apply(&mut f, reset);
    let text = serialize(&f.settings);
    assert!(!text.contains("floor.gece"));
    assert!(text.contains("accent.gece=#FFE9A8"));
}

#[test]
fn shift_line_follows_solve() {
    let lines = [
        (Shift::Lighter, "Okunsun diye biraz açıldı"),
        (Shift::Darker, "Okunsun diye biraz koyulaştı"),
        (
            Shift::Fallback,
            "Bu renk okunmuyor, tema rengi kullanılıyor",
        ),
    ];
    let plain = "Akışın ve işaretlerin rengi";
    let kept = on("gece", |_| {});
    assert!(prose(&build(&kept).0).contains(plain));
    for (shift, line) in lines {
        let mut f = on("gece", |_| {});
        f.resolved.accent_shift = shift;
        let list = build(&f).0;
        assert!(prose(&list).contains(line), "{shift:?}");
        assert!(!prose(&list).contains(plain), "{shift:?}");
    }
    // A real solve: a dark violet accent on Gece black floor is lightened.
    let dark = on("gece", |f| {
        f.settings
            .accents
            .insert(id("gece"), AccentPick::Colour(hex("#402080")));
    });
    assert_eq!(dark.resolved.accent_shift, Shift::Lighter);
    assert!(prose(&build(&dark).0).contains("Okunsun diye biraz açıldı"));
}

#[test]
fn a_refused_floor_says_so() {
    let mut f = on("gece", |_| {});
    f.resolved.floor_refused = true;
    assert!(prose(&build(&f).0).contains("Bu zeminde yazı okunmuyor"));
}

/// Every text of the list joined, for a line the row wrapped.
fn prose(list: &DisplayList) -> String {
    texts(list).join(" ")
}

#[test]
fn default_is_not_repeated_in_swatches() {
    let f = on("gece", |_| {});
    assert!(f.pack.swatches.contains(&f.pack.flow_default));
    let (list, targets) = build(&f);
    let squares = list
        .nodes
        .iter()
        .filter(|n| {
            matches!(n, Node::Fill { ink: Ink::Fixed(c), radius, .. }
                if (*radius - 3.0).abs() < 1e-9 && Rgb(*c) == f.pack.flow_default)
        })
        .count();
    assert_eq!(squares, 1);
    let differing = f
        .pack
        .swatches
        .iter()
        .filter(|c| **c != f.pack.flow_default)
        .count();
    let accent_changes = row_targets(&targets, ACCENT_ROW)
        .into_iter()
        .filter(|t| matches!(t.action, SheetAction::Change(_)))
        .count();
    // The default square, the other swatches and WINDOWS.
    assert_eq!(accent_changes, 1 + differing + 1);
}

/// The ring of the default square, the separator and the first swatch's ring edge, as x values.
#[test]
fn the_ring_of_a_selected_square_keeps_clear_of_the_separator() {
    let f = on("gece", |_| {});
    let (list, targets) = build(&f);
    let separator = list
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Fill {
                rect,
                ink: Ink::Border,
                radius,
            } if (rect.w - 1.0).abs() < 1e-9
                && (rect.h - 18.0).abs() < 1e-9
                && *radius == 0.0
                && rect.y > 200.0 =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("the Vurgu separator");
    let row = row_targets(&targets, ACCENT_ROW);
    // Targets carry 2 DIP of slack around their square.
    let default = row[0].rect;
    let first_swatch = row[1].rect;
    let ring_right = default.x + default.w - 2.0 + 4.0;
    let ring_left_of_next = first_swatch.x + 2.0 - 4.0;
    assert!(
        separator.x - ring_right >= 3.0 - 1e-9,
        "default ring to separator: {}",
        separator.x - ring_right
    );
    assert!(
        ring_left_of_next - (separator.x + separator.w) >= 3.0 - 1e-9,
        "separator to the next ring: {}",
        ring_left_of_next - (separator.x + separator.w)
    );
    assert!(
        has_ring(&list, default),
        "the default square wears its ring"
    );
}

fn has_ring(list: &DisplayList, target: Rect) -> bool {
    let square = Rect {
        x: target.x + 2.0,
        y: target.y + 2.0,
        w: target.w - 4.0,
        h: target.h - 4.0,
    };
    let ring = Rect {
        x: square.x - 4.0,
        y: square.y - 4.0,
        w: square.w + 8.0,
        h: square.h + 8.0,
    };
    has_fill(list, ring, Ink::Ink)
}
