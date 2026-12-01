//! The app side of presence: feeds the situation and the summon hotkey to `Presence` and
//! applies the island it answers to the window and to `Suppression.away`.

use super::state::App;
use plith_core::presence::{Island, Presence};
use plith_core::situation::Situation;
use plith_shell::AwayHandle;

/// Hides and shows the island window. A trait so tests can use a fake.
pub trait IslandWindow {
    /// Hides the window, or shows it again once a frame of the new scene was presented.
    fn set_away(&self, away: bool);

    /// Lets clicks pass through the window, or takes them again.
    fn set_click_through(&self, on: bool);
}

impl IslandWindow for AwayHandle {
    fn set_away(&self, away: bool) {
        AwayHandle::set_away(self, away);
    }

    fn set_click_through(&self, on: bool) {
        AwayHandle::set_click_through(self, on);
    }
}

/// The presence state machine, the window it moves and what was applied last.
pub(super) struct PresenceHost {
    presence: Presence,
    window: Option<Box<dyn IslandWindow>>,
    applied: Island,
}

impl Default for PresenceHost {
    fn default() -> Self {
        Self {
            presence: Presence::new(),
            window: None,
            applied: Island::Shown,
        }
    }
}

/// The word of an island in the log.
fn name(island: &Island) -> &'static str {
    match island {
        Island::Shown => "shown",
        Island::Hint(_) => "hint",
        Island::Summoned => "summoned",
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
    }

    /// The situation was measured again (the same one twice changes nothing).
    pub(super) fn presence_situation(&mut self, situation: &Situation) {
        // Ruling R3: no hint until the hint UI exists.
        let island = self.presence.presence.on_situation(situation, false);
        self.apply_island(&island);
    }

    /// The summon hotkey: `false` when the island cannot show (exclusive fullscreen).
    pub(super) fn presence_summon(&mut self) -> bool {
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
        if *island == self.presence.applied {
            return;
        }
        let was = std::mem::replace(&mut self.presence.applied, island.clone());
        self.log
            .line(&format!("presence: {} -> {}", name(&was), name(island)));
        let through = matches!(island, Island::Hint(_));
        if through != matches!(was, Island::Hint(_))
            && let Some(window) = &self.presence.window
        {
            window.set_click_through(through);
        }
        let away = matches!(island, Island::Away);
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
        if away {
            // Hidden, so no motion: the render thread snaps. A summon then opens it, and a
            // return to the desktop shows the pill, not an island left open.
            self.cancel_collapse();
            self.collapse_now();
        }
    }
}
