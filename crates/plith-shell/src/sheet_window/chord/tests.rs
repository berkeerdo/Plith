use super::*;

#[test]
fn a_letter_with_ctrl_is_a_chord() {
    assert_eq!(
        map_chord(0x42, true, false, false, false),
        Some(SheetKey::Chord {
            mods: Mods::CTRL,
            vk: 0x42
        })
    );
}

#[test]
fn all_four_modifiers_combine() {
    assert_eq!(
        map_chord(0x70, true, true, true, true),
        Some(SheetKey::Chord {
            mods: Mods::CTRL | Mods::ALT | Mods::SHIFT | Mods::WIN,
            vk: 0x70
        })
    );
}

#[test]
fn a_modifier_alone_is_nothing() {
    for vk in [
        0x10, 0x11, 0x12, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5,
    ] {
        assert_eq!(map_chord(vk, true, false, false, false), None, "vk {vk:#x}");
    }
}

#[test]
fn escape_delete_and_backspace_are_their_own_keys() {
    assert_eq!(
        map_chord(0x1B, false, false, false, false),
        Some(SheetKey::Escape)
    );
    assert_eq!(
        map_chord(0x2E, true, false, false, false),
        Some(SheetKey::Delete)
    );
    assert_eq!(
        map_chord(0x08, false, false, false, false),
        Some(SheetKey::Backspace)
    );
}

#[test]
fn a_plain_key_is_a_chord_without_modifiers() {
    assert_eq!(
        map_chord(0x42, false, false, false, false),
        Some(SheetKey::Chord {
            mods: Mods::default(),
            vk: 0x42
        })
    );
}
