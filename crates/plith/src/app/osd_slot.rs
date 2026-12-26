//! The OSD side as a setting: on, off and a new flyout mode while the app runs. Stopping a side
//! waits up to [`STOP_WAIT`] for its supervisor, so it happens on a short thread that wakes the
//! UI when done; a start asked for meanwhile waits for that stop (same pipe, same helper).

use crate::osd::{OsdSide, OsdSink, STOP_WAIT, join_within};
use plith_core::launch::FlyoutMode;
use plith_host::log::LogFile;
use plith_ipc::{Look, current_pipe_name, pipe_exists};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Starts one OSD side. A trait so tests can use a fake.
pub trait OsdStart: 'static {
    /// The running side; dropping it stops it, which may take a while.
    type Side: Send + 'static;
    /// Starts a side in `mode`; `None` when it cannot run.
    fn start(&self, mode: FlyoutMode) -> Option<Self::Side>;
    /// The sink the feed sends levels to.
    fn sink(side: &Self::Side) -> OsdSink;
    /// Runs on the stopping thread after the side dropped, before a new side may start.
    fn after_stop() {}
    /// Hands `prefs` to a running side.
    fn send_prefs(side: &Self::Side, prefs: &OsdPrefs);
}

/// What the helper is told besides the levels: the monitor (a device path, empty for the
/// primary), how long the OSD stays up and how its pill looks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsdPrefs {
    /// The chosen monitor's device path; empty for the primary.
    pub display: String,
    /// The hold in milliseconds.
    pub hold_ms: u16,
    /// The pill's colours and flow style.
    pub look: Look,
}

/// How long a stop waits for the old helper's pipe to go away.
const GONE_WAIT: Duration = Duration::from_secs(1);
/// How often it looks.
const GONE_POLL: Duration = Duration::from_millis(50);

/// Polls `gone` every `step` until it is true or `limit` passed; true when it went.
fn wait_until(gone: impl Fn() -> bool, limit: Duration, step: Duration) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if gone() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(step);
    }
}

/// Posts a wake to the UI thread; called from the stopping thread.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// The real side: the helper link and its supervisor.
pub struct RealOsd {
    /// The run log the side writes to.
    pub log: Arc<LogFile>,
}

impl OsdStart for RealOsd {
    type Side = OsdSide;

    fn start(&self, mode: FlyoutMode) -> Option<OsdSide> {
        OsdSide::start(mode, Arc::clone(&self.log))
    }

    fn sink(side: &OsdSide) -> OsdSink {
        side.sink()
    }

    fn send_prefs(side: &OsdSide, prefs: &OsdPrefs) {
        side.set_prefs(prefs.display.clone(), prefs.hold_ms, prefs.look);
    }

    /// The old helper fades out after `Bye` and still serves the pipe meanwhile; a new helper
    /// started then finds the name taken and exits. Waits (bounded) until no instance exists.
    fn after_stop() {
        let name = current_pipe_name();
        let _ = wait_until(|| !pipe_exists(&name), GONE_WAIT, GONE_POLL);
    }
}

/// Where the slot is.
enum State<Side> {
    Off,
    Running(Side),
    /// The old side drops on `join`; `done` is set right before its wake. `then_start` starts
    /// a new side once it is done.
    Stopping {
        join: JoinHandle<()>,
        done: Arc<AtomicBool>,
        then_start: bool,
    },
}

/// The OSD side of the run, switched on the UI thread without blocking it.
pub struct OsdSlot<S: OsdStart> {
    starter: S,
    state: State<S::Side>,
    /// The mode the next start uses.
    mode: FlyoutMode,
    wake: Wake,
    /// The sink of the side started last, until the app hands it to the feed.
    sink: Option<OsdSink>,
    /// The prefs every side gets, at its start and on each change.
    prefs: Option<OsdPrefs>,
    /// The look the next prefs carry: the default pill until the app sends the user's.
    look: Look,
}

impl<S: OsdStart> OsdSlot<S> {
    /// An empty slot; `wake` runs on the stopping thread when a stop finished.
    #[must_use]
    pub fn new(starter: S, wake: Wake) -> Self {
        Self {
            starter,
            state: State::Off,
            mode: FlyoutMode::Off,
            wake,
            sink: None,
            prefs: None,
            look: crate::osd::default_look(),
        }
    }

    /// Keeps the monitor and the hold for every side and hands them to a running one when they
    /// changed.
    pub fn set_prefs(&mut self, display: String, hold_ms: u16) {
        let look = self.look;
        self.offer(OsdPrefs {
            display,
            hold_ms,
            look,
        });
    }

    /// Keeps the pill look for every side; once the monitor and hold are known it reaches a
    /// running side when it changed.
    pub fn set_look(&mut self, look: Look) {
        self.look = look;
        if let Some(prefs) = &self.prefs {
            let prefs = OsdPrefs {
                look,
                ..prefs.clone()
            };
            self.offer(prefs);
        }
    }

    /// Stores `prefs` and hands them to a running side, unless they are the ones it has.
    fn offer(&mut self, prefs: OsdPrefs) {
        if self.prefs.as_ref() == Some(&prefs) {
            return;
        }
        if let State::Running(side) = &self.state {
            S::send_prefs(side, &prefs);
        }
        self.prefs = Some(prefs);
    }

    /// True when a side runs or starts once the old one stopped.
    #[must_use]
    pub fn is_on(&self) -> bool {
        match &self.state {
            State::Off => false,
            State::Running(_) => true,
            State::Stopping { then_start, .. } => *then_start,
        }
    }

    /// True while a side runs (not off, not stopping), so its sink's link is up.
    #[must_use]
    pub fn is_running(&self) -> bool {
        matches!(self.state, State::Running(_))
    }

    /// Turns the side on or off; `mode` is used by the next start. A side already running keeps
    /// its mode, and the slot keeps recording it (a new mode goes through [`Self::restart`]).
    /// Never waits for a stop.
    fn set(&mut self, on: bool, mode: FlyoutMode) {
        if !matches!(self.state, State::Running(_)) {
            self.mode = mode;
        }
        match &mut self.state {
            State::Off if on => self.start(),
            State::Running(_) if !on => self.stop(false),
            State::Stopping { then_start, .. } => *then_start = on,
            _ => {}
        }
    }

    /// Stops a running side and starts it again in `mode` once it stopped. Off, it only keeps
    /// `mode` for the next start; while stopping, a pending start takes `mode`.
    pub fn restart(&mut self, mode: FlyoutMode) {
        self.mode = mode;
        if matches!(self.state, State::Running(_)) {
            self.stop(true);
        }
    }

    /// The settings' wish: on or off, and a restart when on in a new mode.
    pub fn apply(&mut self, on: bool, mode: FlyoutMode) {
        if on && self.is_on() && mode != self.mode {
            self.restart(mode);
        } else {
            self.set(on, mode);
        }
    }

    /// Called on every wake: a finished stop is joined and starts the pending side.
    pub fn poll(&mut self) {
        match std::mem::replace(&mut self.state, State::Off) {
            State::Stopping {
                join,
                done,
                then_start,
            } if done.load(Ordering::Acquire) => {
                // Only the wake call is left on that thread.
                let _ = join.join();
                if then_start {
                    self.start();
                }
            }
            other => self.state = other,
        }
    }

    /// The sink of a side started since the last call, for the feed.
    pub fn take_sink(&mut self) -> Option<OsdSink> {
        self.sink.take()
    }

    /// Stops everything at exit: a running side drops here (its own drop is bounded by
    /// [`STOP_WAIT`]); a stopping one is joined for at most [`STOP_WAIT`]. A pending start is
    /// dropped.
    pub fn shutdown(&mut self) {
        match std::mem::replace(&mut self.state, State::Off) {
            State::Off => {}
            State::Running(side) => drop(side),
            State::Stopping { join, .. } => {
                let _ = join_within(join, STOP_WAIT);
            }
        }
        self.sink = None;
    }

    fn start(&mut self) {
        if let Some(side) = self.starter.start(self.mode) {
            if let Some(prefs) = &self.prefs {
                S::send_prefs(&side, prefs);
            }
            self.sink = Some(S::sink(&side));
            self.state = State::Running(side);
        }
    }

    fn stop(&mut self, then_start: bool) {
        let State::Running(side) = std::mem::replace(&mut self.state, State::Off) else {
            return;
        };
        let done = Arc::new(AtomicBool::new(false));
        let (flag, wake) = (Arc::clone(&done), Arc::clone(&self.wake));
        let spawned = thread::Builder::new()
            .name("plith-osd-stop".to_string())
            .spawn(move || {
                drop(side);
                S::after_stop();
                flag.store(true, Ordering::Release);
                wake();
            });
        match spawned {
            Ok(join) => {
                self.state = State::Stopping {
                    join,
                    done,
                    then_start,
                };
            }
            // The closure, and the side in it, dropped inside the failed spawn: the stop is
            // already done, on this thread.
            Err(_) => {
                if then_start {
                    self.start();
                }
            }
        }
    }
}

impl<S: OsdStart> Drop for OsdSlot<S> {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests;
