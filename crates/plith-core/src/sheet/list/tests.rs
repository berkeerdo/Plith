use crate::draw::Node;
use crate::lang::Lang;
use crate::settings::LangChoice;
use crate::settings::change::SettingChange;
use crate::sheet::tests::{facts, facts_in, texts, view};
use crate::sheet::{
    KeyOutcome, Section, SheetAction, SheetKey, SheetTarget, SheetView, close_list, on_key,
    open_list, sheet_build, sheet_hit,
};

fn lang_targets(targets: &[SheetTarget]) -> Vec<&SheetTarget> {
    targets
        .iter()
        .filter(|t| matches!(t.action, SheetAction::Change(SettingChange::Lang(_))))
        .collect()
}

fn open_view() -> SheetView {
    let mut v = view(Section::General);
    open_list(&facts(), &mut v, 0);
    v
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

fn pick(c: LangChoice) -> SheetAction {
    SheetAction::Change(SettingChange::Lang(c))
}

#[test]
fn language_row_is_one_box() {
    let (list, targets) = sheet_build(&facts(), &view(Section::General));
    let open = targets
        .iter()
        .find(|t| t.action == SheetAction::OpenList(0))
        .expect("the box opens the list");
    assert!(near(open.rect.w, 168.0) && near(open.rect.h, 32.0));
    assert!(near(open.rect.x + open.rect.w, 732.0), "right-aligned to R");
    assert!(lang_targets(&targets).is_empty(), "no word while closed");
    let words = texts(&list);
    assert!(words.contains(&"Otomatik".to_owned()), "{words:?}");
    assert!(
        words.contains(&"T\u{fc}rk\u{e7}e".to_owned()),
        "resolved name beside it"
    );
}

#[test]
fn open_list_shows_nine_items() {
    let f = facts();
    let (list, targets) = sheet_build(&f, &open_view());
    let items = lang_targets(&targets);
    assert_eq!(items.len(), 9);
    assert_eq!(items[0].action, pick(LangChoice::Auto));
    assert!(items.iter().all(|t| near(t.rect.w, 192.0)));
    let menu = items[0].rect;
    assert!(
        near(menu.x + menu.w + 4.0, 732.0),
        "menu right-aligned to R"
    );
    let at = |p: fn(&Node) -> bool| list.nodes.iter().rposition(p).expect("node");
    let last_row_text = list
        .nodes
        .iter()
        .rposition(
            |n| matches!(n, Node::Text { rect, .. } if rect.y > 150.0 && near(rect.x, 204.0)),
        )
        .expect("a row text below the menu top");
    let menu_fill = at(|n| matches!(n, Node::Fill { rect, .. } if near(rect.w, 200.0)));
    assert!(last_row_text < menu_fill, "the menu paints after the rows");
    let items_text = list.nodes[menu_fill..]
        .iter()
        .filter(|n| matches!(n, Node::Text { .. }))
        .count();
    assert_eq!(items_text, 9);
    for lang in Lang::ALL {
        let name = crate::lang::sheet::lang_name(lang);
        assert!(texts(&list).contains(&name.to_owned()), "{name}");
    }
}

#[test]
fn clicks_inside_the_menu_hit_items_not_rows() {
    let (_, targets) = sheet_build(&facts(), &open_view());
    let item = lang_targets(&targets)[2].rect;
    let hit = sheet_hit(&targets, item.x + 20.0, item.y + 10.0).expect("hit");
    assert!(matches!(
        hit.action,
        SheetAction::Change(SettingChange::Lang(_))
    ));
}

#[test]
fn arrow_enter_picks() {
    let f = facts_in(Lang::En);
    let mut v = view(Section::General);
    open_list(&f, &mut v, 0);
    assert_eq!(on_key(&f, &mut v, SheetKey::Down), KeyOutcome::Redraw);
    assert_eq!(on_key(&f, &mut v, SheetKey::Down), KeyOutcome::Redraw);
    assert_eq!(on_key(&f, &mut v, SheetKey::Up), KeyOutcome::Redraw);
    assert_eq!(
        on_key(&f, &mut v, SheetKey::Enter),
        KeyOutcome::Act(pick(LangChoice::Code("en".into())))
    );
}

#[test]
fn esc_closes_without_change() {
    let f = facts();
    let mut v = view(Section::General);
    open_list(&f, &mut v, 0);
    let out = on_key(&f, &mut v, SheetKey::Escape);
    assert_eq!(out, KeyOutcome::Act(SheetAction::CloseList));
    close_list(&mut v);
    assert_eq!(v.open_list, None);
    assert_eq!(on_key(&f, &mut v, SheetKey::Escape), KeyOutcome::Close);
}

#[test]
fn click_outside_closes() {
    let (_, targets) = sheet_build(&facts(), &open_view());
    let hit = sheet_hit(&targets, 300.0, 520.0).expect("scrim");
    assert_eq!(hit.action, SheetAction::CloseList);
    let side = sheet_hit(&targets, 20.0, 100.0).expect("scrim over the sidebar");
    assert_eq!(side.action, SheetAction::CloseList);
}

#[test]
fn opening_focuses_the_picked_item() {
    let mut f = facts();
    f.settings.lang = LangChoice::Code("de".into());
    let mut v = view(Section::General);
    open_list(&f, &mut v, 0);
    let targets = sheet_build(&f, &v).1;
    let focused = targets
        .iter()
        .find(|t| Some(t.id) == v.focus)
        .expect("focus");
    assert_eq!(focused.action, pick(LangChoice::Code("de".into())));
}

#[test]
fn the_open_menu_fits_the_window() {
    for lang in Lang::ALL {
        let (list, targets) = sheet_build(&facts_in(lang), &open_view());
        for r in list.nodes.iter().filter_map(|n| match n {
            Node::Fill { rect, .. } => Some(*rect),
            _ => None,
        }) {
            assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= 760.0 && r.y + r.h <= 560.0);
        }
        assert_eq!(lang_targets(&targets).len(), 9);
    }
}
