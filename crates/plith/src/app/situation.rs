//! The app side of game detection: keeps the last measured facts, classifies them and logs a
//! `situation:` line when anything changes. It decides nothing yet; `away` still follows the raw
//! fullscreen flag.

use super::state::App;
use plith_core::settings::games::Games;
use plith_core::situation::{Quns, Signals, Situation, classify};
use plith_shell::{ForegroundFacts, KnownGames};

/// The classifier's memory: the last facts of each kind and the last logged signals.
#[derive(Debug, Default)]
pub(super) struct SituationState {
    known: KnownGames,
    facts: ForegroundFacts,
    fullscreen: bool,
    logged: Option<Signals>,
}

/// The signals for the last facts, the fullscreen flag and the two game lists.
pub(super) fn build_signals(
    facts: &ForegroundFacts,
    fullscreen: bool,
    known: &KnownGames,
    listed: &Games,
) -> Signals {
    let exe = facts.exe.clone();
    Signals {
        fullscreen,
        quns: facts.quns,
        known_game: exe.as_deref().is_some_and(|e| known.contains(e)),
        listed: exe.as_deref().is_some_and(|e| listed.contains(e)),
        exe,
        same_monitor: facts.same_monitor,
    }
}

fn quns_name(quns: Quns) -> &'static str {
    match quns {
        Quns::Clear => "clear",
        Quns::D3dFullscreen => "d3d",
        Quns::Busy => "busy",
        Quns::Presentation => "presentation",
        Quns::Failed => "failed",
    }
}

/// The text of the `situation:` log line; `report_us` is `None` for a fullscreen-only event.
pub(super) fn situation_line(signals: &Signals, report_us: Option<u32>) -> String {
    let name = match classify(signals) {
        Situation::Desktop => "desktop",
        Situation::Game { .. } => "game",
        Situation::OtherFullscreen => "other",
    };
    format!(
        "situation: {name} exe={} quns={} fullscreen={} known={} listed={} monitor={} report_us={}",
        signals.exe.as_deref().unwrap_or("-"),
        quns_name(signals.quns),
        signals.fullscreen,
        signals.known_game,
        signals.listed,
        if signals.same_monitor {
            "same"
        } else {
            "other"
        },
        report_us.map_or_else(|| String::from("-"), |us| us.to_string()),
    )
}

impl SituationState {
    /// Records a measured foreground and returns the line to log, if the signals changed.
    pub(super) fn on_facts(&mut self, facts: ForegroundFacts, listed: &Games) -> Option<String> {
        let report_us = facts.report_us;
        self.facts = facts;
        self.changed(listed, Some(report_us))
    }

    /// Records the fullscreen flag and returns the line to log, if the signals changed.
    pub(super) fn on_fullscreen(&mut self, on: bool, listed: &Games) -> Option<String> {
        self.fullscreen = on;
        self.changed(listed, None)
    }

    fn changed(&mut self, listed: &Games, report_us: Option<u32>) -> Option<String> {
        let signals = build_signals(&self.facts, self.fullscreen, &self.known, listed);
        if self.logged.as_ref() == Some(&signals) {
            return None;
        }
        let line = situation_line(&signals, report_us);
        self.logged = Some(signals);
        Some(line)
    }

    /// Whether the foreground exe is not in the Windows game list yet.
    fn wants_reload(&self) -> bool {
        let exe = self.facts.exe.as_deref();
        exe.is_some_and(|exe| !self.known.contains(exe))
    }

    /// Replaces the games Windows knows.
    pub(super) fn set_known(&mut self, known: KnownGames) {
        self.known = known;
    }
}

impl App {
    /// Reads the games Windows knows, once at start.
    pub fn load_known_games(&mut self) {
        self.situation.set_known(KnownGames::load());
    }

    /// A fullscreen window opened or closed; Windows may have just learned a new game.
    pub(super) fn situation_fullscreen(&mut self, on: bool) {
        if on && self.situation.wants_reload() {
            self.load_known_games();
        }
        if let Some(line) = self.situation.on_fullscreen(on, &self.settings.games) {
            self.log.line(&line);
        }
    }

    /// The foreground changed.
    pub(super) fn situation_foreground(&mut self, facts: ForegroundFacts) {
        if let Some(line) = self.situation.on_facts(facts, &self.settings.games) {
            self.log.line(&line);
        }
    }
}

#[cfg(test)]
mod tests;
