//! Film mode's situation: other fullscreen becomes a film when the window in front is the
//! source of a media session that was seen playing there. Pure logic; the app feeds it the
//! classified situation, the front process and what its session does.

use super::Situation;

/// How long a pause must last before it counts, in milliseconds: a seek and a buffer report a
/// short pause too, and must show nothing. Dia reported pauses of 410 to 500 ms that played on
/// (log, 2026-12-25 to 12-28), so 400 let them flash the pause brief (ADR 0042).
pub const PAUSE_SETTLE_MS: u64 = 700;

/// Where a film stands, in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilmTime {
    /// Seconds from the position to the end.
    pub left_s: u64,
    /// The whole length.
    pub length_s: u64,
}

impl FilmTime {
    /// The share already seen, 0 to 1; 0 for a film of no length.
    #[must_use]
    pub fn seen(self) -> f64 {
        if self.length_s == 0 {
            return 0.0;
        }
        // Allowed: seconds of a film, far below f64's exact range.
        #[allow(clippy::cast_precision_loss)]
        let share = 1.0 - self.left_s.min(self.length_s) as f64 / self.length_s as f64;
        share
    }
}

/// What the media session of the process in front does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilmSource {
    /// The session reports Playing.
    pub playing: bool,
    /// Where it stands; `None` without a timeline.
    pub time: Option<FilmTime>,
}

/// The film last seen playing in fullscreen.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Latch {
    exe: String,
    /// When the current pause was first seen; `None` while playing.
    paused_at: Option<u64>,
    time: Option<FilmTime>,
}

/// Turns other fullscreen into [`Situation::Film`] and back. It remembers the film across the
/// desktop or another app (Alt+Tab), keyed by its process, until its session is gone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FilmTracker {
    latch: Option<Latch>,
    /// The last answer was a film, paused or not.
    paused: Option<bool>,
}

impl FilmTracker {
    /// The situation with film mode applied to `base`. `exe` is the process in front and
    /// `source` what its media session does (`None` when it has none). Anything but other
    /// fullscreen passes through: a game always wins, and unsure stays what it was.
    pub fn update(
        &mut self,
        base: Situation,
        exe: Option<&str>,
        source: Option<FilmSource>,
        now_ms: u64,
    ) -> Situation {
        self.paused = None;
        let (Situation::OtherFullscreen, Some(exe)) = (&base, exe) else {
            return base;
        };
        let known = self.latch.as_ref().is_some_and(|latch| latch.exe == exe);
        let Some(source) = source else {
            if known {
                self.latch = None;
            }
            return base;
        };
        if source.playing {
            self.latch = Some(Latch {
                exe: exe.to_owned(),
                paused_at: None,
                time: source.time,
            });
            self.paused = Some(false);
            return Situation::Film { paused: false };
        }
        let Some(latch) = self.latch.as_mut().filter(|_| known) else {
            return base;
        };
        latch.time = source.time;
        let since = *latch.paused_at.get_or_insert(now_ms);
        let paused = now_ms.saturating_sub(since) >= PAUSE_SETTLE_MS;
        self.paused = Some(paused);
        Situation::Film { paused }
    }

    /// The process of the film remembered, in front or not.
    #[must_use]
    pub fn film(&self) -> Option<&str> {
        self.latch.as_ref().map(|latch| latch.exe.as_str())
    }

    /// The film's session is gone: it must be seen playing again to count.
    pub fn forget(&mut self) {
        self.latch = None;
        self.paused = None;
    }

    /// When the pause under way counts: ask again then. `None` when nothing is waiting.
    #[must_use]
    pub fn due(&self) -> Option<u64> {
        if self.paused != Some(false) {
            return None;
        }
        let since = self.latch.as_ref()?.paused_at?;
        Some(since + PAUSE_SETTLE_MS)
    }

    /// Where the paused film in front stands; `None` when no paused film is in front or its
    /// source gives no timeline.
    #[must_use]
    pub fn time(&self) -> Option<FilmTime> {
        self.paused.filter(|paused| *paused)?;
        self.latch.as_ref()?.time
    }
}

#[cfg(test)]
mod tests;
