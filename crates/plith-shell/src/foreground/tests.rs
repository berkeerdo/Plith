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
    assert!(covers_its_monitor(screen, screen, "UnrealWindow", false));
    let second = rect(2560, 0, 5120, 1440);
    assert!(covers_its_monitor(second, second, "SDL_app", false));
    // A maximized window overhangs its monitor by the frame.
    let maximized = rect(-8, -8, 2568, 1448);
    assert!(!covers_its_monitor(
        maximized,
        screen,
        "Chrome_WidgetWin_1",
        false
    ));
    assert!(!covers_its_monitor(
        rect(0, 0, 1280, 720),
        screen,
        "x",
        false
    ));
    for shell in ["Progman", "WorkerW", "Shell_TrayWnd"] {
        assert!(!covers_its_monitor(screen, screen, shell, false), "{shell}");
    }
    assert!(
        !covers_its_monitor(screen, screen, "PlithNotch", true),
        "never Plith"
    );
    let empty = rect(0, 0, 0, 0);
    assert!(!covers_its_monitor(empty, empty, "x", false));
}

#[test]
fn only_a_known_other_monitor_counts_as_another_monitor() {
    use super::on_island_monitor;
    // (window known, same monitor): unsure answers are on the island, never elsewhere.
    assert!(on_island_monitor(false, false), "no window is unsure");
    assert!(on_island_monitor(true, true));
    assert!(!on_island_monitor(true, false), "a known other monitor");
}
