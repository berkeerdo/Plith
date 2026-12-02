use super::KnownGames;

#[test]
fn known_games_parse_ignores_empty_values() {
    let games = KnownGames::from_paths(&[
        r"C:\Games\CS2\cs2.EXE".to_string(),
        String::new(),
        "   ".to_string(),
        r"D:\Steam\Dota2.exe".to_string(),
    ]);
    assert!(games.contains("cs2.exe"));
    assert!(games.contains("dota2.exe"));
    assert!(!games.contains(""));
    assert_eq!(games.len(), 2);
}

#[test]
fn contains_is_case_insensitive_on_the_query() {
    let games = KnownGames::from_paths(&[r"C:\a\Foo.exe".to_string()]);
    assert!(games.contains("FOO.EXE"));
    assert!(!games.contains("bar.exe"));
}
