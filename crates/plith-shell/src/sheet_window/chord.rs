//! The keys of an armed recorder row: a key down with the live modifiers becomes one
//! [`SheetKey`]. Pure: the window reads the modifier state and calls [`map_chord`].

use plith_core::hotkey::Mods;
use plith_core::sheet::SheetKey;

/// The modifier virtual keys (generic and left/right): one alone records nothing.
fn is_modifier(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

/// What a key down means to an armed row. Escape, Delete and Backspace come as their own keys;
/// a modifier alone is `None`; any other key is a [`SheetKey::Chord`] with the live modifiers
/// (the recorder ignores one with no modifier).
// Allowed: four modifier flags are the shape of the live key state the window reads.
#[allow(clippy::fn_params_excessive_bools)]
pub(super) fn map_chord(
    vk: u16,
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
) -> Option<SheetKey> {
    match vk {
        0x1B => return Some(SheetKey::Escape),
        0x2E => return Some(SheetKey::Delete),
        0x08 => return Some(SheetKey::Backspace),
        _ => {}
    }
    if is_modifier(vk) {
        return None;
    }
    let mut mods = Mods::default();
    for (held, bit) in [
        (ctrl, Mods::CTRL),
        (alt, Mods::ALT),
        (shift, Mods::SHIFT),
        (win, Mods::WIN),
    ] {
        if held {
            mods = mods | bit;
        }
    }
    Some(SheetKey::Chord { mods, vk })
}

#[cfg(test)]
mod tests;
