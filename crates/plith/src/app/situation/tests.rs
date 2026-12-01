use super::*;

fn facts(exe: Option<&str>, quns: Quns) -> ForegroundFacts {
    ForegroundFacts {
        exe: exe.map(String::from),
        same_monitor: true,
        quns,
        report_us: 42,
    }
}

fn known(paths: &[&str]) -> KnownGames {
    KnownGames::from_paths(&paths.iter().map(|p| (*p).to_string()).collect::<Vec<_>>())
}

fn listed(names: &[&str]) -> Games {
    let mut games = Games::default();
    for name in names {
        games.toggle(name);
    }
    games
}

#[test]
fn signals_carry_the_facts_and_both_list_lookups() {
    let f = facts(Some("game.exe"), Quns::Busy);
    let s = build_signals(&f, true, &known(&["C:\\x\\Game.exe"]), &listed(&[]));
    assert!(s.fullscreen && s.known_game && !s.listed && s.same_monitor);
    assert_eq!(s.quns, Quns::Busy);
    assert_eq!(s.exe.as_deref(), Some("game.exe"));
    let s = build_signals(&f, false, &known(&[]), &listed(&["GAME.exe"]));
    assert!(!s.known_game && s.listed);
}

#[test]
fn no_exe_gives_no_list_hits() {
    let f = facts(None, Quns::Clear);
    let s = build_signals(&f, false, &known(&["a.exe"]), &listed(&["a.exe"]));
    assert!(!s.known_game && !s.listed && s.exe.is_none());
}

#[test]
fn two_identical_events_log_one_line_and_a_new_exe_logs_another() {
    let mut state = SituationState::default();
    let games = Games::default();
    let first = state.on_facts(facts(Some("a.exe"), Quns::Clear), &games);
    assert!(first.is_some_and(|l| l.contains("exe=a.exe") && l.ends_with("report_us=42")));
    let again = state.on_facts(facts(Some("a.exe"), Quns::Clear), &games);
    assert!(again.is_none());
    let second = state.on_facts(facts(Some("b.exe"), Quns::Clear), &games);
    assert!(second.is_some_and(|l| l.contains("exe=b.exe")));
}

#[test]
fn fullscreen_change_logs_with_a_dash_for_report_us() {
    let mut state = SituationState::default();
    let games = Games::default();
    state.on_facts(facts(Some("a.exe"), Quns::Clear), &games);
    let line = state.on_fullscreen(true, &games).unwrap();
    assert!(line.starts_with("situation: other "), "{line}");
    assert!(line.contains("fullscreen=true") && line.ends_with("report_us=-"));
    assert!(state.on_fullscreen(true, &games).is_none());
}

#[test]
fn a_listed_game_line_names_game_and_monitor() {
    let mut state = SituationState::default();
    let line = state
        .on_facts(
            facts(Some("g.exe"), Quns::D3dFullscreen),
            &listed(&["g.exe"]),
        )
        .unwrap();
    let head = "situation: game exe=g.exe quns=d3d fullscreen=false";
    assert!(line.starts_with(head), "{line}");
    assert!(line.contains("known=false listed=true monitor=same"));
}

#[test]
fn the_game_list_is_reloaded_once_per_unknown_exe() {
    let mut state = SituationState::default();
    let games = Games::default();
    assert!(!state.take_reload(), "no exe, no reload");
    state.on_facts(facts(Some("a.exe"), Quns::Clear), &games);
    assert!(state.take_reload());
    assert!(!state.take_reload(), "the same exe is not reloaded again");
    state.on_facts(facts(Some("b.exe"), Quns::Clear), &games);
    assert!(state.take_reload());
    state.set_known(known(&["C:\\g\\c.exe"]));
    state.on_facts(facts(Some("c.exe"), Quns::Clear), &games);
    assert!(!state.take_reload(), "a known exe needs no reload");
}

#[test]
fn the_demo_exe_is_a_known_game_and_survives_a_reload() {
    let mut state = SituationState::default();
    let games = Games::default();
    let demo = state.demo_foreground(Some("demo.exe".to_string()));
    let line = state.on_facts(demo, &games).unwrap();
    assert!(
        line.contains("exe=demo.exe") && line.contains("known=true"),
        "{line}"
    );
    state.set_known(known(&[]));
    state.on_fullscreen(true, &games);
    assert!(matches!(state.current(&games), Situation::Game { .. }));
    let other = state.demo_foreground(Some("other.exe".to_string()));
    let line = state.on_facts(other, &games).unwrap();
    assert!(line.contains("known=false"), "{line}");
}

#[test]
fn a_demo_quns_step_changes_the_state_of_the_last_foreground() {
    let mut state = SituationState::default();
    let games = Games::default();
    let facts = state.demo_foreground(Some("x.exe".to_string()));
    assert_eq!(
        (facts.quns, facts.same_monitor, facts.report_us),
        (Quns::Clear, true, 0)
    );
    state.on_facts(facts, &games);
    let facts = state.demo_quns(Quns::D3dFullscreen);
    assert_eq!(facts.exe.as_deref(), Some("x.exe"));
    let line = state.on_facts(facts, &games).unwrap();
    assert!(line.contains("quns=d3d"), "{line}");
}
