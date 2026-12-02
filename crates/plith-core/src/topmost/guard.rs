//! The keep-on-top guard: a topmost bar (a menu bar, a widget panel) can re-assert itself above
//! the island without any foreground change, so a timer looks now and then and raises the island
//! when a window above it covers it. This module holds only the decisions: whether two rectangles
//! meet, which windows are never fought, and the brake that stops a fight with a window that
//! raises itself back.

use crate::geometry::IslandShape;
use crate::layout::{RectPx, SurfaceLayout};
use std::collections::VecDeque;

/// Time between two looks at the z-order, in milliseconds.
pub const TICK_MS: u32 = 100;
/// More raises than this inside [`WINDOW_MS`] make a fight.
pub const MAX_RAISES: usize = 8;
/// The span the raises are counted over.
pub const WINDOW_MS: u64 = 10_000;
/// How long the guard stays quiet after a fight.
pub const BACKOFF_MS: u64 = 30_000;
/// Raises are logged at most this often.
pub const LOG_EVERY_MS: u64 = 60_000;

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

/// The log line for a fight.
#[must_use]
pub fn fight_line(class: &str, exe: &str) -> String {
    format!("topmost: fight with {class} ({exe}), backing off 30 s")
}

/// What the shell does after a window was found above the island.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardAction {
    /// Raise the island; `log` says whether this raise is the one to log.
    Raise {
        /// Whether to write the raise to the log (at most once a minute).
        log: bool,
    },
    /// Do not raise: this is a fight. Log it and stay quiet for [`BACKOFF_MS`].
    BackOff,
    /// Do nothing (already backing off).
    Idle,
}

/// The raise count, the fight brake and the log throttle.
#[derive(Debug, Clone, Default)]
pub struct TopGuard {
    raises: VecDeque<u64>,
    backoff_until: Option<u64>,
    last_log_ms: Option<u64>,
}

impl TopGuard {
    /// Whether the guard is quiet at `now_ms` (the shell then skips the z-order walk).
    #[must_use]
    pub fn backing_off(&self, now_ms: u64) -> bool {
        self.backoff_until.is_some_and(|until| now_ms < until)
    }

    /// A window above the island covers it at `now_ms` (a monotonic clock).
    pub fn on_covered(&mut self, now_ms: u64) -> GuardAction {
        if self.backing_off(now_ms) {
            return GuardAction::Idle;
        }
        self.backoff_until = None;
        while self
            .raises
            .front()
            .is_some_and(|&t| now_ms.saturating_sub(t) >= WINDOW_MS)
        {
            self.raises.pop_front();
        }
        if self.raises.len() >= MAX_RAISES {
            self.raises.clear();
            self.backoff_until = Some(now_ms + BACKOFF_MS);
            return GuardAction::BackOff;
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
}

#[cfg(test)]
mod tests;
