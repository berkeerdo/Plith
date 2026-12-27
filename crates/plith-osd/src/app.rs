//! The OSD helper: binds the pipe, creates the band window and runs three threads.
//!
//! - UI thread (this one): owns the window, pumps its messages, draws nothing. After a display
//!   or DPI change, or a new monitor in `Prefs`, it re-places the window at the chosen
//!   monitor's top centre (the primary when none is chosen or it is gone) and sends the render
//!   thread [`Event::Relayout`].
//! - Server thread: `OsdServer::serve`; every decoded message goes to the render thread over a
//!   bounded channel with a blocking send. The render thread drains it quickly, so a final
//!   `Level`, `Hide` or `Bye` is never the one dropped.
//! - Render thread ([`crate::render`]): owns every graphics object and the model.
//!
//! The render thread ends the app: it posts [`WM_APP_EXIT`] when the model says exit.

use crate::band::{self, BandWindow, Creation};
use crate::log::Log;
use crate::render::{self, Event, Job, WM_APP_EXIT};
use crate::watch;
use plith_core::layout::{RectPx, SurfaceLayout};
use plith_core::monitor_choice::Resolved;
use plith_ipc::{BindError, DecodeError, Flow, Message, Meter, OsdServer, ServerEvent};
use plith_monitor::monitor_for;
use std::mem::{Discriminant, discriminant};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, TranslateMessage,
};

/// Room for messages between two render wakes.
const CHANNEL: usize = 64;

/// Runs the helper on `pipe` until the client says `Bye` or goes away. Another running helper
/// of this user is not an error: this one logs it and returns at once.
///
/// # Errors
/// Returns why the helper could not run: the pipe is held by someone else, the window or a
/// thread could not be created, or the render thread failed.
pub fn run(pipe: &str, log: &Arc<Log>) -> Result<(), String> {
    let server = match OsdServer::bind(pipe) {
        Ok(server) => server,
        Err(BindError::AlreadyRunning) => {
            log.line(&format!("osd: {pipe:?} is already served, exiting"));
            return Ok(());
        }
        Err(error) => return Err(format!("bind {pipe:?}: {error}")),
    };
    // Empty until the notch's `Prefs` arrive: the primary.
    let choice = Choice::default();
    let (layout, hz, _) = place_on(&choice);
    let surface = layout.surface;
    let window = create_window(surface, log)?;
    // The window stays hidden until the first frame is drawn.
    band::set_visible(window.hwnd, false);
    log.line(&format!(
        "osd start: {} band={} uiaccess={} rect={},{} {}x{} scale={} hz={hz} pipe={pipe:?}",
        window.creation.as_str(),
        window
            .band
            .map_or_else(|| String::from("unknown"), |b| b.to_string()),
        band::token_ui_access().map_or_else(|e| e, |flag| flag.to_string()),
        surface.x,
        surface.y,
        surface.width,
        surface.height,
        layout.scale,
    ));
    let (events, inbox) = sync_channel(CHANNEL);
    let job = Job {
        hwnd: window.hwnd.0 as usize,
        layout,
        hz,
        origin: Instant::now(),
        events: inbox,
        log: Arc::clone(log),
    };
    let renderer = spawn("plith-osd-render", move || render::run(&job))?;
    let stopper = server.stopper();
    let server_log = Arc::clone(log);
    let server_events = events.clone();
    let memory = Served {
        hwnd: window.hwnd.0 as isize,
        choice: Arc::clone(&choice),
        ..Served::default()
    };
    let server = match spawn("plith-osd-server", move || {
        serve(&server, memory, &server_events, &server_log)
    }) {
        Ok(handle) => handle,
        Err(error) => {
            let _ = events.send(Event::Quit);
            if let Err(render) = join(renderer) {
                log.line(&format!("osd render: {render}"));
            }
            return Err(error);
        }
    };
    pump(|| relayout(window.hwnd, &events, log, &choice));
    stopper.stop();
    // Blocks only while the render thread still runs and drains; fails at once once it ended.
    let _ = events.send(Event::Quit);
    let server_end = join(server);
    if let Err(error) = &server_end {
        log.line(&format!("osd server: {error}"));
    }
    let result = join(renderer);
    drop(window);
    // A render failure wins; else a failed or panicked server thread fails the run.
    result.and(server_end.map_err(|error| format!("server thread: {error}")))
}

fn spawn(
    name: &str,
    body: impl FnOnce() -> Result<(), String> + Send + 'static,
) -> Result<thread::JoinHandle<Result<(), String>>, String> {
    thread::Builder::new()
        .name(name.to_string())
        .spawn(body)
        .map_err(|e| format!("spawn {name}: {e}"))
}

fn join(handle: thread::JoinHandle<Result<(), String>>) -> Result<(), String> {
    handle
        .join()
        .unwrap_or_else(|_| Err(String::from("thread panicked")))
}

/// The window's size in DIP: the island brief (300 x 32) with room for the width spring's
/// overshoot, flush with the monitor top.
pub const SURFACE_DIP: (f64, f64) = (320.0, 40.0);

/// The OSD's place on a monitor: [`SURFACE_DIP`] at `scale`, centred on the island's centre
/// pixel at the top of `monitor`.
#[must_use]
pub fn placement(monitor: RectPx, scale: f64) -> SurfaceLayout {
    let (width, height) = SURFACE_DIP;
    SurfaceLayout {
        surface: band::top_centre(monitor, scale, width, height),
        scale,
    }
}

/// The monitor the OSD goes on, as the device path the notch chose (empty for the primary):
/// the server thread stores it from `Prefs`, the UI thread places the window by it.
type Choice = Arc<Mutex<String>>;

/// The OSD's place on the chosen monitor (the primary when none is chosen or it is gone), that
/// monitor's refresh rate and what the choice resolved to.
fn place_on(choice: &Choice) -> (SurfaceLayout, f64, Resolved) {
    let path = choice.lock().map(|p| p.clone()).unwrap_or_default();
    let (monitor, resolved) = monitor_for(&path);
    (placement(monitor.rect, monitor.scale), monitor.hz, resolved)
}

/// Re-reads the chosen monitor after a display or DPI change or new prefs, moves the window
/// there and asks the render thread to rebuild at the new size, scale and refresh rate.
fn relayout(hwnd: HWND, events: &SyncSender<Event>, log: &Log, choice: &Choice) {
    if !band::take_relayout_request() {
        return;
    }
    let (layout, hz, resolved) = place_on(choice);
    let r = layout.surface;
    log.line(&format!(
        "osd relayout: rect={},{} {}x{} scale={} hz={hz} monitor={resolved:?}",
        r.x, r.y, r.width, r.height, layout.scale
    ));
    if let Err(error) = band::move_window(hwnd, r) {
        log.line(&format!("osd relayout: {error}"));
    }
    // Blocking like every other event; the render thread never waits on this thread.
    let _ = events.send(Event::Relayout(layout, hz));
}

/// The UIAccess band when Windows allows it (signed, installed), else a plain topmost window.
fn create_window(surface: RectPx, log: &Log) -> Result<BandWindow, String> {
    band::create_band_window(surface, Creation::InBand).or_else(|error| {
        log.line(&format!(
            "osd: inband refused ({error}), falling back to plain"
        ));
        band::create_band_window(surface, Creation::Plain)
    })
}

/// Pumps this thread's messages until the render thread posts `WM_APP_EXIT` or `WM_QUIT`;
/// calls `on_relayout` for every [`band::WM_APP_RELAYOUT`].
fn pump(mut on_relayout: impl FnMut()) {
    let mut msg = MSG::default();
    loop {
        // SAFETY: `msg` is a live local; a null window takes every message of this thread.
        let got = unsafe { GetMessageW(&raw mut msg, None, 0, 0) };
        if got.0 <= 0 || msg.message == WM_APP_EXIT {
            return;
        }
        if msg.message == band::WM_APP_RELAYOUT {
            on_relayout();
            continue;
        }
        // SAFETY: `msg` was filled by GetMessageW above.
        unsafe {
            let _ = TranslateMessage(&raw const msg);
            DispatchMessageW(&raw const msg);
        }
    }
}

/// The log text of one message.
#[must_use]
pub fn describe(message: &Message) -> String {
    match message {
        Message::Hello { client_pid } => format!("hello pid {client_pid}"),
        Message::Level {
            meter,
            percent,
            muted,
            label,
            muted_word,
        } => {
            let meter = match meter {
                Meter::Volume => "volume",
                Meter::Brightness => "brightness",
            };
            format!("level {meter} {percent} muted={muted} label={label:?} word={muted_word:?}")
        }
        Message::Hide => String::from("hide"),
        Message::Bye => String::from("bye"),
        Message::Ping => String::from("ping"),
        Message::Prefs {
            display,
            hold_ms,
            look,
        } => {
            let display = if display.is_empty() {
                "primary"
            } else {
                display.as_str()
            };
            let [r, g, b, _] = look.roles[0];
            format!(
                "prefs display {display} hold {hold_ms} ms floor=#{r:02X}{g:02X}{b:02X} punch={}",
                look.punch
            )
        }
    }
}

/// What the server callback remembers between messages.
#[derive(Default)]
struct Served {
    /// Decode error kinds already logged.
    errors: Vec<Discriminant<DecodeError>>,
    /// The watcher of the connected client (kernel pid), dropped when it disconnects.
    watcher: Option<watch::Watcher>,
    /// The OSD window, as an integer: new prefs post it a relayout.
    hwnd: isize,
    /// The chosen monitor, shared with the UI thread.
    choice: Choice,
}

impl Served {
    /// Stores a new monitor choice from `Prefs` and asks the UI thread to re-place the window.
    /// The same choice again does nothing.
    fn choose(&self, display: &str) {
        let Ok(mut stored) = self.choice.lock() else {
            return;
        };
        if *stored == display {
            return;
        }
        display.clone_into(&mut stored);
        drop(stored);
        if self.hwnd != 0 {
            band::request_relayout(HWND(self.hwnd as *mut core::ffi::c_void));
        }
    }
}

impl Served {
    /// Handles one server event: logs it and forwards what the render thread needs.
    fn on(&mut self, event: ServerEvent, events: &SyncSender<Event>, log: &Arc<Log>) -> Flow {
        match event {
            ServerEvent::Connected { pid } => {
                log.line(&format!("osd pipe: client pid {pid} connected"));
                // The old watcher is cancelled and joined before the new one starts.
                self.watcher = None;
                match watch::client(pid, events.clone(), Arc::clone(log)) {
                    Ok(watcher) => self.watcher = Some(watcher),
                    Err(error) => log.line(&format!("osd: {error}")),
                }
                Flow::Continue
            }
            ServerEvent::Rejected(why) => {
                log.line(&format!("osd pipe: client rejected: {why}"));
                Flow::Continue
            }
            ServerEvent::Disconnected => {
                log.line("osd pipe: client disconnected");
                self.watcher = None;
                forward(events, Event::Disconnected)
            }
            ServerEvent::Message(got) => self.message(got, events, log),
        }
    }

    fn message(
        &mut self,
        got: Result<Message, DecodeError>,
        events: &SyncSender<Event>,
        log: &Arc<Log>,
    ) -> Flow {
        let message = match got {
            Ok(message) => message,
            Err(error) => {
                if !self.errors.contains(&discriminant(&error)) {
                    self.errors.push(discriminant(&error));
                    log.line(&format!(
                        "osd msg: decode error {error:?} (logged once per kind)"
                    ));
                }
                return Flow::Continue;
            }
        };
        log.line(&format!("osd msg: {}", describe(&message)));
        if let Message::Prefs {
            display, hold_ms, ..
        } = &message
        {
            let shown = if display.is_empty() {
                "primary"
            } else {
                display
            };
            log.line(&format!("osd prefs: display {shown}, hold {hold_ms}"));
            self.choose(display);
        }
        forward(events, Event::Message(message))
    }
}

/// Sends `event` to the render thread, waiting for room: the render thread drains quickly, and a
/// dropped `Hello`, `Level`, `Hide` or `Bye` would leave the OSD wrong. A closed channel
/// (the render thread ended) stops the server.
fn forward(events: &SyncSender<Event>, event: Event) -> Flow {
    match events.send(event) {
        Ok(()) => Flow::Continue,
        Err(_) => Flow::Stop,
    }
}

/// Sends [`Event::Quit`] when the server thread unwinds, so a panic in `serve` ends the
/// helper (the render thread quits, the UI thread follows) and the notch can relaunch it,
/// instead of leaving a High-integrity process with no pipe.
struct QuitOnPanic<'a>(&'a SyncSender<Event>);

impl Drop for QuitOnPanic<'_> {
    fn drop(&mut self) {
        if thread::panicking() {
            // Blocks only while the render thread runs; fails at once once it ended.
            let _ = self.0.send(Event::Quit);
        }
    }
}

/// The server thread: serves clients until stopped. A server failure asks the render thread
/// to quit (waiting for room in the channel), which ends the app.
fn serve(
    server: &OsdServer,
    mut state: Served,
    events: &SyncSender<Event>,
    log: &Arc<Log>,
) -> Result<(), String> {
    let _quit_on_panic = QuitOnPanic(events);
    let result = server.serve(|event| state.on(event, events, log));
    if result.is_err() {
        let _ = events.send(Event::Quit);
    }
    result
}

#[cfg(test)]
mod tests;
