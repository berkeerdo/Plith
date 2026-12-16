//! What the user is doing right now, decided from a handful of measured signals. Pure logic:
//! the Windows side measures the signals, this module only classifies them. [`film`] then
//! refines other fullscreen with what the media sessions do.

pub mod film;

/// The answer of `SHQueryUserNotificationState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quns {
    /// Nothing special is running.
    #[default]
    Clear,
    /// A Direct3D application runs in exclusive fullscreen.
    D3dFullscreen,
    /// A fullscreen application runs (or a screensaver).
    Busy,
    /// A presentation is running.
    Presentation,
    /// The query itself failed.
    Failed,
}

/// The measured facts about the foreground window.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[allow(clippy::struct_excessive_bools)] // one independent measured fact per field
pub struct Signals {
    /// The foreground window covers its whole monitor.
    pub fullscreen: bool,
    /// The notification state of the user.
    pub quns: Quns,
    /// The foreground process image name, lower case; `None` when unknown.
    pub exe: Option<String>,
    /// The foreground window is on the island's monitor.
    pub same_monitor: bool,
    /// The process is a known game (by a built-in rule, not the user list).
    pub known_game: bool,
    /// The process is on the user's game list.
    pub listed: bool,
}

/// What the user is doing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Situation {
    /// Ordinary desktop work.
    #[default]
    Desktop,
    /// A game is in front.
    Game {
        /// The game's image name.
        exe: String,
        /// Whether it owns the display in exclusive fullscreen.
        exclusive: bool,
    },
    /// Some other fullscreen window (a browser on F11, a video, a presentation).
    OtherFullscreen,
    /// A film in a fullscreen window. Only [`film::FilmTracker`] gives it, never `classify`.
    Film {
        /// Whether it is paused, long enough to count.
        paused: bool,
    },
}

/// Classifies the signals. A failed query never makes a game. A foreground window on another
/// monitor is the desktop whatever it is doing: the island stays shown (changed 2026-12-02 at
/// the console: another monitor keeps the island). A missing exe on the island's monitor is the
/// desktop unless something covers the screen.
#[must_use]
pub fn classify(s: &Signals) -> Situation {
    if !s.same_monitor {
        return Situation::Desktop;
    }
    let other = if s.fullscreen {
        Situation::OtherFullscreen
    } else {
        Situation::Desktop
    };
    let Some(exe) = s.exe.as_ref() else {
        return other;
    };
    let game = |exclusive| Situation::Game {
        exe: exe.clone(),
        exclusive,
    };
    if s.listed {
        return game(s.quns == Quns::D3dFullscreen);
    }
    if s.quns == Quns::D3dFullscreen {
        return game(true);
    }
    if s.fullscreen && s.known_game {
        return game(false);
    }
    other
}

#[cfg(test)]
mod tests;
