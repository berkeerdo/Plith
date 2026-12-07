use super::super::tests::{Rig, open_page, rig, rig_without_sink, set_volume};
use super::{BRIEF_TIMER, OUTPUT_SETTLE_MS, settled, within_output_settle};
use crate::app::idle_facts::Idle;
use crate::services::Changes;
use plith_core::brief::{BRIEF_HOLD_MS, Brief};
use plith_core::geometry::IslandShape;
use plith_core::lang::Lang;
use plith_core::page::{PageLayer, PageLayers};
use plith_core::scene::{Scene, ShapeCell, ShapeFrame};
use plith_core::settings::change::Effects;
use plith_core::settings::{IdleLook, Settings};
use plith_core::shapes;
use std::sync::Arc;

fn frame(shape: IslandShape, previous: IslandShape) -> ShapeFrame {
    ShapeFrame {
        shape,
        previous,
        generation: 1,
        pages: PageLayers::of(&[PageLayer {
            page: 0,
            offset: 0.0,
            opacity: 1.0,
        }]),
    }
}

/// A collapsed island at rest under `look`, its drawn frame still on the rest shape, with the
/// OSD baseline taken.
fn resting(rig: Rig, look: IdleLook) -> (Rig, Arc<ShapeCell>) {
    let settings = Settings {
        look,
        ..Settings::default()
    };
    resting_with(rig, settings)
}

/// `resting` under any settings.
fn resting_with(mut rig: Rig, settings: Settings) -> (Rig, Arc<ShapeCell>) {
    rig.feed
        .set_idle(Idle::new(settings, Lang::En), &rig.mailbox);
    let cell = Arc::new(ShapeCell::default());
    let rest = rig.mailbox.latest().scene.rest;
    cell.publish(frame(rest, rest));
    rig.feed.set_shapes(Arc::clone(&cell));
    rig.feed.on_wake(&rig.mailbox);
    (rig, cell)
}

fn brief_of(rig: &Rig) -> Option<Brief> {
    rig.feed.idle_facts().and_then(|f| f.brief.clone())
}

fn brief_timer(rig: &Rig) -> Vec<Option<u32>> {
    rig.timers
        .borrow()
        .iter()
        .filter(|(id, _)| *id == BRIEF_TIMER)
        .map(|(_, ms)| *ms)
        .collect()
}

#[test]
fn level_goes_to_brief_not_sink() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    assert!(rig.shown.borrow().is_empty(), "one indicator only");
    assert!(
        matches!(brief_of(&rig), Some(Brief::Level(level)) if level.percent == 80),
        "{:?}",
        brief_of(&rig)
    );
    assert_eq!(brief_timer(&rig), vec![Some(BRIEF_HOLD_MS)]);
}

#[test]
fn held_key_no_republish() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    let mut rests = vec![rig.mailbox.latest().scene.rest];
    let mut pills = Vec::new();
    // The drawn frame stays on the rest shape: the grow has not settled, yet the brief keeps
    // every step of the held key.
    for scalar in [0.6, 0.7, 0.8] {
        set_volume(&rig, scalar);
        rig.feed.on_wake(&rig.mailbox);
        rests.push(rig.mailbox.latest().scene.rest);
        pills.push(rig.mailbox.latest().content.pill.clone());
    }
    let rest_changes = rests.windows(2).filter(|w| w[0] != w[1]).count();
    assert_eq!(rest_changes, 1, "{rests:?}");
    assert_eq!(rests.last(), Some(&shapes::BRIEF));
    assert!(
        pills[0] != pills[1] && pills[1] != pills[2],
        "three rebuilds"
    );
    assert!(
        pills
            .iter()
            .all(|p| p.size == (shapes::BRIEF.width, shapes::BRIEF.height))
    );
    assert!(rig.shown.borrow().is_empty());
    assert_eq!(brief_timer(&rig), vec![Some(BRIEF_HOLD_MS); 3]);
}

#[test]
fn open_page_goes_to_sink() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    open_page(&rig, 1);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
    assert_eq!(brief_of(&rig), None);
}

#[test]
fn expand_drops_brief_and_tick_is_harmless() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(brief_of(&rig).is_some());
    // What `expand_on` does: publish the expand, drop the brief, let the feed see the scene.
    // Its drop is defence in depth: `brief_on_scene` in `on_scene` drops the brief as well.
    open_page(&rig, 1);
    rig.feed.drop_brief(&rig.mailbox);
    rig.feed.on_scene(&rig.mailbox);
    rig.feed.on_brief_tick(&rig.mailbox);
    let scene = rig.mailbox.latest().scene;
    assert!(scene.expanded);
    assert_eq!(scene.rest, shapes::REST);
    assert_eq!(brief_of(&rig), None);
}

#[test]
fn settled_reads_the_frame() {
    assert!(!settled(None, shapes::REST));
    let mid = IslandShape {
        width: 250.0,
        ..shapes::REST
    };
    assert!(!settled(Some(frame(mid, shapes::REST)), shapes::BRIEF));
    assert!(!settled(Some(frame(mid, shapes::BRIEF)), shapes::REST));
    // The last frame of a motion: the spring snapped to the target, the step before did not.
    assert!(settled(
        Some(frame(shapes::REST, near_rest())),
        shapes::REST
    ));
    assert!(settled(
        Some(frame(shapes::REST, shapes::REST)),
        shapes::REST
    ));
    // A frame of an older motion on another shape is not settled on the new target.
    assert!(!settled(
        Some(frame(shapes::BRIEF, shapes::BRIEF)),
        shapes::REST
    ));
}

/// The step before the snap at the end of a shrink to `REST`.
fn near_rest() -> IslandShape {
    IslandShape {
        width: 200.04,
        ..shapes::REST
    }
}

#[test]
fn no_sink_still_briefs() {
    let (mut rig, _cell) = resting(rig_without_sink(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    assert!(brief_of(&rig).is_some());
}

#[test]
fn tick_shrinks_back_to_rest() {
    let (mut rig, cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    cell.publish(frame(shapes::BRIEF, shapes::BRIEF));
    rig.feed.on_brief_tick(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
    assert_eq!(brief_of(&rig), None);
    assert_eq!(brief_timer(&rig).last(), Some(&None));
    // The render thread's real last frame of the shrink: snapped to `REST`, `previous` one step
    // short. The next level grows the brief again.
    cell.publish(frame(shapes::REST, near_rest()));
    set_volume(&rig, 0.6);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty());
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
}

/// A frame part of the way from the brief back to the Karot rest shape.
fn mid_shrink() -> ShapeFrame {
    let mid = IslandShape {
        width: 260.0,
        ..shapes::REST
    };
    frame(mid, shapes::BRIEF)
}

#[test]
fn mid_shrink_level_returns_to_the_brief() {
    let (mut rig, cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    rig.feed.on_brief_tick(&rig.mailbox);
    cell.publish(mid_shrink());
    set_volume(&rig, 0.6);
    rig.feed.on_wake(&rig.mailbox);
    assert!(
        rig.shown.borrow().is_empty(),
        "no seal: the brief comes back"
    );
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    assert!(matches!(brief_of(&rig), Some(Brief::Level(level)) if level.percent == 60));
}

#[test]
fn hidden_mid_shrink_level_returns_to_the_brief() {
    let (mut rig, cell) = resting(rig(), IdleLook::Hidden);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    rig.feed.on_brief_tick(&rig.mailbox);
    let mid = IslandShape {
        width: 260.0,
        ..shapes::REST_HIDDEN
    };
    cell.publish(frame(mid, shapes::BRIEF));
    set_volume(&rig, 0.6);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty(), "no seal in Hidden either");
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
}

#[test]
fn collapse_after_a_brief_still_goes_to_seal() {
    let (mut rig, cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    rig.feed.on_brief_tick(&rig.mailbox);
    open_page(&rig, 1);
    rig.feed.on_scene(&rig.mailbox);
    let _ = rig.mailbox.update(|scene| Scene {
        expanded: false,
        ..scene
    });
    rig.feed.on_scene(&rig.mailbox);
    cell.publish(mid_shrink());
    set_volume(&rig, 0.6);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.shown.borrow().len(), 1, "a pill shrinking from a page");
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
}

#[test]
fn no_sink_seal_route_starts_no_hold() {
    let (mut rig, _cell) = resting(rig_without_sink(), IdleLook::Karot);
    // Open, the level routes to the seal, which no sink shows.
    open_page(&rig, 1);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    // Collapsed again on the settled rest frame: the next level is not held for a seal.
    let _ = rig.mailbox.update(|scene| plith_core::scene::Scene {
        expanded: false,
        ..scene
    });
    rig.feed.on_scene(&rig.mailbox);
    set_volume(&rig, 0.6);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    assert!(brief_of(&rig).is_some());
}

#[test]
fn hint_wins_over_a_brief() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    rig.feed.set_hint(Some("A IS A GAME".into()), &rig.mailbox);
    let facts = rig.feed.idle_facts().expect("idle facts");
    assert_eq!(facts.hint.as_deref(), Some("A IS A GAME"));
    assert_eq!(facts.brief, None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
    assert_eq!(brief_timer(&rig).last(), Some(&None));
    // The tick that was armed for the brief changes nothing.
    rig.feed.on_brief_tick(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
}

#[test]
fn hidden_look_shows_levels_on_the_island() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Hidden);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty(), "no seal: one indicator");
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    assert!(
        matches!(brief_of(&rig), Some(Brief::Level(level)) if level.percent == 80),
        "{:?}",
        brief_of(&rig)
    );
    rig.feed.on_brief_tick(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);
}

#[test]
fn hidden_held_key_keeps_one_brief() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Hidden);
    let mut rests = vec![rig.mailbox.latest().scene.rest];
    for scalar in [0.6, 0.7] {
        set_volume(&rig, scalar);
        rig.feed.on_wake(&rig.mailbox);
        rests.push(rig.mailbox.latest().scene.rest);
    }
    let rest_changes = rests.windows(2).filter(|w| w[0] != w[1]).count();
    assert_eq!(rest_changes, 1, "{rests:?}");
    assert_eq!(rests.last(), Some(&shapes::BRIEF));
    assert!(rig.shown.borrow().is_empty());
    assert!(matches!(brief_of(&rig), Some(Brief::Level(level)) if level.percent == 70));
}

#[test]
fn switching_to_hidden_ends_the_brief() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(brief_of(&rig).is_some());
    let hidden = Settings {
        look: IdleLook::Hidden,
        ..Settings::default()
    };
    let effects = Effects {
        pill: true,
        ..Effects::default()
    };
    rig.feed
        .apply_settings(&hidden, Lang::En, effects, &rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);
}

/// A resting Karot island whose media briefs are `on`, with "First" playing on output "a".
fn resting_media(on: bool) -> Rig {
    let mut settings = Settings::default();
    settings.display.brief_media = on;
    resting_media_with(settings)
}

/// `resting_media` under any settings.
fn resting_media_with(settings: Settings) -> Rig {
    let mut rig = rig();
    {
        let mut facts = rig.facts.borrow_mut();
        facts.media.has_session = true;
        facts.media.playing = true;
        facts.media.title = "First".to_string();
        facts.audio.default_id = Some("a".to_owned());
    }
    rig.feed.on_wake(&rig.mailbox);
    let (rig, _cell) = resting_with(rig, settings);
    assert_eq!(brief_of(&rig), None);
    rig
}

#[test]
fn hidden_track_change_grows_the_sliver() {
    let settings = Settings {
        look: IdleLook::Hidden,
        ..Settings::default()
    };
    let mut rig = resting_media_with(settings);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);
    next_track(&mut rig, "Second");
    assert!(
        matches!(brief_of(&rig), Some(Brief::Track { ref title, .. }) if title == "Second"),
        "{:?}",
        brief_of(&rig)
    );
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    rig.feed.on_brief_tick(&rig.mailbox);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST_HIDDEN);
}

fn next_track(rig: &mut Rig, title: &str) {
    title.clone_into(&mut rig.facts.borrow_mut().media.title);
    rig.drained.set(Changes::MEDIA);
    rig.feed.on_wake(&rig.mailbox);
}

#[test]
fn media_briefs_off_drop_track_and_output() {
    let mut rig = resting_media(false);
    next_track(&mut rig, "Second");
    assert_eq!(brief_of(&rig), None);
    rig.facts.borrow_mut().audio.default_id = Some("b".to_owned());
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
    // The new device's own volume still settles silently, as with the brief on.
    set_volume(&rig, 0.3);
    rig.feed.on_wake(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    assert!(rig.shown.borrow().is_empty());
}

#[test]
fn media_briefs_off_keep_levels() {
    let mut settings = Settings::default();
    settings.display.brief_media = false;
    let (mut rig, _cell) = resting_with(rig(), settings);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(matches!(brief_of(&rig), Some(Brief::Level(_))));
}

#[test]
fn turning_media_briefs_off_keeps_the_shown_one() {
    let mut rig = resting_media(true);
    next_track(&mut rig, "Second");
    assert!(matches!(brief_of(&rig), Some(Brief::Track { .. })));
    let mut off = Settings::default();
    off.display.brief_media = false;
    let effects = Effects {
        brief: true,
        ..Effects::default()
    };
    rig.feed
        .apply_settings(&off, Lang::En, effects, &rig.mailbox);
    assert!(matches!(brief_of(&rig), Some(Brief::Track { .. })));
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
    rig.feed.on_brief_tick(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    next_track(&mut rig, "Third");
    assert_eq!(brief_of(&rig), None);
}

#[test]
fn track_change_shows_a_brief() {
    let mut rig = rig();
    {
        let mut facts = rig.facts.borrow_mut();
        facts.media.has_session = true;
        facts.media.playing = true;
        facts.media.title = "First".to_string();
    }
    // Without the idle model the island shows nothing: the fixture's track to "First" drops.
    rig.feed.on_wake(&rig.mailbox);
    let (mut rig, _cell) = resting(rig, IdleLook::Karot);
    assert_eq!(brief_of(&rig), None);
    rig.facts.borrow_mut().media.title = "Second".to_string();
    rig.drained.set(Changes::MEDIA);
    rig.feed.on_wake(&rig.mailbox);
    assert!(
        matches!(brief_of(&rig), Some(Brief::Track { ref title, .. }) if title == "Second"),
        "{:?}",
        brief_of(&rig)
    );
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::BRIEF);
}

#[test]
fn suppression_drops_the_brief_and_the_tick_is_harmless() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(brief_of(&rig).is_some());
    let _ = rig.mailbox.update(|scene| plith_core::scene::Scene {
        suppression: plith_core::scene::Suppression {
            away: true,
            ..Default::default()
        },
        ..scene
    });
    rig.feed.on_scene(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
    assert_eq!(brief_timer(&rig).last(), Some(&None));
    // The tick that was armed for the brief changes nothing.
    rig.feed.on_brief_tick(&rig.mailbox);
    assert_eq!(brief_of(&rig), None);
    assert_eq!(rig.mailbox.latest().scene.rest, shapes::REST);
}

#[test]
fn a_cleared_sink_starts_no_seal_hold() {
    let (mut rig, _cell) = resting(rig(), IdleLook::Karot);
    // The OSD side went off: a level routed to the seal shows nowhere and holds nothing.
    rig.feed.clear_osd();
    open_page(&rig, 1);
    set_volume(&rig, 0.8);
    rig.feed.on_wake(&rig.mailbox);
    assert!(rig.shown.borrow().is_empty());
    let _ = rig.mailbox.update(|scene| plith_core::scene::Scene {
        expanded: false,
        ..scene
    });
    rig.feed.on_scene(&rig.mailbox);
    set_volume(&rig, 0.6);
    rig.feed.on_wake(&rig.mailbox);
    assert!(brief_of(&rig).is_some());
}

#[test]
fn level_right_after_an_output_brief_is_dropped() {
    let mut rig = rig();
    rig.facts.borrow_mut().audio.default_id = Some("a".to_owned());
    rig.feed.on_wake(&rig.mailbox);
    let (mut rig, _cell) = resting(rig, IdleLook::Karot);
    assert_eq!(brief_of(&rig), None);
    rig.facts.borrow_mut().audio.default_id = Some("b".to_owned());
    rig.feed.on_wake(&rig.mailbox);
    assert!(matches!(brief_of(&rig), Some(Brief::Output { .. })));
    // The new device's own volume arrives in the next drain: no level brief, no seal.
    set_volume(&rig, 0.3);
    rig.feed.on_wake(&rig.mailbox);
    assert!(matches!(brief_of(&rig), Some(Brief::Output { .. })));
    assert!(rig.shown.borrow().is_empty());
}

#[test]
fn output_settle_window_is_300_ms() {
    assert!(!within_output_settle(None, 1000));
    assert!(within_output_settle(Some(1000), 1000));
    assert!(within_output_settle(Some(1000), 1299));
    assert!(!within_output_settle(Some(1000), 1000 + OUTPUT_SETTLE_MS));
    assert!(!within_output_settle(Some(1000), 5000));
}
