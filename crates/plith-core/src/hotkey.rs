//! The hotkey combination model: modifier bits, a virtual key, and their text form.
//!
//! The text form (`ctrl+alt+b`) is what settings store. The bit values match
//! `RegisterHotKey`, so the Win32 side passes them through unchanged.

pub mod names;

use std::ops::BitOr;

/// A set of modifier keys, in the `RegisterHotKey` bit layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mods(pub u8);

impl Mods {
    /// The Alt key.
    pub const ALT: Mods = Mods(1);
    /// The Ctrl key.
    pub const CTRL: Mods = Mods(2);
    /// The Shift key.
    pub const SHIFT: Mods = Mods(4);
    /// The Windows key.
    pub const WIN: Mods = Mods(8);

    /// The raw bits for `RegisterHotKey`.
    #[must_use]
    pub fn bits(self) -> u32 {
        u32::from(self.0)
    }

    /// True when no modifier is set.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn has(self, other: Mods) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Mods {
    type Output = Mods;

    fn bitor(self, rhs: Mods) -> Mods {
        Mods(self.0 | rhs.0)
    }
}

/// A modifier combination plus one non-modifier key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hotkey {
    /// The held modifiers, never empty.
    pub mods: Mods,
    /// The Win32 virtual-key code, never a modifier key.
    pub vk: u16,
}

/// The hotkeys Plith registers; the value is the `RegisterHotKey` id.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HotkeyId {
    /// Summon or dismiss the island.
    Summon = 1,
    /// Raise the brightness.
    Brighter = 2,
    /// Lower the brightness.
    Dimmer = 3,
    /// Put the app in front on the games list, or take it off.
    Game = 4,
}

impl HotkeyId {
    /// Every id, in registration order.
    pub const ALL: [HotkeyId; HotkeyId::COUNT] = [
        HotkeyId::Summon,
        HotkeyId::Brighter,
        HotkeyId::Dimmer,
        HotkeyId::Game,
    ];

    /// How many ids there are.
    pub const COUNT: usize = 4;

    /// The id for a raw `WM_HOTKEY` value, if it is one of ours.
    #[must_use]
    pub fn from_raw(raw: i32) -> Option<HotkeyId> {
        HotkeyId::ALL.into_iter().find(|id| *id as i32 == raw)
    }
}

/// Shift, Ctrl, Alt, left and right variants, and both Windows keys.
fn is_modifier_vk(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

impl Hotkey {
    /// A combination, or `None` without a modifier, with a modifier key as the main key or with a
    /// virtual key outside 1 to 255.
    #[must_use]
    pub fn new(mods: Mods, vk: u16) -> Option<Hotkey> {
        if mods.is_empty() || is_modifier_vk(vk) || !(1..=255).contains(&vk) {
            return None;
        }
        Some(Hotkey { mods, vk })
    }

    /// Reads `ctrl+alt+b` style text, case and modifier order free.
    ///
    /// `+` separates parts, so the numpad plus is written `num+` (a trailing empty part right
    /// after `num`). Any other empty part rejects.
    #[must_use]
    pub fn parse(text: &str) -> Option<Hotkey> {
        let lower = text.to_ascii_lowercase();
        let mut parts: Vec<&str> = lower.split('+').collect();
        let key = if parts.len() >= 2 && parts[parts.len() - 1].is_empty() {
            if parts[parts.len() - 2] != "num" {
                return None;
            }
            parts.truncate(parts.len() - 2);
            "num+"
        } else {
            parts.pop()?
        };
        let mut mods = Mods::default();
        for part in parts {
            mods = mods
                | match part {
                    "ctrl" => Mods::CTRL,
                    "alt" => Mods::ALT,
                    "shift" => Mods::SHIFT,
                    "win" => Mods::WIN,
                    _ => return None,
                };
        }
        let vk = match names::KEYS.iter().find(|k| k.1 == key) {
            Some(entry) => entry.0,
            None => Self::parse_unknown_vk(key)?,
        };
        Hotkey::new(mods, vk)
    }

    /// Reads exactly the `vkNN` spelling `to_text` writes for a key outside the table.
    fn parse_unknown_vk(key: &str) -> Option<u16> {
        let vk = u16::from_str_radix(key.strip_prefix("vk")?, 16).ok()?;
        let canonical = (1..=255).contains(&vk)
            && !names::KEYS.iter().any(|k| k.0 == vk)
            && key == format!("vk{vk:02x}");
        canonical.then_some(vk)
    }

    /// The settings text: `ctrl+alt+shift+win+key`, lower case.
    #[must_use]
    pub fn to_text(self) -> String {
        let key = self
            .key_entry()
            .map_or_else(|| format!("vk{:02x}", self.vk), |entry| entry.1.to_string());
        self.join(
            [
                ("ctrl", Mods::CTRL),
                ("alt", Mods::ALT),
                ("shift", Mods::SHIFT),
                ("win", Mods::WIN),
            ],
            &key,
        )
    }

    /// From a WPF `ModifierKeys` value (same bit layout) and a virtual-key code.
    #[must_use]
    pub fn from_wpf(mods: u32, vk: i32) -> Option<Hotkey> {
        let mods = u8::try_from(mods).ok().filter(|m| *m <= 0x0F)?;
        let vk = u16::try_from(vk).ok()?;
        Hotkey::new(Mods(mods), vk)
    }

    /// The text Windows shows for it: `Ctrl+Alt+B`, `Win+F9`, `Ctrl+Num +`.
    #[must_use]
    pub fn fallback_label(self) -> String {
        let key = self.key_entry().map_or_else(
            || format!("VK {:02X}", self.vk),
            |entry| entry.2.to_string(),
        );
        self.join(
            [
                ("Ctrl", Mods::CTRL),
                ("Alt", Mods::ALT),
                ("Shift", Mods::SHIFT),
                ("Win", Mods::WIN),
            ],
            &key,
        )
    }

    fn key_entry(self) -> Option<&'static (u16, &'static str, &'static str)> {
        names::KEYS.iter().find(|k| k.0 == self.vk)
    }

    fn join(self, order: [(&str, Mods); 4], key: &str) -> String {
        let mut out = String::new();
        for (name, bit) in order {
            if self.mods.has(bit) {
                out.push_str(name);
                out.push('+');
            }
        }
        out.push_str(key);
        out
    }
}

#[cfg(test)]
mod tests;
