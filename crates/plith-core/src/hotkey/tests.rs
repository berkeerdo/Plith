use super::*;

#[test]
fn parse_round_trips() {
    for text in [
        "ctrl+alt+b",
        "shift+win+f9",
        "ctrl+num+",
        "alt+f24",
        "ctrl+7",
        "shift+up",
        "ctrl+alt+shift+win+oem1",
    ] {
        assert_eq!(Hotkey::parse(text).unwrap().to_text(), text);
    }
}

#[test]
fn parse_ignores_case_and_order() {
    assert_eq!(Hotkey::parse("ALT+Ctrl+B"), Hotkey::parse("ctrl+alt+b"));
}

#[test]
fn parse_rejects_bare_and_modifier_only() {
    for text in [
        "b",
        "ctrl",
        "ctrl+shift",
        "ctrl+nosuchkey",
        "",
        "ctrl++",
        "ctrl+",
        "+b",
    ] {
        assert_eq!(Hotkey::parse(text), None, "{text}");
    }
}

#[test]
fn parse_reads_the_numpad_plus_key() {
    let k = Hotkey::parse("ctrl+num+").unwrap();
    assert_eq!((k.mods, k.vk), (Mods::CTRL, 0x6B));
}

#[test]
fn new_refuses_empty_mods_and_modifier_keys() {
    assert_eq!(Hotkey::new(Mods(0), 0x42), None);
    for vk in [0x10, 0x11, 0x12, 0x5B, 0x5C, 0xA0, 0xA3, 0xA5] {
        assert_eq!(Hotkey::new(Mods::CTRL, vk), None, "{vk:#x}");
    }
    assert!(Hotkey::new(Mods::CTRL | Mods::ALT, 0x42).is_some());
}

#[test]
fn new_bounds_the_virtual_key_to_1_through_255() {
    assert_eq!(Hotkey::new(Mods::CTRL, 0), None);
    assert_eq!(Hotkey::new(Mods::CTRL, 256), None);
    assert_eq!(Hotkey::new(Mods::CTRL, u16::MAX), None);
    assert!(Hotkey::new(Mods::CTRL, 1).is_some());
    assert!(Hotkey::new(Mods::CTRL, 255).is_some());
    assert_eq!(Hotkey::from_wpf(2, 256), None);
    assert_eq!(Hotkey::from_wpf(2, 0), None);
}

#[test]
fn from_wpf_maps_bits_and_vk() {
    let k = Hotkey::from_wpf(2 | 1, 0x42).unwrap();
    assert_eq!(k.to_text(), "ctrl+alt+b");
    assert_eq!(Hotkey::from_wpf(0, 0x42), None);
    assert_eq!(Hotkey::from_wpf(2, 0), None);
    assert_eq!(Hotkey::from_wpf(2, 300), None);
}

#[test]
fn fallback_label_reads_like_windows() {
    assert_eq!(
        Hotkey::parse("ctrl+alt+b").unwrap().fallback_label(),
        "Ctrl+Alt+B"
    );
    assert_eq!(
        Hotkey::parse("ctrl+num+").unwrap().fallback_label(),
        "Ctrl+Num +"
    );
    assert_eq!(Hotkey::parse("win+f9").unwrap().fallback_label(), "Win+F9");
}

#[test]
fn ids_round_trip() {
    for id in HotkeyId::ALL {
        assert_eq!(HotkeyId::from_raw(id as i32), Some(id));
    }
    assert_eq!(HotkeyId::from_raw(0), None);
}

#[test]
fn unknown_vk_round_trips() {
    // 0xE7 (VK_PACKET) is not in the table.
    let k = Hotkey::new(Mods::CTRL, 0xE7).unwrap();
    assert_eq!(k.to_text(), "ctrl+vke7");
    assert_eq!(Hotkey::parse("ctrl+vke7"), Some(k));
    assert_eq!(Hotkey::parse("CTRL+vkE7"), Some(k));
    assert_eq!(Hotkey::parse("ctrl+vk0f"), Hotkey::new(Mods::CTRL, 0x0F));
    for text in [
        "ctrl+vk00",
        "ctrl+vk100",
        "ctrl+vk11",
        "ctrl+vka0",
        "ctrl+vk42",
    ] {
        assert_eq!(Hotkey::parse(text), None, "{text}");
    }
}

#[test]
fn key_table_has_unique_vks_and_names() {
    for (i, a) in names::KEYS.iter().enumerate() {
        for b in &names::KEYS[i + 1..] {
            assert_ne!(a.0, b.0, "vk {:#x}", a.0);
            assert_ne!(a.1, b.1, "name {}", a.1);
        }
    }
}

#[test]
fn game_id_round_trips() {
    assert_eq!(HotkeyId::from_raw(4), Some(HotkeyId::Game));
    assert_eq!(HotkeyId::COUNT, HotkeyId::ALL.len());
    for id in HotkeyId::ALL {
        assert_eq!(HotkeyId::from_raw(id as i32), Some(id));
    }
    assert_eq!(HotkeyId::from_raw(5), None);
}
