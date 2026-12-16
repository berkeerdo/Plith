use super::*;

fn facts(exe: Option<&str>, quns: Quns) -> ForegroundFacts {
    ForegroundFacts {
        exe: exe.map(String::from),
        aumid: None,
        same_monitor: true,
        covers: true,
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
fn the_fullscreen_flag_is_logged_by_the_next_report() {
    let mut state = SituationState::default();
    let games = Games::default();
    state.on_facts(facts(Some("a.exe"), Quns::Clear), &games);
    state.on_fullscreen(true);
    let line = state
        .on_facts(facts(Some("a.exe"), Quns::Clear), &games)
        .unwrap();
    assert!(line.starts_with("situation: other "), "{line}");
    assert!(
        line.contains("flag=true covers=true fullscreen=true") && line.ends_with("report_us=42")
    );
    let relisted = state.on_list(&listed(&["a.exe"])).unwrap();
    assert!(relisted.ends_with("report_us=-"), "{relisted}");
}

#[test]
fn a_reread_takes_the_probe_or_the_demo_state() {
    let mut state = SituationState::default();
    let games = Games::default();
    state.on_facts(facts(Some("a.exe"), Quns::Clear), &games);
    assert!(state.reread_quns(&games).is_none(), "no probe, no reading");
    state.probe = QunsProbe(Some(Box::new(|| Quns::D3dFullscreen)));
    let line = state.reread_quns(&games).unwrap();
    assert!(line.contains("quns=d3d"), "{line}");
    state.demo_quns(Quns::Busy);
    let line = state.reread_quns(&games).unwrap();
    assert!(line.contains("quns=busy"), "the demo wins: {line}");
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
    let head = "situation: game exe=g.exe quns=d3d flag=false covers=true fullscreen=true";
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
    state.on_fullscreen(true);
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

fn current_with(facts: ForegroundFacts, known_paths: &[&str]) -> Situation {
    let mut state = SituationState::default();
    state.set_known(known(known_paths));
    state.on_fullscreen(true);
    state.on_facts(facts, &listed(&[]));
    state.current(&listed(&[]))
}

#[test]
fn a_flag_without_a_covering_foreground_is_the_desktop() {
    let mut f = facts(Some("windowsterminal.exe"), Quns::Busy);
    f.covers = false;
    assert_eq!(current_with(f, &[]), Situation::Desktop);
}

#[test]
fn a_covering_unknown_foreground_under_the_flag_is_other() {
    let f = facts(Some("windowsterminal.exe"), Quns::Busy);
    assert_eq!(current_with(f, &[]), Situation::OtherFullscreen);
}

#[test]
fn a_covering_known_game_under_the_flag_is_a_game() {
    let f = facts(Some("discovery-d.exe"), Quns::Busy);
    assert_eq!(
        current_with(f, &["C:\\g\\Discovery-D.exe"]),
        Situation::Game {
            exe: String::from("discovery-d.exe"),
            exclusive: false
        }
    );
}

#[test]
fn a_known_game_under_the_flag_stays_a_game_whatever_covers_says() {
    let mut f = facts(Some("discovery-d.exe"), Quns::Busy);
    f.covers = false;
    assert_eq!(
        current_with(f, &["C:\\g\\Discovery-D.exe"]),
        Situation::Game {
            exe: String::from("discovery-d.exe"),
            exclusive: false
        }
    );
}

#[test]
fn the_cover_check_gates_only_exes_that_are_neither_known_nor_listed() {
    assert!(fullscreen_signal(true, true, false));
    assert!(!fullscreen_signal(true, false, false));
    assert!(fullscreen_signal(true, false, true), "known or listed");
    assert!(!fullscreen_signal(false, true, false), "no flag, an app");
    assert!(
        !fullscreen_signal(false, false, true),
        "no flag, a game off its monitor"
    );
}

#[test]
fn a_known_game_covering_its_monitor_is_fullscreen_without_the_flag() {
    assert!(fullscreen_signal(false, true, true));
}

#[test]
fn the_line_shows_the_raw_flag_and_covers_and_a_change_in_either_logs() {
    let mut state = SituationState::default();
    let games = Games::default();
    let mut f = facts(Some("a.exe"), Quns::Clear);
    f.covers = false;
    let first = state.on_facts(f.clone(), &games).unwrap();
    assert!(
        first.contains("flag=false covers=false fullscreen=false"),
        "{first}"
    );
    state.on_fullscreen(true);
    let flipped = state.on_facts(f.clone(), &games).unwrap();
    assert!(
        flipped.contains("flag=true covers=false fullscreen=false"),
        "{flipped}"
    );
    assert!(
        state.on_facts(f.clone(), &games).is_none(),
        "no change, no line"
    );
    f.covers = true;
    let covered = state.on_facts(f, &games).unwrap();
    assert!(
        covered.contains("flag=true covers=true fullscreen=true"),
        "{covered}"
    );
}

#[test]
fn d3d_still_makes_an_exclusive_game_without_a_covering_check() {
    let mut f = facts(Some("a.exe"), Quns::D3dFullscreen);
    f.covers = false;
    assert_eq!(
        current_with(f, &[]),
        Situation::Game {
            exe: String::from("a.exe"),
            exclusive: true
        }
    );
}
