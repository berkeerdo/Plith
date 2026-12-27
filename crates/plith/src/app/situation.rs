//! The app side of game detection: keeps the last measured facts, classifies them, logs a
//! `situation:` line when anything changes and hands the situation to presence (`presence.rs`),
//! which decides whether the island is on screen.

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
    /// The last logged signals with the raw flag and covers.
    logged: Option<(Signals, bool, bool)>,
    /// A game key press is changing the list and will hand presence the new situation itself.
    pub(super) hold: bool,
    /// The exe the Windows game list was last reloaded for: one reload per new exe.
    reloaded_for: Option<String>,
    /// The demo's notification state for its next foreground facts; `Some` once a demo step
    /// fed facts, and then a fresh reading is this state, not the probe's.
    demo_quns: Option<Quns>,
    /// A demo foreground named `demo.exe`: it counts as a game Windows knows, in this run only.
    demo_known: bool,
    /// Reads the notification state now; absent in tests until one is attached.
    probe: QunsProbe,
}

/// The source of a fresh notification state (`SHQueryUserNotificationState` in a run).
#[derive(Default)]
pub(super) struct QunsProbe(Option<Box<dyn Fn() -> Quns>>);

impl std::fmt::Debug for QunsProbe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() {
            "QunsProbe(attached)"
        } else {
            "QunsProbe(none)"
        })
    }
}

/// The one exe a demo script may fake as a known game.
const DEMO_EXE: &str = "demo.exe";

/// Whether the foreground counts as fullscreen. The monitor-wide flag says something is
/// fullscreen; only a foreground that covers its monitor is it, so a terminal in front of a
/// game on the same monitor is the desktop. The cover check gates only an exe that is neither
/// known nor listed: a known or listed game under the flag stays a game, because its window
/// may be a few pixels off the monitor rect or a popup of the same game. A known or listed
/// game that covers its monitor is fullscreen without the flag: the shell's notification can
/// stop arriving for a whole session (2026-12-05, Rainbow Six: `flag=false covers=true`).
pub(super) fn fullscreen_signal(flag: bool, covers: bool, game_listed_or_known: bool) -> bool {
    (flag && covers) || (game_listed_or_known && (flag || covers))
}

/// The signals for the last facts, the fullscreen flag and the two game lists.
pub(super) fn build_signals(
    facts: &ForegroundFacts,
    fullscreen: bool,
    known: &KnownGames,
    listed: &Games,
) -> Signals {
    let exe = facts.exe.clone();
    let known_game = exe.as_deref().is_some_and(|e| known.contains(e));
    let listed = exe.as_deref().is_some_and(|e| listed.contains(e));
    Signals {
        fullscreen: fullscreen_signal(fullscreen, facts.covers, known_game || listed),
        quns: facts.quns,
        known_game,
        listed,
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
/// `flag` is the raw fullscreen flag and `covers` the foreground's own cover check; both are
/// shown next to the combined `fullscreen` so a log says why the island stayed.
pub(super) fn situation_line(
    signals: &Signals,
    flag: bool,
    covers: bool,
    report_us: Option<u32>,
) -> String {
    let name = match classify(signals) {
        Situation::Desktop => "desktop",
        Situation::Game { .. } => "game",
        Situation::OtherFullscreen => "other",
        Situation::Film { .. } => "film",
    };
    format!(
        "situation: {name} exe={} quns={} flag={flag} covers={covers} fullscreen={} known={} listed={} monitor={} report_us={}",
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

    /// The list changed: returns the line to log, if the signals changed.
    pub(super) fn on_list(&mut self, listed: &Games) -> Option<String> {
        self.changed(listed, None)
    }

    /// Records the fullscreen flag. Nothing is classified or logged: the foreground report the
    /// shell sends right after carries the notification state measured after the flip.
    pub(super) fn on_fullscreen(&mut self, on: bool) {
        self.fullscreen = on;
    }

    /// Reads the notification state again (the demo's in a demo) into the last facts and
    /// returns the line to log, if the signals changed. Nothing happens without a probe.
    pub(super) fn reread_quns(&mut self, listed: &Games) -> Option<String> {
        self.facts.quns = match self.demo_quns {
            Some(quns) => quns,
            None => (self.probe.0.as_ref()?)(),
        };
        self.changed(listed, None)
    }

    fn changed(&mut self, listed: &Games, report_us: Option<u32>) -> Option<String> {
        let signals = build_signals(&self.facts, self.fullscreen, &self.known, listed);
        // The raw flag and covers are part of the key: a change in either logs a line even when
        // the combined signal stays the same.
        let key = (signals, self.fullscreen, self.facts.covers);
        if self.logged.as_ref() == Some(&key) {
            return None;
        }
        let line = situation_line(&key.0, key.1, key.2, report_us);
        self.logged = Some(key);
        Some(line)
    }

    /// Whether to reload the Windows game list: the foreground exe is not in it and it was not
    /// reloaded for this exe yet. A true answer records the exe.
    pub(super) fn take_reload(&mut self) -> bool {
        let Some(exe) = self.facts.exe.as_deref() else {
            return false;
        };
        if self.known.contains(exe) || self.reloaded_for.as_deref() == Some(exe) {
            return false;
        }
        self.reloaded_for = Some(exe.to_owned());
        true
    }

    /// The process in front and its packaged id.
    pub(super) fn front(&self) -> (Option<&str>, Option<&str>) {
        (self.facts.exe.as_deref(), self.facts.aumid.as_deref())
    }

    /// What the last facts and the fullscreen flag say.
    pub(super) fn current(&self, listed: &Games) -> Situation {
        classify(&build_signals(
            &self.facts,
            self.fullscreen,
            &self.known,
            listed,
        ))
    }

    /// Replaces the games Windows knows.
    pub(super) fn set_known(&mut self, known: KnownGames) {
        self.known = known;
        if self.demo_known {
            self.known.insert(DEMO_EXE);
        }
    }

    /// The facts a demo `foreground` step feeds: this exe on the island's monitor with the
    /// demo's notification state. Only `demo.exe` becomes a known game.
    pub(super) fn demo_foreground(&mut self, exe: Option<String>) -> ForegroundFacts {
        if exe.as_deref() == Some(DEMO_EXE) {
            self.demo_known = true;
            self.known.insert(DEMO_EXE);
        }
        let quns = *self.demo_quns.get_or_insert_default();
        ForegroundFacts {
            exe,
            aumid: None,
            same_monitor: true,
            covers: true,
            quns,
            report_us: 0,
        }
    }

    /// The facts a demo `quns` step feeds: the last facts with the new notification state.
    pub(super) fn demo_quns(&mut self, quns: Quns) -> ForegroundFacts {
        self.demo_quns = Some(quns);
        ForegroundFacts {
            quns,
            report_us: 0,
            ..self.facts.clone()
        }
    }
}

impl App {
    /// Reads the games Windows knows, once at start.
    pub fn load_known_games(&mut self) {
        self.situation.set_known(KnownGames::load());
    }

    /// Keeps the source of fresh notification states (summon and the open hint read it).
    pub fn attach_quns(&mut self, probe: impl Fn() -> Quns + 'static) {
        self.situation.probe = QunsProbe(Some(Box::new(probe)));
    }

    /// A fullscreen window opened or closed. Only the flag is kept: the foreground report that
    /// follows classifies with a notification state measured after the flip.
    pub(super) fn situation_fullscreen(&mut self, on: bool) {
        self.situation.on_fullscreen(on);
    }

    /// The foreground measured at start: a run started over a game starts away.
    /// `ABN_FULLSCREENAPP` reports only changes, so the fullscreen flag is seeded from
    /// `covers` (the foreground window covers its monitor), counted only on the island's
    /// monitor. A covering window that is no known or listed game is other fullscreen.
    pub fn start_situation(&mut self, mut facts: ForegroundFacts, covers: bool) {
        facts.covers = covers;
        self.situation.fullscreen = covers && facts.same_monitor;
        self.situation_foreground(facts);
    }

    /// The foreground changed. Over a fullscreen window, Windows may have just learned a new
    /// game: its list is read again once per new exe.
    pub(super) fn situation_foreground(&mut self, facts: ForegroundFacts) {
        if let Some(line) = self.situation.on_facts(facts, &self.settings.games) {
            self.log.line(&line);
        }
        if self.situation.fullscreen && self.situation.take_reload() {
            self.load_known_games();
            if let Some(line) = self.situation.on_list(&self.settings.games) {
                self.log.line(&line);
            }
        }
        self.situation_to_presence();
    }

    /// The games list changed: the same facts are classified against the new list.
    pub(super) fn situation_relisted(&mut self) {
        if !self.situation.hold {
            self.situation_reclassify();
        } else if let Some(line) = self.situation.on_list(&self.settings.games) {
            self.log.line(&line);
        }
    }

    /// Classifies the kept facts again and hands the answer to presence (a demo fullscreen
    /// step, a list change).
    pub(super) fn situation_reclassify(&mut self) {
        if let Some(line) = self.situation.on_list(&self.settings.games) {
            self.log.line(&line);
        }
        self.situation_to_presence();
    }

    /// Reads the notification state again and classifies: the moments that put the island over
    /// a game (the open hint, a summon) never trust an older reading.
    pub(super) fn fresh_situation(&mut self) -> Situation {
        if let Some(line) = self.situation.reread_quns(&self.settings.games) {
            self.log.line(&line);
        }
        self.situation_now()
    }

    /// What the last facts say, with film mode applied.
    pub(super) fn situation_now(&mut self) -> Situation {
        let base = self.situation.current(&self.settings.games);
        self.film_situation(base)
    }

    /// Classifies the kept facts and hands the answer to presence.
    pub(super) fn situation_to_presence(&mut self) {
        let situation = self.situation_now();
        self.presence_situation(&situation);
    }
}

#[cfg(test)]
mod tests;
