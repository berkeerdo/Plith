//! Which monitor the island starts on. The window is created on it, so the display key is read
//! before the shell exists, ahead of the full settings load.

use super::idle_wiring::is_normal;
use super::state::App;
use crate::settings_file;
use plith_core::launch::Launch;
use plith_core::settings::{Settings, parse};
use plith_shell::Shell;
use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

/// The chosen monitor's device path in the settings text `text`; empty for the primary.
#[must_use]
pub fn path_in(text: &str) -> String {
    parse(text).0.display.monitor_path
}

/// The chosen monitor's device path for this run: the settings file's in a normal run, empty
/// (the primary) in a probing run or when the file cannot be read. The full load logs the
/// file's problems later.
#[must_use]
pub fn start_path(launch: &Launch) -> String {
    if !is_normal(launch) {
        return String::new();
    }
    settings_file::default_path()
        .and_then(fs::read_to_string)
        .map(|text| path_in(&text))
        .unwrap_or_default()
}

/// Hands the shell the run's choice (its first resolve logs where the island went) and lets
/// the app move the island when the user picks another monitor.
pub fn attach(shell: &Shell, app: &Rc<RefCell<App>>, settings: &Settings) {
    shell.set_monitor_choice(settings.display.monitor_path.clone());
    let chooser = shell.display_chooser();
    app.borrow_mut()
        .attach_display_choice(Box::new(move |path| chooser.choose(path)));
}

#[cfg(test)]
mod tests;
