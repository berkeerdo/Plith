use super::base_name_from_full_path;

#[test]
fn base_name_from_full_path_lowercases_the_file_name() {
    assert_eq!(
        base_name_from_full_path(r"C:\Games\CS2\cs2.EXE"),
        Some("cs2.exe".to_string())
    );
}

#[test]
fn base_name_from_full_path_accepts_a_bare_name_and_forward_slashes() {
    assert_eq!(
        base_name_from_full_path("Game.exe"),
        Some("game.exe".to_string())
    );
    assert_eq!(
        base_name_from_full_path("D:/x/Y.exe"),
        Some("y.exe".to_string())
    );
}

#[test]
fn base_name_from_full_path_rejects_empty_and_directory_paths() {
    assert_eq!(base_name_from_full_path(""), None);
    assert_eq!(base_name_from_full_path(r"C:\Games\"), None);
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> windows::Win32::Foundation::RECT {
    windows::Win32::Foundation::RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn covers_its_monitor() {
    use super::cover::covers_its_monitor;
    let screen = rect(0, 0, 2560, 1440);
    assert!(covers_its_monitor(
        screen,
        screen,
        "UnrealWindow",
        false,
        false
    ));
    let second = rect(2560, 0, 5120, 1440);
    assert!(covers_its_monitor(second, second, "SDL_app", false, false));
    assert!(!covers_its_monitor(
        rect(0, 0, 1280, 720),
        screen,
        "x",
        false,
        false
    ));
    for shell in ["Progman", "WorkerW", "Shell_TrayWnd"] {
        assert!(
            !covers_its_monitor(screen, screen, shell, false, false),
            "{shell}"
        );
    }
    assert!(
        !covers_its_monitor(screen, screen, "PlithNotch", true, false),
        "never Plith"
    );
    let empty = rect(0, 0, 0, 0);
    assert!(!covers_its_monitor(empty, empty, "x", false, false));
}

#[test]
fn a_window_that_contains_the_monitor_by_its_frame_covers_it() {
    use super::cover::covers_its_monitor;
    let screen = rect(0, 0, 2560, 1440);
    // A borderless game that keeps its resize border overhangs by 8 px on each side.
    let overhang = rect(-8, -8, 2568, 1448);
    assert!(covers_its_monitor(
        overhang,
        screen,
        "UnrealWindow",
        false,
        false
    ));
    // One pixel short on a side does not cover.
    assert!(!covers_its_monitor(
        rect(0, 0, 2559, 1440),
        screen,
        "UnrealWindow",
        false,
        false
    ));
}

#[test]
fn a_maximized_window_never_covers() {
    use super::cover::covers_its_monitor;
    let screen = rect(0, 0, 2560, 1440);
    let maximized = rect(-8, -8, 2568, 1448);
    assert!(!covers_its_monitor(
        maximized,
        screen,
        "CASCADIA_HOSTING_WINDOW_CLASS",
        false,
        true
    ));
}

#[test]
fn an_unmeasurable_window_counts_as_covering() {
    use super::cover::covers_or_unsure;
    assert!(covers_or_unsure(None), "unsure covers");
    assert!(covers_or_unsure(Some(true)));
    assert!(!covers_or_unsure(Some(false)), "a measured no stays no");
}

#[test]
fn no_foreground_window_is_unsure_on_the_island_and_covering() {
    use super::unsure_facts;
    use plith_core::situation::Quns;
    let facts = unsure_facts(Quns::Busy);
    assert!(facts.same_monitor && facts.covers);
    assert_eq!(facts.exe, None);
    assert_eq!(facts.quns, Quns::Busy);
}

#[test]
fn only_a_known_other_monitor_counts_as_another_monitor() {
    use super::on_island_monitor;
    // (window known, same monitor): unsure answers are on the island, never elsewhere.
    assert!(on_island_monitor(false, false), "no window is unsure");
    assert!(on_island_monitor(true, true));
    assert!(!on_island_monitor(true, false), "a known other monitor");
}
