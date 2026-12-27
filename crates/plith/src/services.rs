//! The services the pages read: the real R2 services or the mock's fixtures, behind one
//! UI-thread trait. Nothing here blocks the UI thread: the real services start on their own
//! threads and only post a wake when they publish.

pub mod fixture;
pub mod start;
pub mod writes;

use crate::model;
use plith_audio::app_route::RouteSnapshot;
use plith_audio::app_route::service::AppRouteService;
use plith_audio::endpoints::{EndpointService, EndpointState};
use plith_audio::microphone::{MicSnapshot, MicrophoneService};
use plith_audio::voicemeeter::{VmSnapshot, VoicemeeterService};
use plith_core::draw::ArtPixels;
use plith_core::pages::audio::AudioFacts;
use plith_core::pages::media::MediaFacts;
use plith_core::pages::pill::PillFacts;
use plith_core::pages::system::SystemFacts;
use plith_host::log::LogFile;
use plith_media::{MediaService, MediaSnapshot, SourceState};
use plith_shell::UiWaker;
use plith_system::{BrightnessService, DeviceLevel};
use start::{ServiceId, StartBoard, Started};
use std::ops::{BitOr, BitOrAssign};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use writes::{Write, Writer};

/// Which groups of facts changed since the last drain, as bit flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Changes(u8);

impl Changes {
    /// Nothing changed.
    pub const NONE: Changes = Changes(0);
    /// Voicemeeter, the Windows endpoints or the microphone changed.
    pub const AUDIO: Changes = Changes(1);
    /// The media session changed.
    pub const MEDIA: Changes = Changes(2);
    /// The brightness changed.
    pub const SYSTEM: Changes = Changes(4);

    /// True when any flag is set.
    #[must_use]
    pub fn any(self) -> bool {
        self.0 != 0
    }
}

impl BitOr for Changes {
    type Output = Changes;
    fn bitor(self, other: Changes) -> Changes {
        Changes(self.0 | other.0)
    }
}

impl BitOrAssign for Changes {
    fn bitor_assign(&mut self, other: Changes) {
        self.0 |= other.0;
    }
}

/// Everything the pages are built from.
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    /// The audio page.
    pub audio: AudioFacts,
    /// The media page.
    pub media: MediaFacts,
    /// The system page.
    pub system: SystemFacts,
    /// The collapsed pill.
    pub pill: PillFacts,
    /// The decoded cover art the media page shows, if any.
    pub art: Option<Arc<ArtPixels>>,
}

/// Peak levels (linear, 0 to 1) of every strip and bus, copied from Voicemeeter.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Levels {
    /// Left and right peak per strip.
    pub strips: Vec<[f32; 2]>,
    /// Left and right peak per bus.
    pub buses: Vec<[f32; 2]>,
}

/// Reads levels on the render thread; `None` when there is no mixer.
pub type LevelSource = Box<dyn FnMut() -> Option<Levels> + Send>;

/// The UI thread's view of the services. Not `Send`: it lives in the app on the UI thread.
pub trait Services {
    /// Takes every published reading (the latest of each wins) and says what changed.
    fn drain(&mut self) -> Changes;
    /// The facts for the pages. A pure read: the pill's signal comes debounced from the mixer
    /// service, so nothing here observes levels.
    fn facts(&self) -> Facts;
    /// A level reader for the render thread.
    fn level_source(&self) -> LevelSource;
    /// Makes the endpoint with this id the default output.
    fn set_default_endpoint(&mut self, id: &str);
    /// Flips the route from strip `strip` to bus `bus`.
    fn toggle_route(&mut self, strip: usize, bus: usize);
    /// Mutes or unmutes the microphone.
    fn toggle_mic(&mut self);
    /// Sets the volume of the attached (default) output in percent.
    fn set_volume(&mut self, percent: u8);
    /// Sets the monitor brightness in percent.
    fn set_brightness(&mut self, percent: u8);
    /// Pins the output the volume display follows to this endpoint id; `None` follows the Windows
    /// default. Nothing happens by default.
    fn set_output_pin(&mut self, _id: Option<String>) {}
    /// Toggles play and pause.
    fn play_pause(&mut self);
    /// Skips to the next track.
    fn next(&mut self);
    /// Skips to the previous track.
    fn previous(&mut self);
    /// Seeks to `position` in the track.
    fn seek(&mut self, position: Duration);
    /// Asks again where the playing app's audio goes (the output picker is opening). Nothing
    /// to ask by default.
    fn refresh_route(&mut self) {}
    /// Routes the playing app to the endpoint `endpoint_id`, or back to the default for `None`.
    /// The result comes back through [`take_route_result`](Self::take_route_result).
    fn route_app(&mut self, _endpoint_id: Option<String>) {}
    /// Whether the last [`route_app`](Self::route_app) took, once, when its result arrived.
    fn take_route_result(&mut self) -> Option<bool> {
        None
    }
    /// What every media session does, once after each change; never news by default.
    fn take_sources(&mut self) -> Option<Vec<SourceState>> {
        None
    }
    /// Stops the services at shutdown; nothing to stop by default.
    fn stop(&mut self) {}
}

/// The latest reading of every service.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Readings {
    /// The mixer; `None` while Voicemeeter is absent or starting.
    pub vm: Option<VmSnapshot>,
    /// The Windows render endpoints.
    pub endpoints: EndpointState,
    /// The default microphone.
    pub mic: Option<MicSnapshot>,
    /// The media session.
    pub media: MediaSnapshot,
    /// Every controllable display, built-in first.
    pub brightness: Vec<DeviceLevel>,
    /// Where the playing app's audio goes.
    pub route: RouteSnapshot,
}

/// The receivers subscribed before each service started.
struct Feeds {
    vm: Receiver<Option<VmSnapshot>>,
    endpoints: Receiver<EndpointState>,
    mic: Receiver<Option<MicSnapshot>>,
    media: Receiver<MediaSnapshot>,
    sources: Receiver<Vec<SourceState>>,
    brightness: Receiver<Vec<DeviceLevel>>,
    route: Receiver<RouteSnapshot>,
}

/// The R2 services, each started on its own `plith-svc-<name>` thread.
pub struct RealServices {
    vm: Arc<VoicemeeterService>,
    endpoints: Arc<EndpointService>,
    mic: Arc<MicrophoneService>,
    media: Arc<MediaService>,
    brightness: Arc<BrightnessService>,
    /// Per-app output routing; its own thread, outside the start board.
    route: Arc<AppRouteService>,
    /// What the route was last asked about: the source and the endpoints it can reach.
    route_key: Option<RouteKey>,
    /// The newest route write result already handed out.
    route_seen: u64,
    feeds: Feeds,
    started: Receiver<Started>,
    readings: Readings,
    log: Arc<LogFile>,
    /// The services whose `start()` returned.
    up: Vec<ServiceId>,
    /// Applies the writes off the UI thread; `None` when its thread did not start.
    writer: Option<Writer>,
}

/// The newest value waiting on `rx`, if any.
fn latest<T>(rx: &Receiver<T>) -> Option<T> {
    rx.try_iter().last()
}

/// Stores `next` and returns `flag` when it differs from `slot`.
fn take<T: PartialEq>(slot: &mut T, next: Option<T>, flag: Changes) -> Changes {
    match next {
        Some(value) if *slot != value => {
            *slot = value;
            flag
        }
        _ => Changes::NONE,
    }
}

impl RealServices {
    /// Subscribes to every service, sets its waker to `waker` and starts it on its own thread;
    /// `board` marks each finished start. Returns at once; the pages show degraded states until
    /// the services publish.
    #[must_use]
    pub fn start(waker: &UiWaker, log: Arc<LogFile>, board: &Arc<StartBoard>) -> Self {
        let (vm, endpoints, mic) = (
            Arc::new(VoicemeeterService::new()),
            Arc::new(EndpointService::new()),
            Arc::new(MicrophoneService::new()),
        );
        let (media, brightness) = (
            Arc::new(MediaService::new()),
            Arc::new(BrightnessService::new()),
        );
        let route = Arc::new(AppRouteService::new());
        let feeds = Feeds {
            vm: vm.subscribe(),
            endpoints: endpoints.subscribe(),
            mic: mic.subscribe(),
            media: media.subscribe(),
            sources: media.subscribe_sources(),
            brightness: brightness.subscribe(),
            route: route.subscribe(),
        };
        let route_waker = waker.clone();
        route.set_waker(Box::new(move || route_waker.wake()));
        if let Err(error) = route.start() {
            log.line(&format!("service app-route: not started: {error}"));
        }
        let started = start::spawn_all(
            waker,
            &log,
            start::Set {
                vm: Arc::clone(&vm),
                endpoints: Arc::clone(&endpoints),
                mic: Arc::clone(&mic),
                media: Arc::clone(&media),
                brightness: Arc::clone(&brightness),
            },
            board,
        );
        let writer = spawn_writer(
            start::Set {
                vm: Arc::clone(&vm),
                endpoints: Arc::clone(&endpoints),
                mic: Arc::clone(&mic),
                media: Arc::clone(&media),
                brightness: Arc::clone(&brightness),
            },
            &log,
        );
        Self {
            vm,
            endpoints,
            mic,
            media,
            brightness,
            route,
            route_key: None,
            route_seen: 0,
            feeds,
            started,
            readings: Readings::default(),
            log,
            up: Vec::new(),
            writer,
        }
    }

    /// Asks the route service about the playing app again when what [`route_key`] follows
    /// changed since the last ask.
    fn sync_route(&mut self) {
        let key = route_key(&self.readings);
        if self.route_key.as_ref() == Some(&key) {
            return;
        }
        if !key.0.is_empty() {
            self.route.refresh(&key.0);
        }
        self.route_key = Some(key);
    }

    /// Queues a write for the writes thread.
    fn write(&self, write: Write) {
        if let Some(writer) = &self.writer {
            writer.send(write);
        }
    }

    /// Logs a finished start and re-reads that service's snapshot (a reading published before
    /// the subscription would otherwise be missed).
    fn on_started(&mut self, started: &Started) -> Changes {
        self.log.line(&format!(
            "service {}: {}",
            started.id.name(),
            started.status
        ));
        self.up.push(started.id);
        let r = &mut self.readings;
        match started.id {
            ServiceId::Voicemeeter => take(&mut r.vm, Some(self.vm.snapshot()), Changes::AUDIO),
            ServiceId::Endpoints => take(
                &mut r.endpoints,
                Some(self.endpoints.snapshot()),
                Changes::AUDIO,
            ),
            ServiceId::Microphone => take(&mut r.mic, Some(self.mic.snapshot()), Changes::AUDIO),
            ServiceId::Media => take(&mut r.media, Some(self.media.snapshot()), Changes::MEDIA),
            ServiceId::Brightness => take(
                &mut r.brightness,
                Some(self.brightness.snapshot()),
                Changes::SYSTEM,
            ),
        }
    }
}

impl Services for RealServices {
    fn drain(&mut self) -> Changes {
        let mut changes = Changes::NONE;
        while let Ok(started) = self.started.try_recv() {
            changes |= self.on_started(&started);
        }
        let (r, f) = (&mut self.readings, &self.feeds);
        changes |= take(&mut r.vm, latest(&f.vm), Changes::AUDIO);
        changes |= take(&mut r.endpoints, latest(&f.endpoints), Changes::AUDIO);
        changes |= take(&mut r.mic, latest(&f.mic), Changes::AUDIO);
        changes |= take(&mut r.media, latest(&f.media), Changes::MEDIA);
        changes |= take(&mut r.brightness, latest(&f.brightness), Changes::SYSTEM);
        let before = r.route.note.clone();
        changes |= take(&mut r.route, latest(&f.route), Changes::MEDIA);
        if r.route.note != before {
            self.log
                .line(&format!("service app-route: {}", r.route.note));
        }
        self.sync_route();
        changes
    }

    fn facts(&self) -> Facts {
        model::facts(&self.readings)
    }

    fn level_source(&self) -> LevelSource {
        let vm = Arc::clone(&self.vm);
        Box::new(move || {
            let levels = vm.levels();
            (!levels.strips.is_empty()).then_some(Levels {
                strips: levels.strips,
                buses: levels.buses,
            })
        })
    }

    fn set_default_endpoint(&mut self, id: &str) {
        self.write(Write::DefaultEndpoint(id.to_string()));
    }

    fn toggle_route(&mut self, strip: usize, bus: usize) {
        self.write(Write::Route { strip, bus });
    }

    fn toggle_mic(&mut self) {
        self.write(Write::ToggleMic);
    }

    fn set_volume(&mut self, percent: u8) {
        self.write(Write::Volume(percent));
    }

    fn set_brightness(&mut self, percent: u8) {
        self.write(Write::Brightness(percent));
    }

    fn set_output_pin(&mut self, id: Option<String>) {
        // Only stores the pin and nudges the service: it never blocks.
        self.endpoints.set_pin(id);
    }

    fn play_pause(&mut self) {
        self.write(Write::PlayPause);
    }

    fn next(&mut self) {
        self.write(Write::Next);
    }

    fn previous(&mut self) {
        self.write(Write::Previous);
    }

    fn seek(&mut self, position: Duration) {
        self.write(Write::Seek(position));
    }

    fn refresh_route(&mut self) {
        let source = self.readings.media.source_id.clone();
        if !source.is_empty() {
            self.route.refresh(&source);
        }
    }

    fn route_app(&mut self, endpoint_id: Option<String>) {
        let source = self.readings.media.source_id.clone();
        self.route.route(&source, endpoint_id.as_deref());
    }

    fn take_route_result(&mut self) -> Option<bool> {
        let route = &self.readings.route;
        (route.write_seq > self.route_seen).then(|| {
            self.route_seen = route.write_seq;
            route.write_ok
        })
    }

    fn take_sources(&mut self) -> Option<Vec<SourceState>> {
        latest(&self.feeds.sources)
    }

    /// Stops every service whose start returned, logging how long each stop took. A service
    /// still inside `start()` is left to its starter thread (its `stop` would wait for the
    /// start, up to 15 s for brightness).
    fn stop(&mut self) {
        if let Some(took) = self.writer.as_mut().and_then(Writer::stop) {
            self.log.line(&writes::stop_line(took));
        }
        while let Ok(started) = self.started.try_recv() {
            let _ = self.on_started(&started);
        }
        self.route.stop();
        for id in ServiceId::ALL {
            if !self.up.contains(&id) {
                self.log.line(&format!(
                    "service {}: still starting, not stopped",
                    id.name()
                ));
                continue;
            }
            let begun = Instant::now();
            match id {
                ServiceId::Voicemeeter => self.vm.stop(),
                ServiceId::Endpoints => self.endpoints.stop(),
                ServiceId::Microphone => self.mic.stop(),
                ServiceId::Media => self.media.stop(),
                ServiceId::Brightness => self.brightness.stop(),
            }
            self.log.line(&format!(
                "service {}: stopped in {:.1} ms",
                id.name(),
                begun.elapsed().as_secs_f64() * 1000.0
            ));
        }
    }
}

/// Starts the writes thread over the services in `set`. Each write is one service call; its
/// error is dropped, as a failed write simply publishes no change.
fn spawn_writer(set: start::Set, log: &LogFile) -> Option<Writer> {
    let spawned = Writer::spawn(move |write| match write {
        Write::DefaultEndpoint(id) => {
            let _ = set.endpoints.set_default_endpoint(&id);
        }
        Write::Route { strip, bus } => {
            let _ = set.vm.toggle_route(strip, bus);
        }
        Write::ToggleMic => {
            let _ = set.mic.toggle_mute();
        }
        Write::Volume(percent) => {
            let _ = set
                .endpoints
                .set_volume(f32::from(percent.min(100)) / 100.0);
        }
        Write::Brightness(percent) => {
            let _ = set.brightness.set_percent(percent);
        }
        Write::PlayPause => {
            let _ = set.media.toggle_play_pause();
        }
        Write::Next => {
            let _ = set.media.next();
        }
        Write::Previous => {
            let _ = set.media.previous();
        }
        Write::Seek(position) => {
            let _ = set.media.seek(position);
        }
    });
    match spawned {
        Ok(writer) => Some(writer),
        Err(error) => {
            log.line(&format!("writes thread not started: {error}"));
            None
        }
    }
}

/// What the route reading follows: the app, whether it plays (a player often opens its audio
/// stream only when play starts), the default output and the set of outputs.
type RouteKey = (String, bool, Option<String>, Vec<String>);

/// The [`RouteKey`] of `r`.
fn route_key(r: &Readings) -> RouteKey {
    (
        r.media.source_id.clone(),
        r.media.playing,
        r.endpoints.default_id.clone(),
        r.endpoints.active.iter().map(|e| e.id.clone()).collect(),
    )
}

#[cfg(test)]
mod tests;
