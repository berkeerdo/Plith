//! Whether the island is on screen while the user plays or watches something fullscreen.
//! Pure logic: the app feeds it the situation and the hotkey events, and applies the answer.

use std::collections::BTreeSet;

use crate::situation::Situation;

/// How long a hint stays up, in milliseconds.
pub const HINT_MS: u32 = 3000;

/// Width of the pill's text box, in pixels.
const HINT_BOX_PX: f32 = 184.0;
/// Average glyph advance of the hint text, in pixels.
const HINT_GLYPH_PX: f32 = 7.6;

/// The short message the island shows when it is otherwise hidden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hint {
    /// First game of the run: tells how to open the island.
    Open,
    /// The exe was added to the game list.
    Added(String),
    /// The exe was removed from the game list.
    Removed(String),
}

/// What the island does right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Island {
    /// On screen as usual.
    Shown,
    /// Out of the way, showing only a hint for `HINT_MS`.
    Hint(Hint),
    /// Opened on request over a game or fullscreen window.
    Summoned,
    /// Out of the way.
    Away,
}

/// The presence state machine.
#[derive(Debug, Clone)]
pub struct Presence {
    situation: Situation,
    island: Island,
    hinted: BTreeSet<String>,
}

impl Default for Presence {
    fn default() -> Self {
        Self::new()
    }
}

impl Presence {
    /// Starts on the desktop with the island shown.
    #[must_use]
    pub fn new() -> Self {
        Self {
            situation: Situation::Desktop,
            island: Island::Shown,
            hinted: BTreeSet::new(),
        }
    }

    /// The situation changed (or was re-measured). `can_hint` says the summon hotkey works, so
    /// the hint is true. The same situation twice changes nothing.
    pub fn on_situation(&mut self, s: &Situation, can_hint: bool) -> Island {
        if *s == self.situation {
            return self.island.clone();
        }
        self.situation = s.clone();
        self.island = match s {
            Situation::Game {
                exe,
                exclusive: false,
            } if can_hint && self.hinted.insert(exe.clone()) => Island::Hint(Hint::Open),
            _ => self.settled(),
        };
        self.island.clone()
    }

    /// The user asked for the island. `false` means refused (exclusive fullscreen cannot show it).
    pub fn on_summon(&mut self) -> bool {
        match self.situation {
            Situation::Desktop => true,
            Situation::Game {
                exclusive: true, ..
            } => false,
            _ => {
                self.island = Island::Summoned;
                true
            }
        }
    }

    /// The summoned island closed again.
    pub fn on_collapsed(&mut self) -> Island {
        if self.island == Island::Summoned {
            self.island = self.settled();
        }
        self.island.clone()
    }

    /// The game-list hotkey toggled `exe`; `listed` is its new state.
    pub fn on_toggled(&mut self, exe: &str, listed: bool) -> Island {
        if matches!(
            self.situation,
            Situation::Game {
                exclusive: true,
                ..
            }
        ) {
            return self.island.clone();
        }
        let exe = exe.to_owned();
        self.island = Island::Hint(if listed {
            Hint::Added(exe)
        } else {
            Hint::Removed(exe)
        });
        self.island.clone()
    }

    /// The hint timer fired.
    pub fn on_hint_timeout(&mut self) -> Island {
        if matches!(self.island, Island::Hint(_)) {
            self.island = self.settled();
        }
        self.island.clone()
    }

    /// The current island.
    #[must_use]
    pub fn island(&self) -> &Island {
        &self.island
    }

    /// The app arms a `HINT_MS` timer when this turns true and kills it when it turns false.
    #[must_use]
    pub fn wants_hint_timer(&self) -> bool {
        matches!(self.island, Island::Hint(_))
    }

    /// What the situation alone says.
    fn settled(&self) -> Island {
        match self.situation {
            Situation::Desktop => Island::Shown,
            _ => Island::Away,
        }
    }
}

/// Whether `text` fits the pill's text box.
#[must_use]
#[allow(clippy::cast_precision_loss)] // hint texts are a few dozen chars
pub fn hint_fits(text: &str) -> bool {
    text.chars().count() as f32 * HINT_GLYPH_PX <= HINT_BOX_PX
}

#[cfg(test)]
mod tests;
