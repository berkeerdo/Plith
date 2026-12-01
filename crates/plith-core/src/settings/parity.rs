//! The output pin, the three hotkeys and the brightness step: their model, text keys and lines.

use crate::hotkey::{Hotkey, HotkeyId};

/// How much one brighter or dimmer hotkey press moves the brightness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrightnessStep {
    /// Five percent.
    Five,
    /// Ten percent.
    #[default]
    Ten,
    /// Twenty percent.
    Twenty,
}

impl BrightnessStep {
    /// The step in percent.
    #[must_use]
    pub fn percent(self) -> u8 {
        match self {
            Self::Five => 5,
            Self::Ten => 10,
            Self::Twenty => 20,
        }
    }

    /// The step nearest to `percent`; a tie goes up (7 gives Ten, 15 gives Twenty).
    #[must_use]
    pub fn nearest(percent: i32) -> Self {
        match percent {
            i32::MIN..=6 => Self::Five,
            7..=14 => Self::Ten,
            _ => Self::Twenty,
        }
    }
}

/// The pinned output device, the hotkeys and the brightness step.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parity {
    /// The pinned output device id; empty when nothing is pinned.
    pub pin_id: String,
    /// The pinned device's name as last seen, for showing while it is unplugged.
    pub pin_name: String,
    /// The summon hotkey.
    pub summon: Option<Hotkey>,
    /// The brighter hotkey.
    pub brighter: Option<Hotkey>,
    /// The dimmer hotkey.
    pub dimmer: Option<Hotkey>,
    /// The game list hotkey.
    pub game: Option<Hotkey>,
    /// The brightness step.
    pub step: BrightnessStep,
}

impl Parity {
    /// The combination bound to `id`.
    #[must_use]
    pub fn hotkey(&self, id: HotkeyId) -> Option<Hotkey> {
        match id {
            HotkeyId::Summon => self.summon,
            HotkeyId::Brighter => self.brighter,
            HotkeyId::Dimmer => self.dimmer,
            HotkeyId::Game => self.game,
        }
    }

    fn slot(&mut self, id: HotkeyId) -> &mut Option<Hotkey> {
        match id {
            HotkeyId::Summon => &mut self.summon,
            HotkeyId::Brighter => &mut self.brighter,
            HotkeyId::Dimmer => &mut self.dimmer,
            HotkeyId::Game => &mut self.game,
        }
    }

    /// Binds `key` to `id`; another id holding the same combination loses it (the newer commit
    /// wins). Returns whether anything changed.
    pub fn set_hotkey(&mut self, id: HotkeyId, key: Option<Hotkey>) -> bool {
        let mut changed = false;
        if key.is_some() {
            for other in HotkeyId::ALL {
                if other != id && self.hotkey(other) == key {
                    *self.slot(other) = None;
                    changed = true;
                }
            }
        }
        let slot = self.slot(id);
        if *slot != key {
            *slot = key;
            changed = true;
        }
        changed
    }
}

fn parse_step(value: &str) -> Option<BrightnessStep> {
    match value {
        "5" => Some(BrightnessStep::Five),
        "10" => Some(BrightnessStep::Ten),
        "20" => Some(BrightnessStep::Twenty),
        _ => None,
    }
}

/// Applies one parity line. `None` for a key it does not own; otherwise whether the value was
/// good.
pub(super) fn apply(p: &mut Parity, key: &str, value: &str) -> Option<bool> {
    let id = match key {
        "output_pin" => {
            value.clone_into(&mut p.pin_id);
            return Some(true);
        }
        "output_pin_name" => {
            value.clone_into(&mut p.pin_name);
            return Some(true);
        }
        "brightness_step" => return Some(parse_step(value).map(|v| p.step = v).is_some()),
        "hotkey_summon" => HotkeyId::Summon,
        "hotkey_brighter" => HotkeyId::Brighter,
        "hotkey_dimmer" => HotkeyId::Dimmer,
        "hotkey_game" => HotkeyId::Game,
        _ => return None,
    };
    // An empty value unbinds; anything else must be a full combination.
    if value.is_empty() {
        *p.slot(id) = None;
        return Some(true);
    }
    Some(
        Hotkey::parse(value)
            .map(|k| *p.slot(id) = Some(k))
            .is_some(),
    )
}

fn hotkey_text(key: Option<Hotkey>) -> String {
    key.map(Hotkey::to_text).unwrap_or_default()
}

/// The seven parity lines in a fixed order, each ending with a newline.
pub(super) fn lines(p: &Parity) -> String {
    format!(
        "output_pin={}\noutput_pin_name={}\nhotkey_summon={}\nhotkey_brighter={}\n\
         hotkey_dimmer={}\nhotkey_game={}\nbrightness_step={}\n",
        p.pin_id,
        p.pin_name,
        hotkey_text(p.summon),
        hotkey_text(p.brighter),
        hotkey_text(p.dimmer),
        hotkey_text(p.game),
        p.step.percent(),
    )
}

#[cfg(test)]
mod tests;
