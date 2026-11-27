//! Starts the Windows accent watcher of a normal run: a colour change posts one wake, and the
//! UI thread reads the value there. Probing runs never follow the system accent.

use super::idle_wiring;
use super::state::App;
use plith_core::launch::Launch;
use plith_core::theme::colour::Rgb;
use plith_host::log::LogFile;
use plith_shell::Shell;
use plith_system::accent::AccentWatch;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Starts the watcher and hands its reader to the app; it owns the watcher, so the event
/// handler is revoked when the app drops. A failed start is logged and the app keeps the pack's
/// own accent.
pub fn start(launch: &Launch, log: &Arc<LogFile>, shell: &Shell, app: &Rc<RefCell<App>>) {
    if !idle_wiring::is_normal(launch) {
        return;
    }
    let waker = shell.ui_waker();
    match AccentWatch::start(move || waker.wake()) {
        Ok(watch) => app
            .borrow_mut()
            .attach_accent(Box::new(move || watch.current().map(|c| Rgb(c.0)))),
        Err(error) => log.line(&format!("accent: not followed: {error}")),
    }
}
