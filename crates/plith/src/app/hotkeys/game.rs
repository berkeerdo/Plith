//! The game key: puts the app in front on the games list, or takes it off.

use super::super::state::App;
use plith_core::settings::change::SettingChange;
use plith_shell::ForegroundFacts;

/// Processes that never go on the list: the shell and Plith itself.
const NEVER: [&str; 3] = ["plith.exe", "plith-osd.exe", "explorer.exe"];

impl App {
    /// Keeps the probe the game key measures the foreground with.
    pub fn attach_foreground(&mut self, probe: impl Fn() -> ForegroundFacts + 'static) {
        self.parity.foreground = Some(Box::new(probe));
    }

    /// The game key fired: toggles the foreground app on the list. The change path saves the
    /// list and classifies the foreground again; then presence shows the hint line.
    pub(super) fn game_key(&mut self) {
        let exe = self
            .parity
            .foreground
            .as_ref()
            .and_then(|probe| probe().exe);
        let Some(exe) = exe else {
            self.log.line("hotkey: game (no app)");
            return;
        };
        if NEVER.iter().any(|name| exe.eq_ignore_ascii_case(name)) {
            self.log.line("hotkey: game (shell)");
            return;
        }
        self.situation.hold = true;
        self.change(SettingChange::GameToggle(exe.clone()));
        let listed = self.settings.games.contains(&exe);
        self.log.line(&format!(
            "hotkey: game {exe} {}",
            if listed { "listed" } else { "unlisted" }
        ));
        self.presence_toggled(&exe, listed);
    }
}

#[cfg(test)]
mod tests;
