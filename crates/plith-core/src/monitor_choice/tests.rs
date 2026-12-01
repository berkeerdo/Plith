use super::*;

fn entry(path: &str, name: &str, primary: bool) -> MonitorEntry {
    MonitorEntry {
        path: path.to_owned(),
        name: name.to_owned(),
        primary,
    }
}

#[test]
fn an_empty_choice_is_the_primary() {
    let list = [entry("a", "A", true), entry("b", "B", false)];
    assert_eq!(resolve("", &list), Resolved::Primary);
}

#[test]
fn a_stored_path_finds_its_monitor_ignoring_ascii_case() {
    let list = [
        entry(r"\\?\DISPLAY#AAA", "A", true),
        entry(r"\\?\DISPLAY#BBB", "B", false),
    ];
    assert_eq!(resolve(r"\\?\display#bbb", &list), Resolved::Chosen(1));
}

#[test]
fn a_gone_monitor_keeps_its_path_and_falls_back() {
    assert_eq!(resolve(r"\\?\DISPLAY#X", &[]), Resolved::Gone);
    let list = [entry("a", "A", true)];
    assert_eq!(resolve(r"\\?\DISPLAY#X", &list), Resolved::Gone);
}

#[test]
fn same_names_are_numbered() {
    let list = [
        entry("1", "DELL", true),
        entry("2", "DELL", false),
        entry("3", "", false),
    ];
    assert_eq!(shown_names(&list, "Ekran"), ["DELL", "DELL 2", "Ekran 3"]);
}

#[test]
fn unique_names_stay_as_windows_gives_them() {
    let list = [entry("1", "LG ULTRAGEAR", true), entry("2", "DELL", false)];
    assert_eq!(shown_names(&list, "Ekran"), ["LG ULTRAGEAR", "DELL"]);
}

#[test]
fn the_resolve_line_names_the_choice_and_the_outcome() {
    assert_eq!(
        resolved_line("", Resolved::Primary),
        "display: primary (primary)"
    );
    assert_eq!(
        resolved_line("LG ULTRAGEAR", Resolved::Chosen(1)),
        "display: LG ULTRAGEAR (chosen)"
    );
    assert_eq!(
        resolved_line("DELL", Resolved::Gone),
        "display: DELL (gone, on primary)"
    );
    assert_eq!(
        resolved_line("", Resolved::Gone),
        "display: ? (gone, on primary)"
    );
}
