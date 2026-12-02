//! The games list under the hold row of the Osd section and the game key row.

use super::tests::{facts, facts_in, target_for, texts, view};
use super::*;
use crate::lang::Lang;
use crate::lang::sheet::{SheetText, sheet_text};
use crate::settings::change::SettingChange;

fn with_games(names: &[&str]) -> SheetFacts {
    let mut f = facts_in(Lang::En);
    for name in names {
        f.settings.games.toggle(name);
    }
    f
}

fn remove(name: &str) -> SheetAction {
    SheetAction::Change(SettingChange::GameRemove(name.into()))
}

fn osd(f: &SheetFacts) -> (Vec<String>, Vec<SheetTarget>) {
    let (list, targets) = sheet_build(f, &view(Section::Osd));
    (texts(&list), targets)
}

#[test]
fn osd_lists_games_with_remove() {
    let (shown, targets) = osd(&with_games(&["b.exe", "a.exe"]));
    assert!(shown.contains(&sheet_text(SheetText::RowGames, Lang::En).to_owned()));
    assert!(shown.contains(&"a.exe".to_owned()) && shown.contains(&"b.exe".to_owned()));
    let a = target_for(&targets, &remove("a.exe")).rect;
    let b = target_for(&targets, &remove("b.exe")).rect;
    assert!(a.y < b.y, "sorted order, top to bottom");
    assert!(shown.contains(&sheet_text(SheetText::WordRemove, Lang::En).to_owned()));
}

#[test]
fn osd_shows_empty_games_line() {
    let (shown, targets) = osd(&with_games(&[]));
    assert!(shown.contains(&sheet_text(SheetText::LineNoGames, Lang::En).to_owned()));
    assert!(
        !targets
            .iter()
            .any(|t| matches!(t.action, SheetAction::Change(SettingChange::GameRemove(_))))
    );
}

#[test]
fn osd_caps_games_at_four_plus_more() {
    let names = ["a.exe", "b.exe", "c.exe", "d.exe", "e.exe", "f.exe"];
    let (shown, targets) = osd(&with_games(&names));
    let removes = targets
        .iter()
        .filter(|t| matches!(t.action, SheetAction::Change(SettingChange::GameRemove(_))))
        .count();
    assert_eq!(removes, 4);
    assert!(!shown.contains(&"e.exe".to_owned()));
    assert!(shown.contains(&"+2".to_owned()));
}

#[test]
fn four_games_and_the_more_line_stay_inside_the_window() {
    for lang in Lang::ALL {
        let mut f = facts_in(lang);
        for name in ["a.exe", "b.exe", "c.exe", "d.exe", "e.exe"] {
            f.settings.games.toggle(name);
        }
        let (list, targets) = sheet_build(&f, &view(Section::Osd));
        for t in targets {
            assert!(t.rect.y + t.rect.h <= SHEET_H, "{lang:?} {:?}", t.action);
        }
        for node in &list.nodes {
            if let crate::draw::Node::Text { rect, text, .. } = node {
                assert!(rect.y + rect.h <= SHEET_H, "{lang:?} {text}");
            }
        }
    }
}

#[test]
fn keys_section_has_the_game_row() {
    let f = facts();
    let (list, targets) = sheet_build(&f, &view(Section::Keys));
    let label = sheet_text(SheetText::RowGameKey, Lang::Tr);
    assert!(texts(&list).contains(&label.to_owned()));
    target_for(&targets, &SheetAction::Record(HotkeyId::Game));
    let rows: Vec<_> = targets
        .iter()
        .filter_map(|t| match t.id {
            FocusId::Row(r, _) => Some(r),
            FocusId::Section(_) => None,
        })
        .collect();
    assert!(rows.contains(&3), "recorder row 3 is the game key");
    assert!(rows.contains(&4), "the step choice moved to row 4");
}
