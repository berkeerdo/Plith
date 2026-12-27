use super::super::tests::{calls, pill_texts, running, windowed};
use crate::app::feed::hint::HINT_TIMER;
use plith_core::presence::{Hint, Island};
use plith_core::situation::{Quns, Situation};
use plith_shell::{ForegroundFacts, ShellEvent};

fn in_a_game() -> Situation {
    Situation::Game {
        exe: String::from("doom.exe"),
        exclusive: false,
    }
}

#[test]
fn the_hint_timer_ends_a_hint_in_a_game_and_clears_the_line() {
    let (mut rig, window) = windowed("hint-timer-game");
    let island = rig.app.presence.presence.on_situation(&in_a_game(), false);
    rig.app.apply_island(&island);
    assert_eq!(*rig.app.presence.presence.island(), Island::Away);

    // A hint arrives while away: the window shows and the pill already holds the line.
    let island = rig.app.presence.presence.on_toggled("doom.exe", true);
    rig.app.apply_island(&island);
    assert!(matches!(
        rig.app.presence.presence.island(),
        Island::Hint(_)
    ));
    assert_eq!(pill_texts(&rig.app), vec!["DOOM OYUN"]);
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
    assert_eq!(
        calls(&window).last().map(String::as_str),
        Some("away false")
    );
    assert!(running(&rig.timers).contains(&HINT_TIMER));

    // The production route: the shell's timer event through the app.
    rig.app.on_event(ShellEvent::Timer(HINT_TIMER));
    assert_eq!(*rig.app.presence.presence.island(), Island::Away);
    assert!(rig.app.mailbox.latest().scene.suppression.away);
    assert!(!pill_texts(&rig.app).contains(&String::from("DOOM OYUN")));
    assert!(
        rig.app
            .feed
            .as_ref()
            .unwrap()
            .idle_facts()
            .unwrap()
            .hint
            .is_none()
    );
    assert!(!running(&rig.timers).contains(&HINT_TIMER));
}

fn report(exe: Option<&str>, quns: Quns) -> ShellEvent {
    ShellEvent::Foreground(ForegroundFacts {
        exe: exe.map(String::from),
        aumid: None,
        same_monitor: true,
        covers: true,
        quns,
        report_us: 1,
    })
}

#[test]
fn hint_uses_a_fresh_exclusive_reading() {
    let (mut rig, _) = windowed("hint-fresh");
    rig.app.bind_summon_for_test();
    rig.app.settings.games.toggle("doom.exe");
    // The report says windowed; a fresh reading says exclusive: no hint, and none used up.
    rig.app.attach_quns(|| Quns::D3dFullscreen);
    rig.app.on_event(report(Some("doom.exe"), Quns::Clear));
    assert_eq!(*rig.app.island_now(), Island::Away);
    rig.app.on_event(report(None, Quns::Clear));
    assert_eq!(*rig.app.island_now(), Island::Shown);
    // Back in a window for real: straight from the desktop, the hint shows.
    rig.app.attach_quns(|| Quns::Clear);
    rig.app.on_event(report(Some("doom.exe"), Quns::Clear));
    assert_eq!(*rig.app.island_now(), Island::Hint(Hint::Open));
}

#[test]
fn click_on_the_hint_never_expands() {
    let (mut rig, _) = windowed("hint-click");
    let island = rig.app.presence.presence.on_toggled("doom.exe", true);
    rig.app.apply_island(&island);
    assert!(matches!(rig.app.island_now(), Island::Hint(_)));
    rig.app.on_event(ShellEvent::Move { x: 5.0, y: 296.0 });
    rig.app.on_event(ShellEvent::Click { x: 5.0, y: 296.0 });
    assert!(!rig.app.mailbox.latest().scene.expanded);
    assert!(matches!(rig.app.island_now(), Island::Hint(_)));
}

#[test]
fn the_hint_timer_ends_a_hint_on_the_desktop_and_clears_the_line() {
    let (mut rig, window) = windowed("hint-timer-desktop");
    let island = rig.app.presence.presence.on_toggled("doom.exe", false);
    rig.app.apply_island(&island);
    assert_eq!(pill_texts(&rig.app), vec!["DOOM OYUN DEĞİL"]);
    // Already through from the gate: the hint changes nothing on the window.
    assert!(calls(&window).is_empty());

    rig.app.on_event(ShellEvent::Timer(HINT_TIMER));
    assert_eq!(*rig.app.presence.presence.island(), Island::Shown);
    assert!(!rig.app.mailbox.latest().scene.suppression.away);
    assert!(!pill_texts(&rig.app).contains(&String::from("DOOM OYUN DEĞİL")));
    // A collapsed island the pointer has not rested on stays through after the hint.
    assert!(calls(&window).is_empty());
    assert!(!running(&rig.timers).contains(&HINT_TIMER));
}
