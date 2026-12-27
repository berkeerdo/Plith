//! The non-blocking pipe client used by the notch.

use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::ERROR_PIPE_BUSY;
use windows::Win32::Storage::FileSystem::WriteFile;
use windows::Win32::System::IO::CancelSynchronousIo;
use windows::Win32::System::Pipes::WaitNamedPipeW;
use windows::core::PCWSTR;

use crate::identity::{ServerTrust, open_client, server_is_trusted_for};
use crate::keepalive::ping_due;
use crate::latest::Slot;
use crate::security::token::FactsError;
use crate::win::{OwnedHandle, duplicate_current_thread, wide};
use crate::{EncodeError, Look, Message, encode};
use prefs::PrefsCell;

mod prefs;

const RETRY: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(500);
/// How long a fresh connection is only "admitting": the server needs this long to read the
/// `Hello` and, for a version it does not speak, drop the client. The pipe is inbound only, so
/// the proof of admission is a `Ping` that is still written after this window.
pub const ADMIT: Duration = Duration::from_millis(500);
/// How long drop waits for the worker before it cancels the worker's blocking call.
const DROP_GRACE: Duration = Duration::from_millis(500);
/// How long drop waits after cancelling before it gives up on the worker.
const DROP_CANCEL: Duration = Duration::from_millis(500);
/// The `last_error` text when the pipe is served by a process this client must not trust.
const UNTRUSTED: &str = "the pipe server is not trusted (another user, an AppContainer or an \
                         integrity level the trust rule refuses)";

/// A link to the OSD helper that never blocks the caller.
///
/// A worker thread connects, reconnects at most once per second and forwards the latest
/// pending message. Dropping the link replaces any message not yet sent with `Bye`, which
/// implies hiding the overlay, and returns within about one second even if the server has
/// stopped reading.
///
/// [`is_connected`](Self::is_connected) and [`last_error`](Self::last_error) report what
/// the worker last saw, without blocking.
pub struct OsdLink {
    slot: Arc<Slot<Message>>,
    prefs: Arc<PrefsCell>,
    worker: Option<JoinHandle<()>>,
    state: Arc<WorkerState>,
    status: Arc<LinkStatus>,
}

/// What the worker last saw of the pipe, readable from any thread without waiting on it.
#[derive(Default)]
struct LinkStatus {
    connected: AtomicBool,
    error: Mutex<Option<String>>,
}

impl LinkStatus {
    /// The connection is admitted (its `Hello` was followed by a `Ping` that still wrote): up,
    /// and the error is cleared.
    fn connected(&self) {
        *WorkerState::lock(&self.error) = None;
        self.connected.store(true, Ordering::SeqCst);
    }

    /// A connect or a write failed: down, and `text` is the latest error.
    fn failed(&self, text: String) {
        self.connected.store(false, Ordering::SeqCst);
        *WorkerState::lock(&self.error) = Some(text);
    }

    fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    fn last_error(&self) -> Option<String> {
        WorkerState::lock(&self.error).clone()
    }
}

/// What drop needs to know about the worker.
#[derive(Default)]
struct WorkerState {
    /// A real handle to the worker thread while it runs, used to cancel a blocked write.
    thread: Mutex<Option<OwnedHandle>>,
    done: Mutex<bool>,
    finished: Condvar,
}

impl WorkerState {
    fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait_done(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let mut done = Self::lock(&self.done);
        while !*done {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            done = self
                .finished
                .wait_timeout(done, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        true
    }

    fn cancel_worker_io(&self) {
        if let Some(handle) = Self::lock(&self.thread).as_ref() {
            // SAFETY: the handle stays valid while the guard is held.
            unsafe {
                let _ = CancelSynchronousIo(handle.0);
            }
        }
    }
}

/// Publishes the worker thread to drop and signals when the worker ends.
struct Registration<'a>(&'a WorkerState);

impl<'a> Registration<'a> {
    fn new(state: &'a WorkerState) -> Self {
        if let Ok(handle) = duplicate_current_thread() {
            *WorkerState::lock(&state.thread) = Some(handle);
        }
        Self(state)
    }
}

impl Drop for Registration<'_> {
    fn drop(&mut self) {
        *WorkerState::lock(&self.0.thread) = None;
        *WorkerState::lock(&self.0.done) = true;
        self.0.finished.notify_all();
    }
}

impl OsdLink {
    /// Starts the worker for the pipe `name` and sends only to the installed helper
    /// ([`ServerTrust::Installed`]: a server more trusted than this process). The pipe need
    /// not exist yet.
    #[must_use]
    pub fn start(name: String) -> Self {
        Self::start_with(name, ServerTrust::Installed)
    }

    /// [`start`](Self::start) with an explicit trust rule. [`ServerTrust::DevSameUser`] is for
    /// an unsigned dev helper and tests only.
    #[must_use]
    pub fn start_with(name: String, trust: ServerTrust) -> Self {
        let slot = Arc::new(Slot::new());
        let prefs = Arc::new(PrefsCell::default());
        let state = Arc::new(WorkerState::default());
        let status = Arc::new(LinkStatus::default());
        let worker = {
            let link = Shared {
                slot: Arc::clone(&slot),
                prefs: Arc::clone(&prefs),
                status: Arc::clone(&status),
            };
            let state = Arc::clone(&state);
            std::thread::spawn(move || {
                let _registration = Registration::new(&state);
                run(&name, trust, &link);
            })
        };
        Self {
            slot,
            prefs,
            worker: Some(worker),
            state,
            status,
        }
    }

    /// Whether the worker holds a connection to a trusted server that admitted it: the `Hello`
    /// went out and, [`ADMIT`] later, a `Ping` still wrote (a helper that rejects the client,
    /// for example one speaking another protocol version, has closed the pipe by then).
    ///
    /// True from that proof until a write or the next connect fails. A server
    /// that goes away while nothing is sent is noticed at the next send, so pair this with
    /// [`HelperProcess::has_exited`](crate::HelperProcess::has_exited). Never blocks.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.status.is_connected()
    }

    /// The latest connect or write failure (no server, busy, untrusted server, broken pipe),
    /// or `None` since the last successful connect. Never waits on the worker: the lock it
    /// takes is only held to swap the text.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.status.last_error()
    }

    /// Queues a message; a message not yet sent is replaced. Never blocks.
    ///
    /// # Errors
    /// Returns [`EncodeError`] when the message is out of range.
    pub fn send(&self, message: Message) -> Result<(), EncodeError> {
        encode(&message)?;
        self.slot.put(message);
        Ok(())
    }

    /// Sets the monitor, the hold and the pill look the helper uses. Unlike [`send`](Self::send) it is never
    /// replaced by a later message: the worker writes it once (within [`POLL`] when idle) and
    /// again after every admitted `Hello`, so a restarted helper gets it back. Never blocks.
    ///
    /// # Errors
    /// Returns [`EncodeError::PathTooLong`] for a path over the protocol's bound.
    pub fn set_prefs(&self, display: String, hold_ms: u16, look: Look) -> Result<(), EncodeError> {
        let prefs = Message::Prefs {
            display,
            hold_ms,
            look,
        };
        encode(&prefs)?;
        self.prefs.set(prefs);
        Ok(())
    }
}

/// What the worker shares with the link.
struct Shared {
    slot: Arc<Slot<Message>>,
    prefs: Arc<PrefsCell>,
    status: Arc<LinkStatus>,
}

impl Drop for OsdLink {
    fn drop(&mut self) {
        self.slot.put(Message::Bye);
        self.slot.close();
        let mut finished = self.state.wait_done(DROP_GRACE);
        if !finished {
            // The worker is probably blocked in a write to a server that stopped reading.
            // It may not be inside the call yet, so cancel repeatedly.
            for _ in 0..10 {
                self.state.cancel_worker_io();
                finished = self.state.wait_done(DROP_CANCEL / 10);
                if finished {
                    break;
                }
            }
        }
        if let Some(worker) = self.worker.take()
            && finished
        {
            let _ = worker.join();
        }
        // An unfinished worker is detached; it exits as soon as its call returns.
    }
}

/// Waits for the next connect attempt, keeping the latest message. True while it is not due yet.
fn wait_for_retry(
    next_attempt: Instant,
    carry: &mut Option<Message>,
    slot: &Slot<Message>,
) -> bool {
    let now = Instant::now();
    if now >= next_attempt {
        return false;
    }
    if let Some(newer) = slot.take_wait(next_attempt - now) {
        *carry = Some(newer);
    }
    true
}

fn run(name: &str, trust: ServerTrust, link: &Shared) {
    let (slot, status) = (&*link.slot, &*link.status);
    let wide_name = wide(name);
    let mut connection: Option<OwnedHandle> = None;
    let mut carry: Option<Message> = None;
    // The generation of `Prefs` this connection has; 0 after every connect.
    let mut prefs_sent = 0;
    let mut next_attempt = Instant::now();
    let mut connected_at = next_attempt;
    let mut last_write = next_attempt;
    let mut admit_at: Option<Instant> = None; // set while a connection awaits admission
    loop {
        if let Some(newer) = slot.take_wait(Duration::ZERO) {
            carry = Some(newer);
        }
        let Some(pipe) = connection.as_ref() else {
            let times = (&mut next_attempt, &mut connected_at);
            match reconnect(&wide_name, trust, link, &mut carry, times) {
                ControlFlow::Break(()) => return,
                ControlFlow::Continue(Some(pipe)) => {
                    connection = Some(pipe);
                    admit_at = Some(Instant::now() + ADMIT);
                    prefs_sent = 0;
                }
                ControlFlow::Continue(None) => {}
            }
            continue;
        };
        if let Some(at) = admit_at
            && carry != Some(Message::Bye)
        {
            match admission_step(pipe, at, &mut carry, slot, status) {
                Admission::Waiting => {}
                Admission::Closed => return,
                Admission::Admitted => (admit_at, last_write) = (None, Instant::now()),
                Admission::Dropped => {
                    (admit_at, connection, next_attempt) = (None, None, connected_at + RETRY);
                }
            }
            continue;
        }
        // Before any queued level, so the helper places that level on the right monitor.
        match send_prefs(pipe, &link.prefs, &mut prefs_sent, status) {
            PrefsWrite::Nothing => {}
            PrefsWrite::Wrote(at) => {
                last_write = at;
                continue;
            }
            PrefsWrite::Failed => {
                (connection, next_attempt) = (None, connected_at + RETRY);
                continue;
            }
        }
        if carry.is_none() {
            carry = slot.take_wait(POLL);
            // A message woke the wait: back to the top, so prefs set meanwhile go first.
            if carry.is_some() || !slot.is_closed() && !ping_due(last_write, Instant::now()) {
                continue;
            }
            if slot.is_closed() {
                return;
            }
            // Idle: keep the admitted connection alive inside the server's idle timeout.
            carry = Some(Message::Ping);
        }
        let Some(message) = carry.take() else {
            continue;
        };
        let sent = write(pipe, &message);
        if message == Message::Bye {
            return;
        }
        match sent {
            Ok(()) => last_write = Instant::now(),
            Err(error) => {
                status.failed(format!("write: {error}"));
                connection = None;
                // A connection that died within a second must not cause a tight reconnect loop.
                next_attempt = connected_at + RETRY;
                // A lost ping is not worth resending: the reconnect's Hello does its job.
                carry = (message != Message::Ping).then_some(message);
            }
        }
    }
}

/// One connect attempt once `times.0` (the next attempt) is due; `times.1` records when it
/// started. `Break` when the link was dropped; `Continue(None)` while waiting or after a failed
/// attempt (the next one is then [`RETRY`] later).
fn reconnect(
    wide_name: &[u16],
    trust: ServerTrust,
    link: &Shared,
    carry: &mut Option<Message>,
    times: (&mut Instant, &mut Instant),
) -> ControlFlow<(), Option<OwnedHandle>> {
    let (next_attempt, connected_at) = times;
    if link.slot.is_closed() {
        return ControlFlow::Break(());
    }
    if wait_for_retry(*next_attempt, carry, &link.slot) {
        return ControlFlow::Continue(None);
    }
    *connected_at = Instant::now();
    match connect(wide_name, trust) {
        Ok(pipe) => ControlFlow::Continue(Some(pipe)),
        Err(error) => {
            link.status.failed(error);
            *next_attempt = *connected_at + RETRY;
            ControlFlow::Continue(None)
        }
    }
}

/// What [`send_prefs`] did.
enum PrefsWrite {
    /// The connection already has the newest `Prefs`.
    Nothing,
    /// It was written at this time.
    Wrote(Instant),
    /// The write failed; the error is in the status.
    Failed,
}

/// Writes the stored `Prefs` when this connection lacks the newest one.
fn send_prefs(
    pipe: &OwnedHandle,
    prefs: &PrefsCell,
    sent: &mut u64,
    status: &LinkStatus,
) -> PrefsWrite {
    let Some((generation, message)) = prefs.newer_than(*sent) else {
        return PrefsWrite::Nothing;
    };
    match write(pipe, &message) {
        Ok(()) => {
            *sent = generation;
            PrefsWrite::Wrote(Instant::now())
        }
        Err(error) => {
            status.failed(format!("write: {error}"));
            PrefsWrite::Failed
        }
    }
}

/// Where a connection stands while it waits for its proof of admission.
enum Admission {
    /// The [`ADMIT`] window is still open.
    Waiting,
    /// The link was dropped meanwhile.
    Closed,
    /// The proof `Ping` wrote: the link is up.
    Admitted,
    /// The proof `Ping` failed: the server dropped the client.
    Dropped,
}

/// One step of the admission wait. Inside the window nothing is written and the latest message
/// waits in `carry`; after it, a `Ping` that still writes marks the link up.
fn admission_step(
    pipe: &OwnedHandle,
    at: Instant,
    carry: &mut Option<Message>,
    slot: &Slot<Message>,
    status: &LinkStatus,
) -> Admission {
    let now = Instant::now();
    if now < at {
        if let Some(newer) = slot.take_wait(at - now) {
            *carry = Some(newer);
        } else if slot.is_closed() {
            return Admission::Closed;
        }
        return Admission::Waiting;
    }
    match write(pipe, &Message::Ping) {
        Ok(()) => {
            status.connected();
            Admission::Admitted
        }
        Err(error) => {
            status.failed(format!("admission: {error}"));
            Admission::Dropped
        }
    }
}

/// Opens the pipe, checks that this user's process serves it and sends `Hello`.
/// The error text says why not: no server, busy, not ours, or the `Hello` write failed.
fn connect(wide_name: &[u16], trust: ServerTrust) -> Result<OwnedHandle, String> {
    let pipe = match open_client(wide_name) {
        Ok(pipe) => pipe,
        Err(e) if e.code() == ERROR_PIPE_BUSY.to_hresult() => {
            // SAFETY: `wide_name` is NUL-terminated and outlives the call.
            if !unsafe { WaitNamedPipeW(PCWSTR(wide_name.as_ptr()), 500) }.as_bool() {
                return Err(String::from("open: the pipe stayed busy"));
            }
            open_client(wide_name).map_err(|e| format!("open: {e}"))?
        }
        Err(e) => return Err(format!("open: {e}")),
    };
    // Never send to a server of another user, in an AppContainer or at a level `trust`
    // refuses: close and try again later.
    match server_is_trusted_for(&pipe, trust) {
        Ok(true) => {}
        Ok(false) => return Err(String::from(UNTRUSTED)),
        Err(FactsError::AccessDenied) => {
            return Err(format!("{UNTRUSTED}: its process cannot be opened"));
        }
        Err(FactsError::Os(error)) => return Err(format!("checking the pipe server: {error}")),
    }
    let hello = Message::Hello {
        client_pid: std::process::id(),
    };
    write(&pipe, &hello).map_err(|e| format!("hello: {e}"))?;
    Ok(pipe)
}

fn write(pipe: &OwnedHandle, message: &Message) -> Result<(), String> {
    let bytes = encode(message).map_err(|e| e.to_string())?;
    let mut written = 0u32;
    // SAFETY: the handle is open and the buffer outlives the synchronous call.
    unsafe { WriteFile(pipe.0, Some(&bytes), Some(&raw mut written), None) }
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
