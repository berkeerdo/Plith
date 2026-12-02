//! The keep-on-top guard: a topmost bar (a menu bar, a widget panel) can re-assert itself above
//! the island without any foreground change, so a timer looks now and then and raises the island
//! when a window above it covers it. This module holds only the decisions: which windows count as
//! a cover (a bar that touches the top edge, not a popup or an overlay), when the timer runs, and
//! the brake that stops a fight with a window that raises itself back or sits in a higher band.

use crate::geometry::IslandShape;
use crate::layout::{RectPx, SurfaceLayout};
use std::collections::VecDeque;

/// Time between two looks at the z-order, in milliseconds.
pub const TICK_MS: u32 = 100;
/// More raises than this inside [`WINDOW_MS`] make a fight.
pub const MAX_RAISES: usize = 8;
/// The span the raises are counted over.
pub const WINDOW_MS: u64 = 10_000;
/// How long the guard stays quiet after a first fight. A fight with the same window again
/// doubles it, up to [`MAX_BACKOFF_MS`].
pub const BACKOFF_MS: u64 = 30_000;
/// The longest back-off.
pub const MAX_BACKOFF_MS: u64 = 300_000;
/// Raises are logged at most this often.
pub const LOG_EVERY_MS: u64 = 60_000;

/// The highest back-off level: 30 s doubled four times is past the cap.
const MAX_LEVEL: u32 = 4;

/// Window classes of menus and tooltips: the user opened them, so the island never fights them.
const TRANSIENT_CLASSES: [&str; 2] = ["#32768", "tooltips_class32"];

/// Whether `class` is a menu or a tooltip.
#[must_use]
pub fn is_transient_class(class: &str) -> bool {
    TRANSIENT_CLASSES.contains(&class)
}

/// Whether two rectangles share at least one pixel. Touching edges do not count.
#[must_use]
pub fn intersects(a: RectPx, b: RectPx) -> bool {
    a.width > 0
        && a.height > 0
        && b.width > 0
        && b.height > 0
        && a.x < b.x + b.width
        && b.x < a.x + a.width
        && a.y < b.y + b.height
        && b.y < a.y + a.height
}

/// What the shell read about one visible, uncloaked window above the island.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    /// Visible bounds in physical pixels.
    pub rect: RectPx,
    /// Window class name.
    pub class: &'a str,
    /// The window has an owner (menus, flyouts, tooltips and dialogs are owned).
    pub owned: bool,
    /// The window is `WS_EX_TRANSPARENT` (click-through: drag images, overlays).
    pub click_through: bool,
}

/// Whether `window` is a bar the island must stay above: it overlaps the drawn `island`, touches
/// the monitor's top edge (`monitor_top`, as a top bar does; dropdowns and the snap bar sit
/// below it), has no owner, takes mouse input and is no menu or tooltip.
#[must_use]
pub fn is_cover(window: &Candidate, island: RectPx, monitor_top: i32) -> bool {
    window.rect.y <= monitor_top
        && !window.owned
        && !window.click_through
        && !is_transient_class(window.class)
        && intersects(island, window.rect)
}

/// Whether the guard's timer should run: only while the island is shown and the session is live.
#[must_use]
pub fn timer_wanted(shown: bool, locked: bool, display_off: bool) -> bool {
    shown && !locked && !display_off
}

/// The screen rectangle the drawn island `shape` occupies on `layout`, in physical pixels.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn island_rect(layout: &SurfaceLayout, shape: IslandShape) -> RectPx {
    let (ox, oy) = layout.island_origin(shape);
    RectPx {
        x: layout.surface.x + (ox * layout.scale).floor() as i32,
        y: layout.surface.y + (oy * layout.scale).floor() as i32,
        width: (shape.width * layout.scale).ceil() as i32,
        height: (shape.height * layout.scale).ceil() as i32,
    }
}

/// The log line for a raise.
#[must_use]
pub fn raised_line(class: &str) -> String {
    format!("topmost: raised over {class}")
}

/// The log line for a fight; `backoff_ms` is the quiet time that follows.
#[must_use]
pub fn fight_line(class: &str, exe: &str, backoff_ms: u64) -> String {
    format!(
        "topmost: fight with {class} ({exe}), backing off {} s",
        backoff_ms / 1000
    )
}

/// What the shell does after a window was found above the island.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardAction {
    /// Raise the island; `log` says whether this raise is the one to log.
    Raise {
        /// Whether to write the raise to the log (at most once a minute).
        log: bool,
    },
    /// Do not raise: this is a fight. Stay quiet for `ms`; write the fight line when `log`.
    BackOff {
        /// The quiet time in milliseconds.
        ms: u64,
        /// Whether to log: the window changed or the back-off level rose.
        log: bool,
    },
    /// Do nothing (already backing off).
    Idle,
}

/// The window the last fight was with and how far its back-off has escalated.
#[derive(Debug, Clone, Copy)]
struct Fight {
    id: isize,
    level: u32,
}

/// The raise count, the fight brake and the log throttle.
#[derive(Debug, Clone, Default)]
pub struct TopGuard {
    raises: VecDeque<u64>,
    backoff_until: Option<u64>,
    last_log_ms: Option<u64>,
    fight: Option<Fight>,
}

impl TopGuard {
    /// Whether the guard is quiet at `now_ms` (the shell then skips the z-order walk).
    #[must_use]
    pub fn backing_off(&self, now_ms: u64) -> bool {
        self.backoff_until.is_some_and(|until| now_ms < until)
    }

    /// No window covers the island: the next fight starts at the first level again.
    pub fn on_clear(&mut self) {
        self.fight = None;
    }

    /// Window `id` (its handle) above the island covers it at `now_ms` (a monotonic clock).
    pub fn on_covered(&mut self, now_ms: u64, id: isize) -> GuardAction {
        if self.backing_off(now_ms) {
            return GuardAction::Idle;
        }
        self.backoff_until = None;
        if self.fight.is_some_and(|fight| fight.id != id) {
            self.fight = None;
        }
        while self
            .raises
            .front()
            .is_some_and(|&t| now_ms.saturating_sub(t) >= WINDOW_MS)
        {
            self.raises.pop_front();
        }
        if self.raises.len() >= MAX_RAISES {
            return self.start_back_off(now_ms, id);
        }
        self.raises.push_back(now_ms);
        let log = self
            .last_log_ms
            .is_none_or(|last| now_ms.saturating_sub(last) >= LOG_EVERY_MS);
        if log {
            self.last_log_ms = Some(now_ms);
        }
        GuardAction::Raise { log }
    }

    fn start_back_off(&mut self, now_ms: u64, id: isize) -> GuardAction {
        self.raises.clear();
        let (level, log) = match self.fight {
            Some(fight) => {
                let level = (fight.level + 1).min(MAX_LEVEL);
                (level, level != fight.level)
            }
            None => (0, true),
        };
        self.fight = Some(Fight { id, level });
        let ms = (BACKOFF_MS << level).min(MAX_BACKOFF_MS);
        self.backoff_until = Some(now_ms + ms);
        GuardAction::BackOff { ms, log }
    }
}

#[cfg(test)]
mod tests;
