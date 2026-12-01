use super::*;

#[test]
fn start_reads_the_display_key_before_the_shell() {
    let text = "lang=tr\ndisplay.monitor=\\\\?\\DISPLAY#AUS27FD#1\ndisplay.collapse_ms=1000\n";
    assert_eq!(path_in(text), r"\\?\DISPLAY#AUS27FD#1");
    assert_eq!(path_in("lang=tr\n"), "", "no key: the primary");
    assert_eq!(
        path_in("not a settings file"),
        "",
        "a bad file: the primary"
    );
}

#[test]
fn a_probing_run_starts_on_the_primary() {
    let launch = Launch {
        idle_check_secs: Some(5),
        ..Launch::default()
    };
    assert_eq!(start_path(&launch), "");
}
