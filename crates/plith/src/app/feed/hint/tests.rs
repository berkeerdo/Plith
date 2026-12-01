use super::super::tests::{rig, set_volume};
use super::HINT_TIMER;
use crate::app::idle_facts::Idle;
use plith_core::lang::Lang;
use plith_core::presence::HINT_MS;
use plith_core::scene::{Scene, Suppression};
use plith_core::settings::{IdleLook, Settings};
use plith_core::shapes;

fn hidden() -> Idle {
    let settings = Settings {
        look: IdleLook::Hidden,
        ..Settings::default()
    };
    Idle::new(settings, Lang::En)
}

fn hint_calls(rig: &super::super::tests::Rig) -> Vec<Option<u32>> {
    rig.timers
        .borrow()
        .iter()
        .filter(|(id, _)| *id == HINT_TIMER)
        .map(|(_, ms)| *ms)
        .collect()
}

#[test]
fn hint_timer_clears_line() {
    let mut rig = rig();
    rig.feed.set_idle(hidden(), &rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);

    rig.feed
        .set_hint(Some("OPEN WITH CTRL+B".into()), &rig.mailbox);
    let facts = rig.feed.idle_facts().expect("idle facts");
    assert_eq!(facts.hint.as_deref(), Some("OPEN WITH CTRL+B"));
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
    assert_eq!(hint_calls(&rig), vec![Some(HINT_MS)]);

    // The app's presence ends a hint (the production route is tested in `app::presence`).
    rig.feed.set_hint(None, &rig.mailbox);
    assert_eq!(rig.feed.idle_facts().expect("idle facts").hint, None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);
    assert_eq!(hint_calls(&rig), vec![Some(HINT_MS), None]);
}

fn pill_texts(rig: &super::super::tests::Rig) -> Vec<String> {
    rig.mailbox
        .latest()
        .content
        .pill
        .nodes
        .iter()
        .filter_map(|n| match n {
            plith_core::draw::Node::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn set_away(rig: &super::super::tests::Rig, away: bool) {
    let _ = rig.mailbox.update(|scene| Scene {
        suppression: Suppression {
            away,
            ..scene.suppression
        },
        ..scene
    });
}

#[test]
fn a_hint_set_while_away_is_on_the_pill_when_away_clears() {
    let mut rig = rig();
    rig.feed.set_idle(hidden(), &rig.mailbox);
    set_away(&rig, true);
    rig.feed
        .set_hint(Some("OPEN WITH CTRL+B".into()), &rig.mailbox);
    // Un-suppress as `apply_island` does, then the feed hears the scene change.
    set_away(&rig, false);
    rig.feed.on_scene(&rig.mailbox);
    assert_eq!(pill_texts(&rig), vec!["OPEN WITH CTRL+B"]);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
}

#[test]
fn a_second_hint_arms_the_timer_again() {
    let mut rig = rig();
    rig.feed.set_idle(hidden(), &rig.mailbox);
    rig.feed.set_hint(Some("A IS A GAME".into()), &rig.mailbox);
    rig.feed.set_hint(Some("A IS A GAME".into()), &rig.mailbox);
    assert_eq!(hint_calls(&rig), vec![Some(HINT_MS), Some(HINT_MS)]);
    rig.feed.set_hint(None, &rig.mailbox);
    assert_eq!(hint_calls(&rig).last(), Some(&None));
}

#[test]
fn away_island_still_feeds_osd() {
    let mut rig = rig();
    rig.feed.on_wake(&rig.mailbox);
    let _ = rig.mailbox.update(|scene| Scene {
        suppression: Suppression {
            away: true,
            ..scene.suppression
        },
        ..scene
    });
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
}
