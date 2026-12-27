//! Whether the island is on screen while the user plays or watches something fullscreen.
//! Pure logic: the app feeds it the situation and the hotkey events, and applies the answer.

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
    /// An entry into a game from a non-game window: tells how to open the island.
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
    /// The pill over a paused film.
    Paused,
    /// Out of the way.
    Away,
}

/// The presence state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presence {
    situation: Situation,
    island: Island,
    hint_serial: u32,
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
            hint_serial: 0,
        }
    }

    /// The situation changed (or was re-measured). `can_hint` says the summon hotkey works, so
    /// the open hint is truthful. The same situation twice changes nothing. The open hint shows
    /// on every entry into a game from a non-game window (see `would_hint`).
    pub fn on_situation(&mut self, s: &Situation, can_hint: bool) -> Island {
        if *s == self.situation {
            return self.island.clone();
        }
        let hint = self.would_hint(s, can_hint);
        let same_window = watching(&self.situation) && watching(s);
        self.situation = s.clone();
        match s {
            Situation::Game { .. } if hint => self.enter_hint(Hint::Open),
            // The film played on, paused or ended under an island the user opened: it stays.
            _ if same_window && self.island == Island::Summoned => {}
            _ => self.island = self.settled(),
        }
        self.island.clone()
    }

    /// Whether `on_situation(s, can_hint)` would enter the open hint: a new situation that is a
    /// game in a window or borderless, entered from any non-game situation (the desktop or
    /// another window; by launch or by Alt+Tab back). From another game there is no hint. The
    /// app measures again before it lets that happen, so a stale reading never puts the hint
    /// over an exclusive game.
    #[must_use]
    pub fn would_hint(&self, s: &Situation, can_hint: bool) -> bool {
        can_hint
            && *s != self.situation
            && !matches!(self.situation, Situation::Game { .. })
            && matches!(
                s,
                Situation::Game {
                    exclusive: false,
                    ..
                }
            )
    }

    /// The user asked for the island. `false` means refused (exclusive fullscreen cannot show it).
    /// A summon ends any hint, so the island it opens takes clicks again.
    pub fn on_summon(&mut self) -> bool {
        match self.situation {
            Situation::Desktop => {
                self.island = Island::Shown;
                true
            }
            Situation::Game {
                exclusive: true, ..
            } => false,
            _ => {
                self.island = Island::Summoned;
                true
            }
        }
    }

    /// The last situation.
    #[must_use]
    pub fn situation(&self) -> &Situation {
        &self.situation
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
        let exclusive = matches!(
            self.situation,
            Situation::Game {
                exclusive: true,
                ..
            }
        );
        if exclusive || self.island == Island::Summoned {
            return self.island.clone();
        }
        let exe = exe.to_owned();
        self.enter_hint(if listed {
            Hint::Added(exe)
        } else {
            Hint::Removed(exe)
        });
        self.island.clone()
    }

    fn enter_hint(&mut self, hint: Hint) {
        self.hint_serial = self.hint_serial.wrapping_add(1);
        self.island = Island::Hint(hint);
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

    /// Counts every entry into a `Hint(_)` island, a hint replacing a hint included. The app
    /// arms a `HINT_MS` timer while the island is a hint and re-arms it when this changes.
    #[must_use]
    pub fn hint_serial(&self) -> u32 {
        self.hint_serial
    }

    /// What the situation alone says.
    fn settled(&self) -> Island {
        match self.situation {
            Situation::Desktop => Island::Shown,
            Situation::Film { paused: true } => Island::Paused,
            _ => Island::Away,
        }
    }
}

/// A fullscreen window that is no game: a film, or one that may become one.
fn watching(s: &Situation) -> bool {
    matches!(s, Situation::OtherFullscreen | Situation::Film { .. })
}

/// Whether `text` fits the pill's text box.
#[must_use]
#[allow(clippy::cast_precision_loss)] // hint texts are a few dozen chars
pub fn hint_fits(text: &str) -> bool {
    text.chars().count() as f32 * HINT_GLYPH_PX <= HINT_BOX_PX
}

/// How many characters fit the pill's text box.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a small positive ratio
fn hint_max_chars() -> usize {
    (HINT_BOX_PX / HINT_GLYPH_PX).floor() as usize
}

mod line;
pub use line::hint_line;

#[cfg(test)]
mod tests;
