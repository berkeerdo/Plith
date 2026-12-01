use super::*;

#[test]
fn round_trip() {
    let mut g = Games::default();
    assert_eq!(apply(&mut g, "games", "B.exe|a.exe"), Some(true));
    assert_eq!(lines(&g), "games=a.exe|b.exe\n");
    let mut again = Games::default();
    apply(&mut again, "games", "a.exe|b.exe");
    assert_eq!(again, g);
}

#[test]
fn contains_ignores_case() {
    let mut g = Games::default();
    apply(&mut g, "games", "CS2.exe");
    assert!(g.contains("cs2.EXE"));
    assert!(!g.contains("other.exe"));
}

#[test]
fn toggle_adds_then_removes() {
    let mut g = Games::default();
    assert!(g.toggle("Game.exe"));
    assert!(g.contains("game.exe"));
    assert!(!g.toggle("game.EXE"));
    assert!(!g.contains("game.exe"));
    g.toggle("x.exe");
    g.remove("X.exe");
    assert_eq!(g.iter().count(), 0);
}

#[test]
fn rejects_bad_names() {
    let mut g = Games::default();
    assert!(!g.toggle(""));
    assert!(!g.toggle("a=b.exe"));
    assert!(!g.toggle("a\nb.exe"));
    assert!(!g.toggle("a|b.exe"));
    apply(&mut g, "games", "|a=b|ok.exe|");
    assert_eq!(g.iter().collect::<Vec<_>>(), vec!["ok.exe"]);
}

#[test]
fn empty_line_means_none() {
    let mut g = Games::default();
    g.toggle("a.exe");
    assert_eq!(apply(&mut g, "games", ""), Some(true));
    assert_eq!(g.iter().count(), 0);
    assert_eq!(lines(&g), "games=\n");
    assert_eq!(apply(&mut g, "other", "x"), None);
}
