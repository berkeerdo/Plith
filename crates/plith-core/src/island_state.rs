//! The island state a second process can read: the value type, how it is derived from the app's
//! facts, and the rest rectangle in pixels. The wire format and the seqlock live in [`wire`].

use crate::display::Display;
use crate::geometry::IslandShape;
use crate::layout::SurfaceLayout;
use crate::pages::idle_pill::rest_shape_for;
use crate::scene::Scene;
use crate::settings::IdleLook;
use crate::shapes;
use crate::situation::Situation;
use crate::theme::colour::Rgb;
use crate::theme::registry::{ResolvedTheme, ThemeId};

pub mod wire;

pub use wire::{Read, decode, encode, publish, read};

/// The layout version of the wire format.
pub const LAYOUT: u32 = 1;
/// The size of the shared block in 32-bit words.
pub const WORDS: usize = 28;
/// The size of the shared block in bytes.
pub const BYTES: usize = 112;
/// The mapping name up to the user's SID.
pub const MAPPING_PREFIX: &str = "Local\\Plith.Island.";
/// The change event name suffix after the mapping name.
pub const EVENT_SUFFIX: &str = ".Changed";

/// The mapping name for a user SID.
#[must_use]
pub fn mapping_name(sid: &str) -> String {
    format!("{MAPPING_PREFIX}{sid}")
}

/// The change event name for a user SID.
#[must_use]
pub fn event_name(sid: &str) -> String {
    format!("{MAPPING_PREFIX}{sid}{EVENT_SUFFIX}")
}

/// The suffix that turns the live names into the probe names, used by runs that do not hold the
/// single-instance guard (demo, idle check, fixture), so they never touch the live mapping.
pub const PROBE_SUFFIX: &str = ".Probe";

/// The probe mapping name for a user SID.
#[must_use]
pub fn probe_mapping_name(sid: &str) -> String {
    format!("{}{PROBE_SUFFIX}", mapping_name(sid))
}

/// The probe change event name for a user SID.
#[must_use]
pub fn probe_event_name(sid: &str) -> String {
    format!("{}{PROBE_SUFFIX}{EVENT_SUFFIX}", mapping_name(sid))
}

/// What the island is doing.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// The pill at rest (also a hint or a summoned collapsed island).
    #[default]
    Collapsed = 0,
    /// The pill widened to show a change.
    Brief = 1,
    /// Open on a page.
    Expanded = 2,
    /// Not shown.
    Hidden = 3,
}

impl Phase {
    /// The phase for a wire byte; an unknown byte is `Collapsed`.
    #[must_use]
    pub fn from_byte(b: u8) -> Self {
        match b {
            1 => Self::Brief,
            2 => Self::Expanded,
            3 => Self::Hidden,
            _ => Self::Collapsed,
        }
    }
}

/// What the user is doing, as the readers see it.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SituationCode {
    /// Ordinary desktop work.
    #[default]
    Normal = 0,
    /// A game is in front.
    Game = 1,
    /// A game owns the display in exclusive fullscreen.
    GameExclusive = 2,
    /// Some other fullscreen window.
    Fullscreen = 3,
    /// The session is locked, the display is off, or Plith has exited.
    Away = 4,
}

impl SituationCode {
    /// The situation for a wire byte; an unknown byte is `Normal`.
    #[must_use]
    pub fn from_byte(b: u8) -> Self {
        match b {
            1 => Self::Game,
            2 => Self::GameExclusive,
            3 => Self::Fullscreen,
            4 => Self::Away,
            _ => Self::Normal,
        }
    }
}

/// The published island state. Rectangles are `[left, top, right, bottom]` in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IslandState {
    /// The process id of the publisher.
    pub pid: u32,
    /// What the island is doing.
    pub phase: Phase,
    /// What the user is doing.
    pub situation: SituationCode,
    /// The publisher's process creation time (FILETIME), to tell a reused pid apart.
    pub create_time: u64,
    /// The island window handle; 0 after a normal exit.
    pub hwnd: u64,
    /// The `HMONITOR` the island is on.
    pub monitor: u64,
    /// The island monitor's full rectangle.
    pub monitor_rect: [i32; 4],
    /// The collapsed pill's rectangle at rest.
    pub rest_rect: [i32; 4],
    /// The drawn theme id, zero padded.
    pub theme_id: [u8; 32],
    /// The accent before the readability solve.
    pub accent_wanted: Rgb,
    /// The accent of the collapsed pill.
    pub flow_collapsed: Rgb,
}

impl Default for IslandState {
    fn default() -> Self {
        Self {
            pid: 0,
            phase: Phase::default(),
            situation: SituationCode::default(),
            create_time: 0,
            hwnd: 0,
            monitor: 0,
            monitor_rect: [0; 4],
            rest_rect: [0; 4],
            theme_id: [0; 32],
            accent_wanted: Rgb([0; 3]),
            flow_collapsed: Rgb([0; 3]),
        }
    }
}

/// Everything `derive` reads.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    /// The publisher's process id.
    pub pid: u32,
    /// The publisher's process creation time.
    pub create_time: u64,
    /// The island window handle.
    pub hwnd: u64,
    /// The display the island is laid out for.
    pub display: &'a Display,
    /// The idle look, which fixes the rest shape.
    pub look: IdleLook,
    /// The wanted scene.
    pub scene: &'a Scene,
    /// What the user is doing.
    pub situation: &'a Situation,
    /// The resolved theme.
    pub theme: &'a ResolvedTheme,
}

fn situation_code(s: &Situation) -> SituationCode {
    match s {
        Situation::Desktop => SituationCode::Normal,
        Situation::Game {
            exclusive: false, ..
        } => SituationCode::Game,
        Situation::Game {
            exclusive: true, ..
        } => SituationCode::GameExclusive,
        Situation::OtherFullscreen | Situation::Film { .. } => SituationCode::Fullscreen,
    }
}

/// The island rectangle in pixels for `shape`: `[left, top, right, bottom]`.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn rest_rect_px(layout: &SurfaceLayout, shape: IslandShape) -> [i32; 4] {
    let (ox, oy) = layout.island_origin(shape);
    let px = |v: f64| (v * layout.scale).round() as i32;
    let x = layout.surface.x + px(ox);
    let y = layout.surface.y + px(oy);
    [x, y, x + px(shape.width), y + px(shape.height)]
}

/// The theme id as 32 zero padded bytes.
#[must_use]
pub fn theme_id_bytes(id: &ThemeId) -> [u8; 32] {
    let mut out = [0u8; 32];
    let bytes = id.as_str().as_bytes();
    let n = bytes.len().min(32);
    out[..n].copy_from_slice(&bytes[..n]);
    out
}

fn rgb_of(c: [f32; 4]) -> Rgb {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgb([ch(c[0]), ch(c[1]), ch(c[2])])
}

/// The phase and situation by the derive table, first matching row wins.
fn phase_and_situation(f: &Facts) -> (Phase, SituationCode) {
    let sup = f.scene.suppression;
    if sup.locked || sup.display_off {
        return (Phase::Hidden, SituationCode::Away);
    }
    let situation = situation_code(f.situation);
    let phase = if sup.away {
        Phase::Hidden
    } else if f.scene.expanded {
        Phase::Expanded
    } else if shapes::plain(f.scene.rest) == shapes::BRIEF {
        Phase::Brief
    } else {
        Phase::Collapsed
    };
    (phase, situation)
}

/// The state to publish for the app's current facts.
#[must_use]
pub fn derive(f: &Facts) -> IslandState {
    let (phase, situation) = phase_and_situation(f);
    let rest = shapes::plain(rest_shape_for(f.look, false, false, false));
    let m = f.display.monitor_rect;
    #[allow(clippy::cast_sign_loss)]
    let monitor = f.display.monitor as usize as u64;
    IslandState {
        pid: f.pid,
        phase,
        situation,
        create_time: f.create_time,
        hwnd: f.hwnd,
        monitor,
        monitor_rect: [m.x, m.y, m.x + m.width, m.y + m.height],
        rest_rect: rest_rect_px(&f.display.layout, rest),
        theme_id: theme_id_bytes(&f.theme.drawn),
        accent_wanted: f.theme.wanted_accent,
        flow_collapsed: rgb_of(f.theme.collapsed.flow),
    }
}

/// The state written on a normal exit: hidden, away, no window, everything else kept.
#[must_use]
pub fn exit_state(last: &IslandState) -> IslandState {
    IslandState {
        phase: Phase::Hidden,
        situation: SituationCode::Away,
        hwnd: 0,
        ..*last
    }
}

#[cfg(test)]
mod tests;
