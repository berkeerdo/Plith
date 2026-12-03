use super::*;
use crate::app::feed::{Clock, Stamp, Timers};
use crate::services::fixture::FixtureServices;
use plith_core::lang::Lang;
use plith_core::launch::Fixture;
use plith_core::pages::Action;
use plith_core::pages::audio::PickMode;
use plith_core::scene::Scene;
use std::sync::Arc;

struct NoTimers;

impl Timers for NoTimers {
    fn set(&self, _id: usize, _ms: u32) {}
    fn kill(&self, _id: usize) {}
}

fn clock() -> Clock {
    Box::new(|| Stamp {
        year: 2026,
        month: 11,
        day: 24,
        hour: 9,
        minute: 5,
        second: 0,
        millis: 0,
    })
}

fn rig() -> (Feed, SceneMailbox) {
    let mailbox = SceneMailbox::new(Scene::default(), Arc::default());
    let feed = Feed::new(
        Box::new(FixtureServices::new(Fixture::Bare)),
        Box::new(NoTimers),
        clock(),
        Lang::Tr,
        &mailbox,
    );
    (feed, mailbox)
}

fn a_known_output(feed: &Feed) -> String {
    feed.facts().media.route.outputs[0].id.clone()
}

#[test]
fn a_click_on_the_route_opens_and_closes_the_picker() {
    let (mut feed, mailbox) = rig();
    assert_eq!(feed.route_pick(), RoutePick::Closed);
    feed.toggle_route_pick(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Open);
    feed.toggle_route_pick(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Closed);
}

#[test]
fn a_station_click_with_the_picker_closed_does_nothing() {
    let (mut feed, mailbox) = rig();
    feed.route_to(None, &mailbox);
    feed.on_wake(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Closed);
}

#[test]
fn a_route_that_took_leaves_pick_mode_and_names_the_output() {
    let (mut feed, mailbox) = rig();
    let target = a_known_output(&feed);
    feed.toggle_route_pick(&mailbox);
    feed.route_to(Some(target.clone()), &mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Open, "waits for the result");
    feed.on_wake(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Closed);
    assert_eq!(
        feed.facts().media.route.current.as_deref(),
        Some(target.as_str())
    );
}

#[test]
fn a_route_that_did_not_take_keeps_pick_mode_with_the_failure() {
    let (mut feed, mailbox) = rig();
    feed.toggle_route_pick(&mailbox);
    feed.route_to(Some("no such endpoint".into()), &mailbox);
    feed.on_wake(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Failed);
    assert_eq!(feed.facts().media.route.current, None);
}

#[test]
fn a_new_try_clears_the_failure_caption() {
    let (mut feed, mailbox) = rig();
    feed.toggle_route_pick(&mailbox);
    feed.route_to(Some("no such endpoint".into()), &mailbox);
    feed.on_wake(&mailbox);
    feed.route_to(None, &mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Open);
}

#[test]
fn ending_any_pick_closes_the_picker() {
    let (mut feed, mailbox) = rig();
    feed.toggle_route_pick(&mailbox);
    feed.set_pick(PickMode::None, &mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Closed);
}

#[test]
fn a_refused_write_makes_the_route_read_only() {
    let mailbox = SceneMailbox::new(Scene::default(), Arc::default());
    let services = FixtureServices::new(Fixture::Bare).with_route_refusal();
    let mut feed = Feed::new(
        Box::new(services),
        Box::new(NoTimers),
        clock(),
        Lang::Tr,
        &mailbox,
    );
    let target = a_known_output(&feed);
    feed.toggle_route_pick(&mailbox);
    feed.route_to(Some(target), &mailbox);
    feed.on_wake(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Failed);
    assert!(!feed.facts().media.route.available);
    feed.toggle_route_pick(&mailbox);
    assert_eq!(feed.route_pick(), RoutePick::Closed);
    let media = &feed.targets()[PageId::Media.index()];
    assert!(!media.iter().any(|t| t.action == Action::RoutePicker));
}
