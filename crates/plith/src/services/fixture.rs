//! `--fixture`: the mock's data instead of the hardware. Its writes change the fixture only,
//! and its levels come from a deterministic generator.

use super::{Changes, Facts, LevelSource, Levels, Services};
use plith_core::app_route::stations::Output;
use plith_core::draw::{ArtPixels, SeekTimeline};
use plith_core::launch::Fixture;
use plith_core::pages::audio::{AudioFacts, MicFacts};
use plith_core::pages::derive;
use plith_core::pages::fixtures;
use plith_core::pages::media::{MediaFacts, RouteFacts, route_output_text};
use plith_core::pages::system::{self, SystemFacts};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant, SystemTime};

pub mod idle;
mod tick;
pub use tick::{TICK, Ticker};

/// The fixture microphone.
const MIC_NAME: &str = "SHURE MV7";

/// Levels at `t` seconds: a slow sine per strip and bus around a third of full scale, silent
/// on a muted strip. Deterministic, so tests can pin it.
#[must_use]
pub fn fixture_levels(muted: &[bool], buses: usize, t: f64) -> Levels {
    let wave = |i: usize, base: f64, swing: f64| {
        // Allowed: indices are tiny, exact in f64.
        #[allow(clippy::cast_precision_loss)]
        let phase = t * 2.3 + i as f64 * 1.1;
        let side = |p: f64| {
            // Allowed: the value stays within 0.05..0.6.
            #[allow(clippy::cast_possible_truncation)]
            let level = (base + swing * p.sin()) as f32;
            level
        };
        [side(phase), side(phase + 0.6)]
    };
    Levels {
        strips: muted
            .iter()
            .enumerate()
            .map(|(i, m)| if *m { [0.0, 0.0] } else { wave(i, 0.3, 0.25) })
            .collect(),
        buses: (0..buses).map(|i| wave(i + 8, 0.35, 0.2)).collect(),
    }
}

/// What a content variant swaps: everything the fixture shows besides the levels.
#[derive(Clone)]
struct Content {
    audio: AudioFacts,
    media: MediaFacts,
    brightness: Option<(String, u8)>,
    art: Arc<ArtPixels>,
}

/// The mock's data as a service.
pub struct FixtureServices {
    launched: Content,
    variants: Option<Receiver<u8>>,
    /// Ticks from the [`Ticker`], each a republish of every reading (see [`Self::tick`]).
    ticks: Option<Receiver<()>>,
    /// The ticker thread, stopped with the services.
    ticker: Option<Ticker>,
    shown: u8,
    audio: AudioFacts,
    media: MediaFacts,
    brightness: Option<(String, u8)>,
    art: Arc<ArtPixels>,
    pending: Changes,
    /// The output the playing app is routed to; `None` follows the default.
    route_current: Option<String>,
    /// The next route write fails and ends routing for the run (as a refused Windows write).
    route_refuse: bool,
    /// Whether routing is still offered.
    route_available: bool,
    /// A route write result nobody took yet.
    route_result: Option<bool>,
    origin: Instant,
    wake: Option<Box<dyn Fn()>>,
    calls: Option<Rc<RefCell<Calls>>>,
}

/// The pin and brightness writes the fixture saw, for tests.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Calls {
    /// Every `set_output_pin` argument, in order.
    pub pins: Vec<Option<String>>,
    /// Every `set_brightness` argument, in order.
    pub brightness: Vec<u8>,
    /// When set, `set_brightness` records the call but does not apply it (a slow readback).
    pub hold: bool,
    /// How often the route was asked again.
    pub route_refreshes: usize,
}

impl FixtureServices {
    /// The fixture `kind`; the media timeline starts now.
    #[must_use]
    pub fn new(kind: Fixture) -> Self {
        let windows = fixtures::no_voicemeeter();
        let vm = match kind {
            Fixture::Banana => fixtures::banana().vm,
            Fixture::Potato => fixtures::potato().vm,
            Fixture::Bare => None,
        };
        let audio = AudioFacts {
            vm,
            mic: Some(MicFacts {
                name: MIC_NAME.to_string(),
                muted: false,
            }),
            ..windows
        };
        let mut media = fixtures::media_playing();
        if let Some(timeline) = media.timeline.as_mut() {
            timeline.stamp = SystemTime::now();
        }
        let brightness = fixtures::system().brightness;
        let art = Arc::new(fixtures::art());
        Self {
            launched: Content {
                audio: audio.clone(),
                media: media.clone(),
                brightness: brightness.clone(),
                art: Arc::clone(&art),
            },
            variants: None,
            ticks: None,
            ticker: None,
            shown: 0,
            audio,
            media,
            brightness,
            art,
            pending: Changes::NONE,
            route_current: None,
            route_result: None,
            route_refuse: false,
            route_available: true,
            origin: Instant::now(),
            wake: None,
            calls: None,
        }
    }

    /// Sets the first display's level, or removes the display with `None`.
    #[cfg(test)]
    #[must_use]
    pub fn with_brightness(self, level: Option<u8>) -> Self {
        let name = fixtures::system()
            .brightness
            .map_or_else(String::new, |b| b.0);
        Self {
            brightness: level.map(|l| (name, l)),
            ..self
        }
    }

    /// Records the pin and brightness writes into `calls`.
    #[cfg(test)]
    #[must_use]
    pub fn with_calls(self, calls: Rc<RefCell<Calls>>) -> Self {
        Self {
            calls: Some(calls),
            ..self
        }
    }

    /// The next route write fails the way a refused Windows write does: routing ends for the run.
    #[cfg(test)]
    #[must_use]
    pub fn with_route_refusal(self) -> Self {
        Self {
            route_refuse: true,
            ..self
        }
    }

    /// Calls `wake` after every write that changed something.
    #[must_use]
    pub fn with_waker(self, wake: Box<dyn Fn()>) -> Self {
        Self {
            wake: Some(wake),
            ..self
        }
    }

    /// Takes content variant requests from `variants` on every drain (see [`Self::switch`]).
    #[must_use]
    pub fn with_content(self, variants: Receiver<u8>) -> Self {
        Self {
            variants: Some(variants),
            ..self
        }
    }

    /// Takes ticks from `ticks` on every drain (see [`Self::tick`]).
    #[must_use]
    pub fn with_ticks(self, ticks: Receiver<()>) -> Self {
        Self {
            ticks: Some(ticks),
            ..self
        }
    }

    /// Keeps `ticker` running until the services stop.
    #[must_use]
    pub fn with_ticker(self, ticker: Ticker) -> Self {
        Self {
            ticker: Some(ticker),
            ..self
        }
    }

    /// The content of variant `n`: 0 the fixture as launched, 1 the next track with new art,
    /// 2 a route toggled and one source muted, 3 the brightness changed. `None` for any other.
    fn variant(&self, n: u8) -> Option<Content> {
        let mut content = self.launched.clone();
        match n {
            0 => {}
            1 => {
                let mut next = fixtures::media_next();
                next.output.clone_from(&content.media.output);
                if let Some(timeline) = next.timeline.as_mut() {
                    timeline.stamp = SystemTime::now();
                }
                content.media = next;
                content.art = Arc::new(fixtures::art_next());
            }
            2 => {
                let vm = content.audio.vm.as_mut()?;
                let strip = vm.strips.get_mut(2)?;
                strip.routes.resize(vm.buses.len(), false);
                let bus = strip.routes.len().checked_sub(1)?;
                strip.routes[bus] = !strip.routes[bus];
                vm.strips.get_mut(3)?.muted = true;
            }
            3 => content.brightness.as_mut()?.1 = 35,
            _ => return None,
        }
        Some(content)
    }

    /// Switches to variant `n` and marks what differs; an unknown or already shown variant
    /// changes nothing.
    fn switch(&mut self, n: u8) {
        if n == self.shown {
            return;
        }
        let Some(next) = self.variant(n) else { return };
        self.shown = n;
        self.apply(next);
    }

    /// One tick, as a service polling at rest: every reading is sent again, equal except the
    /// brightness, which moves by one percent and back. Only what differs is marked, so the
    /// tick changes the system page and never the pill.
    fn tick(&mut self) {
        let Some((name, level)) = self.brightness.clone() else {
            return;
        };
        let nudged = if level % 2 == 1 || level == 100 {
            level - 1
        } else {
            level + 1
        };
        self.apply(Content {
            audio: self.audio.clone(),
            media: self.media.clone(),
            brightness: Some((name, nudged)),
            art: Arc::clone(&self.art),
        });
    }

    /// Shows `next` and marks what differs from the content shown.
    fn apply(&mut self, next: Content) {
        let mut changes = Changes::NONE;
        if next.audio != self.audio {
            changes |= Changes::AUDIO;
        }
        if next.media != self.media || next.art.id != self.art.id {
            changes |= Changes::MEDIA;
        }
        if next.brightness != self.brightness {
            changes |= Changes::SYSTEM;
        }
        (self.audio, self.media) = (next.audio, next.media);
        (self.brightness, self.art) = (next.brightness, next.art);
        if changes.any() {
            self.mark(changes);
        }
    }

    /// Records a change and wakes the UI thread, as a real service would.
    fn mark(&mut self, changes: Changes) {
        self.pending |= changes;
        if let Some(wake) = &self.wake {
            wake();
        }
    }

    /// Seconds since the fixture started: the one time origin of its levels and facts.
    fn now_s(&self) -> f64 {
        self.origin.elapsed().as_secs_f64()
    }

    /// The muted flag of every strip.
    fn muted(&self) -> Vec<bool> {
        self.audio
            .vm
            .as_ref()
            .map(|vm| vm.strips.iter().map(|s| s.muted).collect())
            .unwrap_or_default()
    }

    /// The number of buses, 0 without a mixer.
    fn buses(&self) -> usize {
        self.audio.vm.as_ref().map_or(0, |vm| vm.buses.len())
    }

    /// The levels at `t` seconds; `None` without a mixer.
    fn levels_at(&self, t: f64) -> Option<Levels> {
        self.audio.vm.as_ref()?;
        Some(fixture_levels(&self.muted(), self.buses(), t))
    }

    /// Changes the media timeline as of now and marks the media changed.
    fn move_media(&mut self, change: impl FnOnce(&mut MediaFacts, SeekTimeline) -> SeekTimeline) {
        if let Some(timeline) = self.media.timeline {
            let current = derive::rebase(timeline, SystemTime::now());
            self.media.timeline = Some(change(&mut self.media, current));
            self.mark(Changes::MEDIA);
        }
    }
}

impl Services for FixtureServices {
    fn drain(&mut self) -> Changes {
        let asked: Vec<u8> = self.variants.iter().flat_map(Receiver::try_iter).collect();
        for n in asked {
            self.switch(n);
        }
        let ticks = self.ticks.iter().flat_map(Receiver::try_iter).count();
        for _ in 0..ticks {
            self.tick();
        }
        std::mem::take(&mut self.pending)
    }

    /// The levels the render thread draws and the mixer's signal flags both read
    /// the fixture's own clock.
    fn facts(&self) -> Facts {
        let mut audio = self.audio.clone();
        if let (Some(vm), Some(levels)) = (audio.vm.as_mut(), self.levels_at(self.now_s())) {
            vm.signal = levels
                .strips
                .iter()
                .map(|peaks| derive::any_signal(std::slice::from_ref(peaks)))
                .collect();
        }
        let pill = derive::pill_facts(&audio, self.media.playing);
        let mut media = self.media.clone();
        let output = (!pill.output.is_empty()).then(|| pill.output.clone());
        media.route = RouteFacts {
            available: self.route_available,
            found: media.has_session,
            current: self.route_current.clone(),
            outputs: audio
                .endpoints
                .iter()
                .map(|e| Output {
                    id: e.id.clone(),
                    label: e.name.clone(),
                })
                .collect(),
        };
        media.output = route_output_text(&media.route, output);
        let system = SystemFacts {
            brightness: self.brightness.clone(),
            mic: self.audio.mic.as_ref().map(|m| system::MicFacts {
                name: derive::mic_caption(&m.name, self.audio.vm.is_some()),
                muted: m.muted,
            }),
            mic_bus: self.audio.vm.as_ref().and_then(derive::mic_bus),
        };
        Facts {
            audio,
            art: media.art.map(|_| Arc::clone(&self.art)),
            media,
            system,
            pill,
        }
    }

    fn level_source(&self) -> LevelSource {
        let (muted, buses, origin) = (self.muted(), self.buses(), self.origin);
        let mixer = self.audio.vm.is_some();
        Box::new(move || {
            mixer.then(|| fixture_levels(&muted, buses, origin.elapsed().as_secs_f64()))
        })
    }

    fn set_default_endpoint(&mut self, id: &str) {
        let known = self.audio.endpoints.iter().any(|e| e.id == id);
        if known && self.audio.default_id.as_deref() != Some(id) {
            self.audio.default_id = Some(id.to_string());
            self.mark(Changes::AUDIO);
        }
    }

    fn toggle_route(&mut self, strip: usize, bus: usize) {
        let Some(vm) = self.audio.vm.as_mut() else {
            return;
        };
        let buses = vm.buses.len();
        let Some(strip) = vm.strips.get_mut(strip) else {
            return;
        };
        if bus >= buses {
            return;
        }
        strip.routes.resize(buses, false);
        strip.routes[bus] = !strip.routes[bus];
        self.mark(Changes::AUDIO);
    }

    fn toggle_mic(&mut self) {
        if let Some(mic) = self.audio.mic.as_mut() {
            mic.muted = !mic.muted;
            self.mark(Changes::AUDIO);
        }
    }

    fn set_volume(&mut self, percent: u8) {
        if let Some((volume, _)) = self.audio.attached.as_mut() {
            *volume = f32::from(percent.min(100)) / 100.0;
            self.mark(Changes::AUDIO);
        }
    }

    fn refresh_route(&mut self) {
        if let Some(calls) = &self.calls {
            calls.borrow_mut().route_refreshes += 1;
        }
    }

    fn set_output_pin(&mut self, id: Option<String>) {
        if let Some(calls) = &self.calls {
            calls.borrow_mut().pins.push(id);
        }
    }

    fn set_brightness(&mut self, percent: u8) {
        if let Some(calls) = &self.calls {
            let mut calls = calls.borrow_mut();
            calls.brightness.push(percent);
            if calls.hold {
                return;
            }
        }
        if let Some((_, level)) = self.brightness.as_mut() {
            *level = percent.min(100);
            self.mark(Changes::SYSTEM);
        }
    }

    fn play_pause(&mut self) {
        self.move_media(|media, timeline| {
            media.playing = !media.playing;
            SeekTimeline {
                playing: media.playing,
                ..timeline
            }
        });
    }

    fn next(&mut self) {
        self.move_media(|_, timeline| SeekTimeline {
            position_s: 0.0,
            ..timeline
        });
    }

    fn previous(&mut self) {
        self.move_media(|_, timeline| SeekTimeline {
            position_s: 0.0,
            ..timeline
        });
    }

    fn seek(&mut self, position: Duration) {
        self.move_media(|_, timeline| SeekTimeline {
            position_s: position.as_secs_f64().min(timeline.duration_s),
            ..timeline
        });
    }

    fn route_app(&mut self, endpoint_id: Option<String>) {
        let refused = std::mem::take(&mut self.route_refuse) || !self.route_available;
        self.route_available &= !refused;
        let known = !refused
            && endpoint_id
                .as_deref()
                .is_none_or(|id| self.audio.endpoints.iter().any(|e| e.id == id));
        self.route_result = Some(known);
        if known && self.route_current != endpoint_id {
            self.route_current = endpoint_id;
        }
        self.mark(Changes::MEDIA);
    }

    fn take_route_result(&mut self) -> Option<bool> {
        self.route_result.take()
    }

    fn stop(&mut self) {
        if let Some(ticker) = self.ticker.take() {
            ticker.stop();
        }
    }
}

#[cfg(test)]
mod tests;
