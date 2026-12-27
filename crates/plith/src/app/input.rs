//! Pointer input on the UI thread: clicks become page actions through the services, and the
//! pointer leaving the open island collapses it after a delay.

use super::feed::{COLLAPSE_TIMER, Feed};
use super::state::App;
use plith_core::demo::DemoStep;
use plith_core::hotkey::HotkeyId;
use plith_core::input::{ClickResult, route_click, toggle_pick};
use plith_core::page::PageLayers;
use plith_core::pages::audio::PickMode;
use plith_core::pages::media::RoutePick;
use plith_core::pages::{Action, HitTarget, PAGE_COUNT, PageId};
use plith_core::scene::{Scene, SceneMailbox};
use plith_core::settings::change::SettingChange;
use plith_core::settings::display::{CollapseDelay, RestDelay};
use std::time::Duration;

impl App {
    /// The collapse delay from the settings, in milliseconds (the UI timer period).
    pub(super) fn collapse_ms(&self) -> u32 {
        self.settings.display.collapse.ms()
    }

    /// A click at `(x, y)` island DIP: expands a collapsed island, runs the action of the page
    /// target under it, or does nothing on empty page space. A click queued before the window
    /// went away, or one that reaches a hint, is dropped: it never opens the island over a game.
    pub(super) fn on_click(&mut self, x: f64, y: f64) {
        self.forget_wagon_press();
        if self.input_blocked() || self.gate_drops_click() {
            return;
        }
        let expanded = self.mailbox.latest().scene.expanded;
        let layers = self
            .shapes
            .latest()
            .map_or_else(PageLayers::empty, |frame| frame.pages);
        let none: [Vec<HitTarget>; PAGE_COUNT] = Default::default();
        let targets = self.feed.as_ref().map_or(&none, Feed::targets);
        match route_click(expanded, &layers, targets, x, y) {
            ClickResult::Expand => self.expand(),
            ClickResult::Action(Action::Tab(page)) => self.turn_to(page),
            ClickResult::Action(Action::Look(look)) => self.on_look(look),
            ClickResult::Action(Action::OpenSettings) => self.on_open_settings(),
            ClickResult::Action(action) => {
                if let Some(feed) = self.feed.as_mut() {
                    dispatch(feed, &self.mailbox, action);
                }
            }
            ClickResult::Nothing => {}
        }
    }

    /// Opens the island with the pages brought up to date first: on the welcome view, or on the
    /// page shown last when the settings say so.
    pub(super) fn expand(&mut self) {
        let page = self
            .feed
            .as_ref()
            .and_then(Feed::open_page)
            .or_else(|| self.last_page());
        self.expand_on(page);
    }

    /// Opens the island (on `page`, when given) with the pages brought up to date first, in
    /// one scene publish after the content publish. Opening on another page ends a pick.
    pub(super) fn expand_on(&mut self, page: Option<PageId>) {
        self.cancel_collapse();
        self.presence_opened();
        if let Some(feed) = &mut self.feed {
            if page.is_some_and(|p| p != PageId::Audio) {
                feed.set_pick(PickMode::None, &self.mailbox);
            }
            feed.flush(&self.mailbox);
        }
        let _ = self.mailbox.update(|scene| Scene {
            expanded: true,
            page: page.map_or(scene.page, PageId::index),
            ..scene
        });
        // After the expand publish: the brief's shrink is never aimed on its own.
        if let Some(feed) = &mut self.feed {
            feed.drop_brief(&self.mailbox);
        }
        self.page_shown();
        self.scene_changed();
        self.reset_gate();
    }

    /// Tells the feed which page the island shows now.
    fn page_shown(&mut self) {
        let shown = PageId::from_index(self.mailbox.latest().scene.page);
        if let (Some(page), Some(feed)) = (shown, self.feed.as_mut()) {
            feed.page_shown(page);
        }
    }

    /// Applies the demo's queued scene steps through the click paths: expand and page steps
    /// flush before they publish, as a click does.
    pub(super) fn apply_demo_steps(&mut self) {
        let steps: Vec<DemoStep> = match &self.demo {
            Some(rx) => rx.try_iter().collect(),
            None => return,
        };
        for step in steps {
            match step {
                // A demo expands on the page shown, so its measurements stay comparable.
                DemoStep::Expand => self.expand_on(None),
                DemoStep::Page(index) => {
                    let Some(page) = PageId::from_index(index) else {
                        continue;
                    };
                    if self.mailbox.latest().scene.expanded {
                        self.turn_to(page);
                    } else {
                        self.expand_on(Some(page));
                    }
                }
                DemoStep::Collapse => self.collapse_now(),
                DemoStep::Leave => self.on_leave(),
                // A probing run has no saver, so the change stays in this run.
                DemoStep::Delay(ms) => self.change(SettingChange::Collapse(
                    CollapseDelay::nearest(i64::from(ms)),
                )),
                DemoStep::RestDelay(ms) => {
                    self.change(SettingChange::Rest(RestDelay::nearest(i64::from(ms))));
                }
                // The game steps feed the same handlers a shell event reaches.
                // The shell's foreground report after a flip is not scripted: classify here.
                DemoStep::Fullscreen(on) => {
                    self.situation_fullscreen(on);
                    self.situation_reclassify();
                }
                DemoStep::Foreground(exe) => {
                    let facts = self.situation.demo_foreground(exe);
                    self.situation_foreground(facts);
                }
                DemoStep::Quns(quns) => {
                    let facts = self.situation.demo_quns(quns);
                    self.situation_foreground(facts);
                }
                // The feed polls right after the steps in the same wake, and the fixture marks its
                // own change, so the new level reaches the brief without an extra wake.
                DemoStep::Volume(percent) => {
                    if let Some(feed) = self.feed.as_mut() {
                        feed.services().set_volume(percent);
                    }
                }
                DemoStep::Summon => self.on_hotkey(HotkeyId::Summon),
                DemoStep::Rest(on) => self.demo_rest(on),
                DemoStep::Film(step) => self.demo_film(step),
                DemoStep::Wait(_) | DemoStep::Content(_) => {}
            }
        }
    }

    /// Turns to `page`; leaving the audio page ends a pick.
    pub(super) fn turn_to(&mut self, page: PageId) {
        if let (true, Some(feed)) = (page != PageId::Audio, self.feed.as_mut()) {
            feed.set_pick(PickMode::None, &self.mailbox);
        }
        if let (true, Some(feed)) = (page != PageId::Media, self.feed.as_mut()) {
            feed.set_route_pick(RoutePick::Closed, &self.mailbox);
        }
        let _ = self.mailbox.update(|scene| Scene {
            page: page.index(),
            ..scene
        });
        self.page_shown();
        self.scene_changed();
    }

    /// The pointer moved inside the island shape. A shown collapsed island restarts a finished
    /// title scroll. An open island showing the welcome view reads the hour under the pointer
    /// as the probe. No timer, no hover-open. Nothing while away or while a hint shows.
    pub(super) fn on_move(&mut self, x: f64, y: f64) {
        if self.input_blocked() {
            return;
        }
        let scene = self.mailbox.latest().scene;
        if !scene.expanded {
            if let (false, Some(feed)) = (scene.suppression.any(), self.feed.as_mut()) {
                feed.hover_pill(&self.mailbox);
            }
            return;
        }
        if scene.page != PageId::Welcome.index() {
            return;
        }
        if let Some(feed) = self.feed.as_mut() {
            feed.move_probe(x, y, &self.mailbox);
        }
    }

    /// The pointer left the window: the probe ends, and an open island starts the collapse
    /// delay.
    pub(super) fn on_leave(&mut self) {
        if let Some(feed) = self.feed.as_mut()
            && feed.probe().is_some()
        {
            feed.set_probe(None, &self.mailbox);
        }
        if !self.mailbox.latest().scene.expanded {
            return;
        }
        self.collapse.leave((self.now)());
        let ms = self.collapse_ms();
        if let Some(feed) = &self.feed {
            feed.timers().set(COLLAPSE_TIMER, ms);
        }
    }

    /// The pointer is back: no collapse.
    pub(super) fn on_enter(&mut self) {
        self.cancel_collapse();
    }

    pub(super) fn cancel_collapse(&mut self) {
        if self.collapse.leave_at.is_none() {
            return;
        }
        self.collapse.enter();
        if let Some(feed) = &self.feed {
            feed.timers().kill(COLLAPSE_TIMER);
        }
    }

    /// The collapse timer ticked. Stray ticks (the pointer came back) stop it; an early tick
    /// waits for the rest of the delay; a due tick collapses an expanded island (a hidden one
    /// too: it then shows collapsed when the suppression ends) and ends a pick.
    pub(super) fn on_collapse_tick(&mut self) {
        let now = (self.now)();
        let delay = self.settings.display.collapse.secs();
        let remaining = self.collapse.remaining(now, delay);
        let due = self.collapse.due(now, delay);
        let Some(feed) = self.feed.as_mut() else {
            return;
        };
        if let (Some(left), false) = (remaining, due) {
            // Allowed: `left` is below the delay, at most 5 s.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let ms = (left * 1000.0).ceil().max(1.0) as u32;
            feed.timers().set(COLLAPSE_TIMER, ms);
            return;
        }
        feed.timers().kill(COLLAPSE_TIMER);
        let Some(left_at) = self.collapse.leave_at else {
            return;
        };
        self.log.line(&format!(
            "collapse: after {:.0} ms (delay {} ms)",
            (now - left_at) * 1000.0,
            self.collapse_ms()
        ));
        self.collapse.enter();
        self.collapse_now();
    }

    /// Collapses an expanded island now and ends a pick; a summoned island then goes away.
    pub(super) fn collapse_now(&mut self) {
        if !self.mailbox.latest().scene.expanded {
            return;
        }
        if let Some(feed) = self.feed.as_mut() {
            feed.set_pick(PickMode::None, &self.mailbox);
            feed.clear_probe();
        }
        let _ = self.mailbox.update(|scene| Scene {
            expanded: false,
            ..scene
        });
        self.scene_changed();
        self.reset_gate();
        self.presence_collapsed();
    }
}

pub(super) mod drag;
mod quick;

#[cfg(test)]
mod drag_tests;

#[cfg(test)]
mod tests;

/// Runs a page action other than a tab: pick mode changes on the feed, writes through the
/// services (instant on the fixture, on the writes thread for the hardware).
fn dispatch(feed: &mut Feed, mailbox: &SceneMailbox, action: Action) {
    match action {
        Action::PickSource(source) => {
            let next = toggle_pick(feed.pick(), source);
            feed.set_pick(next, mailbox);
        }
        Action::PickOutput(bus) => {
            // A pick made in another mixer edition ends without a write.
            if let Some(strip) = feed.route_source() {
                feed.services().toggle_route(strip, bus);
            }
            feed.set_pick(PickMode::None, mailbox);
        }
        Action::CancelPick => feed.set_pick(PickMode::None, mailbox),
        Action::ShelfRemove(index) => {
            feed.shelf_remove(index, mailbox);
        }
        Action::ShelfClear => {
            feed.shelf_clear(mailbox);
        }
        Action::ShelfUndo => {
            feed.shelf_undo(mailbox);
        }
        Action::RoutePicker => feed.toggle_route_pick(mailbox),
        Action::RouteTo(endpoint) => feed.route_to(endpoint, mailbox),
        Action::OpenMixerSettings => super::feed::open_volume_mixer(),
        Action::SetDefaultEndpoint(id) => feed.services().set_default_endpoint(&id),
        Action::ToggleMic => feed.services().toggle_mic(),
        Action::SetVolume(percent) => feed.services().set_volume(percent),
        Action::SetBrightness(percent) => feed.services().set_brightness(percent),
        Action::PlayPause => feed.services().play_pause(),
        Action::Next => feed.services().next(),
        Action::Previous => feed.services().previous(),
        Action::Seek(fraction) => {
            // No session, or a track with no length: nothing to scale the fraction by.
            let Some(timeline) = feed.facts().media.timeline.filter(|t| t.duration_s > 0.0) else {
                return;
            };
            let seconds = timeline.duration_s * fraction.clamp(0.0, 1.0);
            if let Ok(position) = Duration::try_from_secs_f64(seconds) {
                feed.services().seek(position);
            }
        }
        // `hit` resolves the rulers and the app handles tabs before dispatch.
        Action::Tab(_)
        | Action::Look(_)
        | Action::OpenSettings
        | Action::ShelfWagon(_)
        | Action::SeekRuler(_)
        | Action::BrightnessRuler(_)
        | Action::VolumeRuler(_) => {}
    }
}
