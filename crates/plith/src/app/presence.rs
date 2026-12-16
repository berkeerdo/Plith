//! The app side of presence: feeds the situation and the summon hotkey to `Presence` and
//! applies the island it answers to the window and to `Suppression.away`.

use super::idle_wiring::language_of;
use super::state::App;
use plith_core::hotkey::HotkeyId;
use plith_core::lang::Lang;
use plith_core::presence::{Hint, Island, Presence, hint_fits, hint_line};
use plith_core::situation::Situation;
use plith_shell::hotkeys::{Bound, key_label};
use plith_shell::{AwayHandle, CLICK_THROUGH_LAYERED};

/// Hides and shows the island window. A trait so tests can use a fake.
pub trait IslandWindow {
    /// Hides the window, or shows it again once a frame of the new scene was presented.
    fn set_away(&self, away: bool);

    /// Lets clicks pass through the window, or takes them again.
    fn set_click_through(&self, on: bool);

    /// Starts or stops the pointer sampler the gate reads. `false` means it could not start.
    fn set_sampling(&self, on: bool) -> bool;
}

impl IslandWindow for AwayHandle {
    fn set_away(&self, away: bool) {
        AwayHandle::set_away(self, away);
    }

    fn set_click_through(&self, on: bool) {
        AwayHandle::set_click_through(self, on);
    }

    fn set_sampling(&self, on: bool) -> bool {
        AwayHandle::set_sampling(self, on)
    }
}

/// The presence state machine, the window it moves and what was applied last.
pub(super) struct PresenceHost {
    presence: Presence,
    pub(super) window: Option<Box<dyn IslandWindow>>,
    applied: Island,
    /// The `hint_serial` of the line on the pill; `None` while no line shows.
    line_serial: Option<u32>,
    /// The pause pill is fading out (`fade.rs`): presence says away, the window is still up.
    pub(super) fading: bool,
}

impl PresenceHost {
    /// The situation presence last answered.
    pub(super) fn situation(&self) -> &Situation {
        self.presence.situation()
    }
}

impl Default for PresenceHost {
    fn default() -> Self {
        Self {
            presence: Presence::new(),
            window: None,
            applied: Island::Shown,
            line_serial: None,
            fading: false,
        }
    }
}

/// The word of an island in the log.
fn name(island: &Island) -> &'static str {
    match island {
        Island::Shown => "shown",
        Island::Hint(_) => "hint",
        Island::Summoned => "summoned",
        Island::Paused => "paused",
        Island::Away => "away",
    }
}

/// The log line of a window shown again after away: by which path and how long it took.
pub(super) fn away_shown_line(frame: Option<u64>, ms: u64) -> String {
    match frame {
        Some(generation) => format!("away: shown (frame {generation}, {ms} ms)"),
        None => format!("away: shown (fallback, {ms} ms)"),
    }
}

impl App {
    /// Records the window presence hides and shows.
    pub fn attach_window(&mut self, window: impl IslandWindow + 'static) {
        self.presence.window = Some(Box::new(window));
        self.gate_attached();
    }

    /// The island presence last applied to the window.
    pub(super) fn applied_island(&self) -> &Island {
        &self.presence.applied
    }

    /// The situation was measured again (the same one twice changes nothing).
    /// The open hint is entered only on a fresh notification state.
    pub(super) fn presence_situation(&mut self, situation: &Situation) {
        let can_hint = self.open_hint().is_some_and(|line| hint_fits(&line));
        let fresh;
        let situation = if self.presence.presence.would_hint(situation, can_hint) {
            fresh = self.fresh_situation();
            &fresh
        } else {
            situation
        };
        let island = self.presence.presence.on_situation(situation, can_hint);
        self.apply_island(&island);
    }

    /// The interface language the pill lines are written in.
    pub(super) fn hint_lang(&self) -> Lang {
        self.feed
            .as_ref()
            .map_or_else(|| language_of(&self.settings), super::feed::Feed::lang)
    }

    /// The open hint line, only when the summon hotkey is registered: a hint that names a key
    /// that does nothing would lie.
    fn open_hint(&self) -> Option<String> {
        let ok = self
            .bound()
            .iter()
            .any(|&(id, bound)| id == HotkeyId::Summon && bound == Bound::Ok);
        let key = self
            .settings
            .parity
            .hotkey(HotkeyId::Summon)
            .filter(|_| ok)?;
        Some(hint_line(&Hint::Open, &key_label(key), self.hint_lang()))
    }

    /// The line of `hint` for the pill.
    fn hint_text(&self, hint: &Hint) -> String {
        let keys = self
            .settings
            .parity
            .hotkey(HotkeyId::Summon)
            .map(key_label)
            .unwrap_or_default();
        hint_line(hint, &keys, self.hint_lang())
    }

    /// The game key toggled `exe`. The new list is classified first but not applied (a game
    /// that goes away would hide the island for a moment), then presence answers the toggle
    /// with the line for the new state and that island is applied once.
    pub(super) fn presence_toggled(&mut self, exe: &str, listed: bool) {
        self.situation.hold = false;
        let situation = self.situation_now();
        // No open hint here: the toggle's own line replaces it. After the toggle the situation
        // is the same Game and no hint follows until the next entry from a non-game.
        self.presence.presence.on_situation(&situation, false);
        let island = self.presence.presence.on_toggled(exe, listed);
        self.apply_island(&island);
    }

    /// The hint timer fired: the hint ends and the island settles.
    pub(super) fn on_hint_tick(&mut self) {
        let island = self.presence.presence.on_hint_timeout();
        self.apply_island(&island);
    }

    /// Puts the hint line on the pill when a hint was entered (a hint replacing a hint, or the
    /// same one again, counts through the serial) and takes it off when the island left it.
    fn sync_hint(&mut self, island: &Island) {
        let serial = self.presence.presence.hint_serial();
        match island {
            Island::Hint(hint) if self.presence.line_serial != Some(serial) => {
                self.presence.line_serial = Some(serial);
                let line = self.hint_text(hint);
                self.log.line(&format!("presence: hint {line}"));
                if let Some(feed) = &mut self.feed {
                    feed.set_hint(Some(line), &self.mailbox);
                }
            }
            Island::Hint(_) => {}
            _ if self.presence.line_serial.take().is_some() => {
                if let Some(feed) = &mut self.feed {
                    feed.set_hint(None, &self.mailbox);
                }
            }
            _ => {}
        }
    }

    /// Clicks and hover do nothing: the window is away or fading out, or it shows only a hint,
    /// whose clicks belong to the window below.
    pub(super) fn input_blocked(&self) -> bool {
        self.away
            || self.presence.fading
            || matches!(self.presence.presence.island(), Island::Hint(_))
    }

    /// The pause pill was opened: from here on it is a summoned island, which stays open when
    /// the film plays on and goes away (or back to the pill) when it collapses.
    pub(super) fn presence_opened(&mut self) {
        if *self.presence.presence.island() == Island::Paused {
            self.presence.presence.on_summon();
            let island = self.presence.presence.island().clone();
            self.apply_island(&island);
        }
    }

    /// The island presence last answered.
    #[cfg(test)]
    pub(super) fn island_now(&self) -> &Island {
        self.presence.presence.island()
    }

    /// The summon hotkey: `false` when the island cannot show (exclusive fullscreen). The
    /// notification state is read again first, so a game that went exclusive after its last
    /// report is never drawn over.
    pub(super) fn presence_summon(&mut self) -> bool {
        let situation = self.fresh_situation();
        let island = self.presence.presence.on_situation(&situation, false);
        self.apply_island(&island);
        if !self.presence.presence.on_summon() {
            return false;
        }
        let island = self.presence.presence.island().clone();
        self.apply_island(&island);
        true
    }

    /// The island collapsed: a summoned one goes away again.
    pub(super) fn presence_collapsed(&mut self) {
        let island = self.presence.presence.on_collapsed();
        self.apply_island(&island);
    }

    /// Puts `island` on screen: `Suppression.away` for `Away`, the window hidden or shown, and
    /// click-through only for a hint. The window hears first, so a show waits for a frame drawn
    /// after the scene below is published.
    pub(super) fn apply_island(&mut self, island: &Island) {
        self.sync_hint(island);
        self.sync_film_line(island);
        if *island == self.presence.applied {
            self.prime_fade();
            return;
        }
        let was = std::mem::replace(&mut self.presence.applied, island.clone());
        self.log
            .line(&format!("presence: {} -> {}", name(&was), name(island)));
        let hint = matches!(island, Island::Hint(_));
        if hint && !matches!(was, Island::Hint(_)) {
            self.log.line(if CLICK_THROUGH_LAYERED {
                "hint: click-through layered"
            } else {
                "hint: click-through transparent"
            });
        }
        let cut = self.turn_fade(&was, island);
        // Click-through before the window moves: a hint that shows never takes a click.
        if hint == matches!(was, Island::Hint(_)) {
            self.sync_gate();
        } else {
            // A hint begins or ends: sampling stops or starts with it, so the rest the gate
            // held is stale either way.
            self.reset_gate();
        }
        self.move_window(island, cut);
    }

    /// Hides or shows the window and carries it in the scene's suppression; nothing when it is
    /// already so.
    pub(super) fn set_window_away(&mut self, away: bool) {
        if away == self.away {
            return;
        }
        if let Some(window) = &self.presence.window {
            window.set_away(away);
        }
        self.away = away;
        let mut current = self.mailbox.latest().scene.suppression;
        current.away = away;
        self.on_suppression(current);
    }

    /// Hides the window. Hidden, so no motion: the render thread snaps. A summon then opens it,
    /// and a return to the desktop shows the pill, not an island left open.
    pub(super) fn hide_window(&mut self) {
        if self.away {
            return;
        }
        self.set_window_away(true);
        self.cancel_collapse();
        self.collapse_now();
        self.set_film_line(None);
    }
}

#[cfg(test)]
mod tests;
