use super::items;
use crate::lang::Lang;
use crate::lang::sheet::{SheetText, sheet_text};
use crate::monitor_choice::MonitorEntry;
use crate::settings::change::SettingChange;
use crate::settings::display::{CollapseDelay, OsdHold};
use crate::sheet::tests::{facts, facts_in, texts, view};
use crate::sheet::{Section, SheetAction, SheetFacts, open_list, sheet_build};

fn monitor(path: &str, name: &str, primary: bool) -> MonitorEntry {
    MonitorEntry {
        path: path.into(),
        name: name.into(),
        primary,
    }
}

fn choice(path: &str, name: &str) -> SettingChange {
    SettingChange::Monitor {
        path: path.into(),
        name: name.into(),
    }
}

fn with_monitors() -> SheetFacts {
    let mut f = facts();
    f.monitors = vec![
        monitor(r"\\?\DISPLAY#AUS", "PG27AQDM", true),
        monitor(r"\\?\DISPLAY#DEL", "", false),
    ];
    f
}

#[test]
fn display_row_lists_primary_first() {
    let list = items(&with_monitors());
    assert_eq!(list[0], ("Birincil ekran".to_owned(), choice("", "")));
    assert_eq!(
        list[1],
        (
            "PG27AQDM".to_owned(),
            choice(r"\\?\DISPLAY#AUS", "PG27AQDM")
        )
    );
    assert_eq!(
        list[2],
        ("Ekran 2".to_owned(), choice(r"\\?\DISPLAY#DEL", "Ekran 2")),
        "a monitor with no name is numbered"
    );
    assert_eq!(list.len(), 3);
    assert!(super::selected(&with_monitors(), &list[0].1));
}

#[test]
fn a_gone_monitor_shows_absent() {
    let mut f = with_monitors();
    f.settings.display.monitor_path = r"\\?\DISPLAY#LG".into();
    f.settings.display.monitor_name = "LG ULTRAGEAR".into();
    let list = items(&f);
    assert_eq!(
        list.last().unwrap(),
        &(
            "LG ULTRAGEAR (ba\u{11f}l\u{131} de\u{11f}il)".to_owned(),
            choice(r"\\?\DISPLAY#LG", "LG ULTRAGEAR")
        )
    );
    assert!(super::selected(&f, &list[3].1));
    let (shown, _) = sheet_build(&f, &view(Section::General));
    assert!(
        texts(&shown).contains(&"LG ULTRAGEAR (ba\u{11f}l\u{131} de\u{11f}il)".to_owned()),
        "the closed box shows the gone choice"
    );
}

#[test]
fn a_chosen_path_in_another_case_is_the_listed_monitor() {
    let mut f = with_monitors();
    f.settings.display.monitor_path = r"\\?\display#aus".into();
    let list = items(&f);
    assert_eq!(list.len(), 3, "no absent entry for a monitor that is here");
    assert!(super::selected(&f, &list[1].1));
}

#[test]
fn the_open_list_picks_a_monitor() {
    let f = with_monitors();
    let mut v = view(Section::General);
    open_list(&f, &mut v, super::ROW_INDEX);
    let (_, targets) = sheet_build(&f, &v);
    let pick = SheetAction::Change(choice(r"\\?\DISPLAY#AUS", "PG27AQDM"));
    assert!(
        targets.iter().any(|t| t.action == pick),
        "the open list offers the monitor"
    );
}

#[test]
fn collapse_row_selects_the_saved_delay() {
    let mut f = facts();
    f.settings.display.collapse = CollapseDelay::S2;
    let (list, targets) = sheet_build(&f, &view(Section::General));
    let words = texts(&list);
    for label in ["0,4 SN", "1 SN", "2 SN", "5 SN"] {
        assert!(words.contains(&label.to_owned()), "{label} in {words:?}");
    }
    for d in CollapseDelay::ALL {
        let action = SheetAction::Change(SettingChange::Collapse(d));
        assert!(
            targets.iter().any(|t| t.action == action),
            "{d:?} is clickable"
        );
    }
    assert!(
        super::super::tests::selected_word(&list, "2 SN"),
        "the saved delay is the selected word"
    );
}

#[test]
fn osd_hold_row_has_three() {
    let mut f = facts();
    f.settings.display.osd_hold = OsdHold::S3;
    let (list, targets) = sheet_build(&f, &view(Section::Osd));
    let holds: Vec<_> = targets
        .iter()
        .filter(|t| matches!(t.action, SheetAction::Change(SettingChange::OsdHold(_))))
        .collect();
    assert_eq!(holds.len(), 3);
    let words = texts(&list);
    for label in ["1,5 SN", "3 SN", "5 SN"] {
        assert!(words.contains(&label.to_owned()), "{label} in {words:?}");
    }
    assert!(super::super::tests::selected_word(&list, "3 SN"));
}

#[test]
fn the_rows_speak_every_language() {
    for lang in Lang::ALL {
        let (list, _) = sheet_build(&facts_in(lang), &view(Section::General));
        let words = texts(&list);
        for t in [SheetText::RowDisplay, SheetText::RowCollapse] {
            assert!(
                words.contains(&sheet_text(t, lang).to_owned()),
                "{lang:?} {t:?}"
            );
        }
    }
}
