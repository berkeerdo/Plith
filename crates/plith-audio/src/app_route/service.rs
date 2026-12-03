//! `AppRouteService`: one thread owns the policy factory and every call to it, so a click never
//! blocks the UI thread and no two writes overlap.
//!
//! Fail closed: the feature is `available` only when the factory activated and answered a read
//! on a process that has a render session. Every write is read back; one failed write refuses
//! all later writes for the run and turns the feature unavailable (the page shows `ÇIKIŞ
//! DEĞİŞMEDİ` once, then the route is read-only; the note names the refused call).

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use plith_core::app_route::matching::Candidate;
use plith_core::app_route::stations::readback_matches;

use super::{PolicyFactory, RouteError, RouteSnapshot, pids_of, sessions, windows_build};
use crate::endpoints::com::{ComGuard, create_enumerator, list_active};
use crate::waker::{Waker, publish_with};

enum Cmd {
    /// Re-read where `source` plays.
    Refresh(String),
    /// Route `source` to an endpoint id, or back to the default for `None`.
    Route(String, Option<String>),
    Stop,
}

struct Shared {
    snapshot: Mutex<RouteSnapshot>,
    subscribers: Mutex<Vec<Sender<RouteSnapshot>>>,
    waker: Waker,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    fn publish(&self, change: impl FnOnce(&mut RouteSnapshot)) {
        publish_with(&self.snapshot, &self.subscribers, &self.waker, |current| {
            let mut next = current.clone();
            change(&mut next);
            if next == *current {
                return false;
            }
            *current = next;
            true
        });
    }
}

/// Routes the playing app's audio to an output, off the UI thread.
pub struct AppRouteService {
    shared: Arc<Shared>,
    tx: Mutex<Option<Sender<Cmd>>>,
    join: Mutex<Option<JoinHandle<()>>>,
}

impl Default for AppRouteService {
    fn default() -> Self {
        Self::new()
    }
}

impl AppRouteService {
    /// A service that has not started.
    #[must_use]
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Shared {
                snapshot: Mutex::new(RouteSnapshot::default()),
                subscribers: Mutex::new(Vec::new()),
                waker: Waker::default(),
            }),
            tx: Mutex::new(None),
            join: Mutex::new(None),
        }
    }

    /// Calls `callback` after every published change.
    pub fn set_waker(&self, callback: Box<dyn Fn() + Send + Sync>) {
        self.shared.waker.set(callback);
    }

    /// A receiver of every later snapshot.
    #[must_use]
    pub fn subscribe(&self) -> Receiver<RouteSnapshot> {
        let (tx, rx) = channel();
        locked(&self.shared.subscribers).push(tx);
        rx
    }

    /// The latest snapshot.
    #[must_use]
    pub fn snapshot(&self) -> RouteSnapshot {
        locked(&self.shared.snapshot).clone()
    }

    /// Starts the thread; returns at once (the first snapshot says whether routing works).
    ///
    /// # Errors
    /// The thread could not be spawned.
    pub fn start(&self) -> std::io::Result<()> {
        let (tx, rx) = channel();
        let shared = Arc::clone(&self.shared);
        let handle = thread::Builder::new()
            .name("plith-app-route".into())
            .spawn(move || run(&shared, &rx))?;
        *locked(&self.tx) = Some(tx);
        *locked(&self.join) = Some(handle);
        Ok(())
    }

    /// Asks where `source_id` plays now.
    pub fn refresh(&self, source_id: &str) {
        self.send(Cmd::Refresh(source_id.to_owned()));
    }

    /// Routes `source_id` to the endpoint `endpoint_id`, or back to the default for `None`. The
    /// result arrives as a snapshot with a higher `write_seq`.
    pub fn route(&self, source_id: &str, endpoint_id: Option<&str>) {
        self.send(Cmd::Route(
            source_id.to_owned(),
            endpoint_id.map(str::to_owned),
        ));
    }

    fn send(&self, cmd: Cmd) {
        if let Some(tx) = locked(&self.tx).as_ref() {
            let _ = tx.send(cmd);
        }
    }

    /// Stops the thread and waits for it.
    pub fn stop(&self) {
        self.send(Cmd::Stop);
        *locked(&self.tx) = None;
        if let Some(handle) = locked(&self.join).take() {
            let _ = handle.join();
        }
    }
}

struct Worker<'a> {
    shared: &'a Shared,
    factory: Option<PolicyFactory>,
    /// Whether a read on a process with a render session was answered (the self check).
    checked: bool,
    /// Set by the first failed write: no more writes this run.
    writes_refused: bool,
}

fn run(shared: &Shared, rx: &Receiver<Cmd>) {
    let com = ComGuard::init();
    let mut worker = Worker {
        shared,
        factory: None,
        checked: false,
        writes_refused: false,
    };
    let note = match &com {
        Ok(_) => worker.activate(),
        Err(e) => format!("unavailable: COM initialization failed: {e}"),
    };
    shared.publish(|s| s.note = note);
    if com.is_err() {
        return;
    }
    worker.self_check();
    while let Ok(first) = rx.recv() {
        // Everything queued behind the first command; a refresh followed by another command
        // of the same source is redundant (the later one re-reads).
        let mut batch = vec![first];
        batch.extend(rx.try_iter());
        let last_refresh = batch.iter().rposition(|c| matches!(c, Cmd::Refresh(_)));
        for (i, cmd) in batch.into_iter().enumerate() {
            match cmd {
                Cmd::Stop => return,
                Cmd::Refresh(source) if Some(i) == last_refresh => worker.refresh(&source),
                Cmd::Refresh(_) => {}
                Cmd::Route(source, to) => worker.route(&source, to.as_deref()),
            }
        }
    }
}

impl Worker<'_> {
    /// Activates the factory. Routing is not offered yet: [`Self::self_check`] decides.
    fn activate(&mut self) -> String {
        let build = windows_build();
        match PolicyFactory::activate(build) {
            Ok(f) => {
                self.factory = Some(f);
                format!("activated (build {build}), checked at the first audio session")
            }
            Err(e) => format!("unavailable (build {build}): {e}"),
        }
    }

    /// Proves the factory answers a read, on processes that have a render session (a read on a
    /// process without one fails with `E_INVALIDARG`, so this process's own id proves nothing).
    /// With no session it waits for a later refresh; if every read fails routing stays off.
    fn self_check(&mut self) {
        let Some(factory) = self.factory.as_ref().filter(|_| !self.checked) else {
            return;
        };
        let Ok(en) = create_enumerator() else {
            return;
        };
        let reads: Vec<Result<Option<String>, RouteError>> = sessions::render_sessions(&en)
            .iter()
            .map(|s| factory.get(s.process.pid))
            .collect();
        let answered: Vec<bool> = reads.iter().map(Result::is_ok).collect();
        let build = windows_build();
        let note = match plith_core::app_route::session_check(&answered) {
            None => return,
            Some(true) => {
                self.checked = true;
                format!("available (build {build})")
            }
            Some(false) => {
                self.factory = None;
                let first = reads.into_iter().find_map(Result::err);
                let why = first.map(|e| e.to_string()).unwrap_or_default();
                format!("unavailable (build {build}): self check failed on sessions: {why}")
            }
        };
        let available = self.checked;
        self.shared.publish(|s| {
            s.available = available;
            s.note = note;
        });
    }

    fn matched(source: &str) -> Vec<u32> {
        let Ok(en) = create_enumerator() else {
            return Vec::new();
        };
        pids_of(source, &sessions::render_sessions(&en))
    }

    fn current_of(&self, pids: &[u32]) -> Option<String> {
        let factory = self.factory.as_ref()?;
        pids.iter()
            .filter_map(|pid| factory.get(*pid).ok())
            .find_map(|route| route)
    }

    fn refresh(&mut self, source: &str) {
        self.self_check();
        let pids = Self::matched(source);
        let current = self.current_of(&pids);
        self.shared.publish(|s| {
            source.clone_into(&mut s.source_id);
            s.found = !pids.is_empty();
            s.current = current;
        });
    }

    /// Routes `source` and publishes the result. A write Windows refused ends routing for the
    /// run: the snapshot turns unavailable and its note (logged by the app) names the failure.
    fn route(&mut self, source: &str, to: Option<&str>) {
        let result = self.try_route(source, to);
        let pids = Self::matched(source);
        let current = self.current_of(&pids);
        self.shared.publish(|s| {
            source.clone_into(&mut s.source_id);
            s.found = !pids.is_empty();
            s.current = current;
            s.write_seq += 1;
            s.write_ok = matches!(result, Ok(true));
            if let Err(error) = &result {
                s.available = false;
                s.note = format!("writes refused: {error}");
            }
        });
    }

    /// The write itself: only an active endpoint, every matched process, a read back for each.
    /// `Ok(false)` is a write that was not tried (no app, a target no longer active, writes
    /// already refused); `Err` is a write Windows refused, after which every process got its
    /// old route back.
    fn try_route(&mut self, source: &str, to: Option<&str>) -> Result<bool, RouteError> {
        let Some(factory) = self
            .factory
            .as_ref()
            .filter(|_| self.checked && !self.writes_refused)
        else {
            return Ok(false);
        };
        let Ok(en) = create_enumerator() else {
            return Ok(false);
        };
        let target = match to {
            Some(id) => match list_active(&en)
                .into_iter()
                .find(|e| e.id.eq_ignore_ascii_case(id))
            {
                Some(endpoint) => Some(endpoint.id),
                None => return Ok(false),
            },
            None => None,
        };
        let candidates: Vec<Candidate> = sessions::render_sessions(&en)
            .into_iter()
            .map(|s| s.process)
            .collect();
        let pids = plith_core::app_route::matching::matching_pids(source, &candidates);
        if pids.is_empty() {
            return Ok(false);
        }
        let before: Vec<(u32, Option<String>)> = pids
            .iter()
            .map(|pid| (*pid, factory.get(*pid).ok().flatten()))
            .collect();
        let written = pids
            .iter()
            .try_for_each(|pid| write_one(factory, *pid, target.as_deref()));
        if let Err(error) = written {
            self.writes_refused = true;
            for (pid, route) in before {
                let _ = factory.set(pid, route.as_deref());
            }
            return Err(error);
        }
        Ok(true)
    }
}

/// Sets the route of `pid` and reads it back.
fn write_one(factory: &PolicyFactory, pid: u32, target: Option<&str>) -> Result<(), RouteError> {
    factory.set(pid, target)?;
    let read = factory.get(pid)?;
    if readback_matches(target, read.as_deref()) {
        Ok(())
    } else {
        Err(RouteError::new("read back differs", 0))
    }
}
