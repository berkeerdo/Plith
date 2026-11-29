use super::{OutputRow, items};
use crate::lang::Lang;
use crate::settings::change::SettingChange;
use crate::sheet::tests::{facts, facts_in, texts, view};
use crate::sheet::{Section, SheetAction, SheetTarget, open_list, sheet_build};

fn out(id: &str, name: &str) -> OutputRow {
    OutputRow {
        id: id.into(),
        name: name.into(),
    }
}

fn pin(id: &str, name: &str) -> SettingChange {
    SettingChange::Pin {
        id: id.into(),
        name: name.into(),
    }
}

fn with_outputs() -> crate::sheet::SheetFacts {
    let mut f = facts();
    f.outputs = vec![out("a", "G733"), out("b", "Hoparlor")];
    f
}

fn pin_targets(targets: &[SheetTarget]) -> Vec<&SheetTarget> {
    targets
        .iter()
        .filter(|t| matches!(t.action, SheetAction::Change(SettingChange::Pin { .. })))
        .collect()
}

#[test]
fn default_first() {
    let list = items(&with_outputs());
    assert_eq!(
        list[0],
        ("Windows varsay\u{131}lan\u{131}".to_owned(), pin("", ""))
    );
    assert_eq!(list.len(), 3);
}

#[test]
fn outputs_listed_by_name() {
    let list = items(&with_outputs());
    assert_eq!(list[1], ("G733".to_owned(), pin("a", "G733")));
    assert_eq!(list[2], ("Hoparlor".to_owned(), pin("b", "Hoparlor")));
}

#[test]
fn an_imported_id_in_another_case_is_the_listed_device() {
    let mut f = with_outputs();
    f.outputs = vec![out("{0.0.0}.ABCD", "G733")];
    f.settings.parity.pin_id = "{0.0.0}.abcd".into();
    let list = items(&f);
    assert_eq!(list.len(), 2, "no absent entry for a device that is here");
    assert!(super::selected(&f, &list[1].1));
    assert!(!super::selected(&f, &list[0].1));
}

#[test]
fn a_long_name_stays_inside_the_closed_box() {
    use crate::draw::Node;
    let long = "NVIDIA High Definition Audio Device Extra Long";
    let mut f = with_outputs();
    f.outputs = vec![out("a", long)];
    f.settings.parity.pin_id = "a".into();
    let (list, _) = sheet_build(&f, &view(Section::Osd));
    let name = list
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Text { rect, text, .. } if &**text == long => Some(*rect),
            _ => None,
        })
        .expect("the closed box shows the name");
    let chevron = crate::sheet::layout::R - 13.0;
    assert!(name.x + name.w <= chevron, "{name:?} runs past the chevron");
}

#[test]
fn absent_pin_listed_and_selected() {
    let mut f = with_outputs();
    f.settings.parity.pin_id = "gone".into();
    f.settings.parity.pin_name = "Kulakl\u{131}k".into();
    let list = items(&f);
    assert_eq!(list.len(), 4);
    assert_eq!(list[3].0, "Kulakl\u{131}k (ba\u{11f}l\u{131} de\u{11f}il)");
    assert_eq!(list[3].1, pin("gone", "Kulakl\u{131}k"));
    let mut v = view(Section::Osd);
    open_list(&f, &mut v, 2);
    let (_, targets) = sheet_build(&f, &v);
    let picked = pin_targets(&targets)
        .into_iter()
        .find(|t| Some(t.id) == v.focus)
        .expect("focus is on an item");
    assert_eq!(
        picked.action,
        SheetAction::Change(pin("gone", "Kulakl\u{131}k"))
    );
}

#[test]
fn absent_pin_without_name() {
    let mut f = with_outputs();
    f.settings.parity.pin_id = "gone".into();
    let list = items(&f);
    assert_eq!(
        list[3].0,
        "Kay\u{131}tl\u{131} \u{e7}\u{131}k\u{131}\u{15f} (ba\u{11f}l\u{131} de\u{11f}il)"
    );
}

#[test]
fn present_pin_is_not_listed_twice() {
    let mut f = with_outputs();
    f.settings.parity.pin_id = "b".into();
    assert_eq!(items(&f).len(), 3);
}

#[test]
fn closed_row_shows_the_default_and_open_row_lists_items() {
    let f = with_outputs();
    let (list, targets) = sheet_build(&f, &view(Section::Osd));
    assert!(
        texts(&list)
            .iter()
            .any(|t| t == "Windows varsay\u{131}lan\u{131}")
    );
    assert!(targets.iter().any(|t| t.action == SheetAction::OpenList(2)));
    let mut v = view(Section::Osd);
    open_list(&f, &mut v, 2);
    let (_, open) = sheet_build(&f, &v);
    assert_eq!(pin_targets(&open).len(), 3);
}

#[test]
fn row_has_a_label_in_every_language() {
    for lang in Lang::ALL {
        let (list, _) = sheet_build(&facts_in(lang), &view(Section::Osd));
        assert!(texts(&list).len() >= 5, "{lang:?}");
    }
}
