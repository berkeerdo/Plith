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
