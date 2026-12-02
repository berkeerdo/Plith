//! The summon, brighter, dimmer and game hotkeys and the output pin, wired to the app.

use super::state::App;
use plith_core::hotkey::{Hotkey, HotkeyId};
use plith_shell::ForegroundFacts;
use plith_shell::hotkeys::{Bound, Hotkeys};
use plith_system::brightness::step::step_level;

/// What the app keeps for the parity features: the registry of the notch window (absent in tests
/// and before the window exists), how the last registration went and one log flag.
pub(super) struct ParityHost {
    hotkeys: Option<Hotkeys>,
    bound: [(HotkeyId, Bound); HotkeyId::COUNT],
    /// Measures the foreground when the game key fires; absent in tests until one is attached.
    foreground: Option<Box<dyn Fn() -> ForegroundFacts>>,
    no_device_logged: bool,
    /// The last level written and when: a held key steps from it until the readback catches up.
    pending: Option<(u8, f64)>,
}

impl Default for ParityHost {
    fn default() -> Self {
        Self {
            hotkeys: None,
            foreground: None,
            bound: HotkeyId::ALL.map(|id| (id, Bound::Unbound)),
            no_device_logged: false,
            pending: None,
        }
    }
}

/// How long a key may rest before the next press steps from the level the display reports.
const PENDING_IDLE_S: f64 = 0.5;

/// The word of an id in the log.
fn name(id: HotkeyId) -> &'static str {
    match id {
        HotkeyId::Summon => "summon",
        HotkeyId::Brighter => "brighter",
        HotkeyId::Dimmer => "dimmer",
        HotkeyId::Game => "game",
    }
}

fn status(bound: Bound) -> String {
    match bound {
        Bound::Ok => String::from("ok"),
        Bound::Unbound => String::from("unbound"),
        Bound::Taken => String::from("taken"),
        Bound::Failed(code) => format!("failed {code}"),
    }
}

impl App {
    /// Once the notch window exists: registers the hotkeys and tells the services the pin.
    pub fn start_parity(&mut self, hwnd: isize) {
        self.parity.hotkeys = Some(Hotkeys::new(hwnd));
        self.apply_hotkeys();
        self.apply_pin();
    }

    /// How each hotkey registration went last.
    #[must_use]
    pub fn bound(&self) -> [(HotkeyId, Bound); HotkeyId::COUNT] {
        self.parity.bound
    }

    /// Registers the hotkeys of the settings again and logs how each one went. Without a window
    /// (tests) nothing is registered and every id reads `Unbound`.
    pub fn apply_hotkeys(&mut self) {
        let set = HotkeyId::ALL.map(|id| (id, self.settings.parity.hotkey(id)));
        let bound = match &mut self.parity.hotkeys {
            Some(hotkeys) => hotkeys.apply(set),
            None => set.map(|(id, _)| (id, Bound::Unbound)),
        };
        self.parity.bound = bound;
        self.log_bound();
    }

    /// Frees the combinations while a settings window captures keys.
    pub fn suspend_hotkeys(&mut self) {
        if let Some(hotkeys) = &mut self.parity.hotkeys {
            hotkeys.suspend();
        }
    }

    /// Registers the combinations again after a capture.
    pub fn resume_hotkeys(&mut self) {
        if let Some(hotkeys) = &mut self.parity.hotkeys {
            self.parity.bound = hotkeys.resume();
            self.log_bound();
        }
    }

    fn log_bound(&self) {
        let parts: Vec<String> = self
            .parity
            .bound
            .iter()
            .map(|&(id, bound)| {
                let text = self
                    .settings
                    .parity
                    .hotkey(id)
                    .map_or_else(|| String::from("-"), Hotkey::to_text);
                format!("{}={text} {}", name(id), status(bound))
            })
            .collect();
        self.log.line(&format!("hotkeys: {}", parts.join(" ")));
    }

    /// Tests: a summon key bound and registered, so the open hint is truthful.
    #[cfg(test)]
    pub(super) fn bind_summon_for_test(&mut self) {
        let key = Hotkey::new(plith_core::hotkey::Mods::CTRL, 0x42);
        self.settings.parity.summon = key;
        self.parity.bound = HotkeyId::ALL.map(|id| {
            let ok = id == HotkeyId::Summon;
            (id, if ok { Bound::Ok } else { Bound::Unbound })
        });
    }

    /// Sends the pinned output to the services; an empty id unpins.
    pub fn apply_pin(&mut self) {
        let id = Some(self.settings.parity.pin_id.clone()).filter(|id| !id.is_empty());
        if let Some(feed) = &mut self.feed {
            feed.services().set_output_pin(id);
        }
    }

    /// A registered combination was pressed.
    pub(super) fn on_hotkey(&mut self, id: HotkeyId) {
        match id {
            HotkeyId::Summon => self.summon(),
            HotkeyId::Brighter => self.step_brightness(true),
            HotkeyId::Dimmer => self.step_brightness(false),
            HotkeyId::Game => self.game_key(),
        }
    }

    /// Opens the island, or collapses it when open; nothing while the screen is locked or off.
    /// Away (a game or another fullscreen window) asks presence, which brings the island back
    /// unless the game has exclusive fullscreen.
    fn summon(&mut self) {
        let s = self.mailbox.latest().scene.suppression;
        if s.display_off || s.locked {
            self.log.line("hotkey: summon (suppressed)");
            return;
        }
        if !self.presence_summon() {
            self.log.line("hotkey: summon (exclusive game)");
            return;
        }
        self.log.line("hotkey: summon");
        if self.mailbox.latest().scene.expanded {
            self.collapse_now();
        } else {
            self.expand();
        }
    }

    /// Moves the first display's brightness one step; writes only when the level changes.
    fn step_brightness(&mut self, up: bool) {
        let level = self
            .feed
            .as_ref()
            .and_then(|feed| feed.facts().system.brightness.as_ref().map(|(_, p)| *p));
        let Some(level) = level else {
            if !self.parity.no_device_logged {
                self.parity.no_device_logged = true;
                self.log.line("hotkey: no brightness device");
            }
            return;
        };
        let now = (self.now)();
        let base = match self.parity.pending {
            Some((target, at)) if now - at < PENDING_IDLE_S && target != level => target,
            _ => level,
        };
        let step = i8::try_from(self.settings.parity.step.percent()).unwrap_or(10);
        let next = step_level(base, if up { step } else { -step });
        if next == base {
            return;
        }
        let word = if up { "brighter" } else { "dimmer" };
        self.log.line(&format!("hotkey: {word} {base} -> {next}"));
        if let Some(feed) = &mut self.feed {
            feed.services().set_brightness(next);
        }
        self.parity.pending = Some((next, now));
    }
}

mod game;

#[cfg(test)]
mod tests;
