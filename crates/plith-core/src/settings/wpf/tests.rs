use super::*;
use crate::hotkey::Hotkey;
use crate::settings::parity::BrightnessStep;
use crate::theme::colour::Rgb;
use crate::theme::registry::{AccentPick, ThemeId};

#[test]
fn berkes_config_maps_to_gece_weather_on_no_city() {
    let text = "[General]\nTheme = Dark\n\n[Osd]\nShowWeather = True\nWeatherLocation = \n";
    let (settings, taken) = import(text);
    assert_eq!(settings.theme, ThemeId::gece());
    assert!(settings.weather);
    assert_eq!(settings.location, Settings::default().location);
    assert_eq!(settings.city, "");
    assert_eq!(taken, 2);
}

#[test]
fn light_imports_as_kagit_colours() {
    let (settings, taken) = import("[General]\nTheme = Light\n");
    let gece = ThemeId::gece();
    assert_eq!(settings.theme, gece);
    assert_eq!(settings.floors.get(&gece), Some(&Rgb([0xF3, 0xF2, 0xED])));
    assert_eq!(
        settings.accents.get(&gece),
        Some(&AccentPick::Colour(Rgb([0x3F, 0x6E, 0x00])))
    );
    assert_eq!(taken, 1);
}

#[test]
fn auto_theme_keeps_the_default() {
    let (settings, taken) = import("[General]\nTheme = Auto\n");
    assert_eq!(settings.theme, ThemeId::gece());
    assert!(settings.floors.is_empty() && settings.accents.is_empty());
    assert_eq!(taken, 1);
}

#[test]
fn weather_off_is_taken() {
    let (settings, _) = import("[Osd]\nShowWeather = false\n");
    assert!(!settings.weather);
}

#[test]
fn city_sets_city_mode() {
    let (settings, taken) = import("[Osd]\nWeatherLocation = Ankara\n");
    assert_eq!(settings.location, LocationMode::City);
    assert_eq!(settings.city, "Ankara");
    assert_eq!(taken, 1);
}

#[test]
fn a_long_city_is_capped() {
    let text = format!("[Osd]\nWeatherLocation = {}\n", "a".repeat(500));
    let (settings, _) = import(&text);
    assert_eq!(settings.city.chars().count(), 200);
}

#[test]
fn bom_and_crlf_tolerated() {
    let text = "\u{feff}[General]\r\nTheme = Light\r\n[Osd]\r\nShowWeather = False\r\n";
    let (settings, taken) = import(text);
    assert_eq!(settings.floors.len(), 1);
    assert_eq!(settings.theme, ThemeId::gece());
    assert!(!settings.weather);
    assert_eq!(taken, 2);
}

#[test]
fn keys_outside_their_section_and_unknown_keys_are_ignored() {
    let text =
        "Theme = Light\n[Osd]\nTheme = Light\nSomething = 1\n[General]\nShowWeather = False\n";
    let (settings, taken) = import(text);
    assert_eq!(settings, Settings::default());
    assert_eq!(taken, 0);
}

#[test]
fn empty_text_gives_defaults() {
    assert_eq!(import(""), (Settings::default(), 0));
}

const FULL: &str = "[Audio]\nMonitoredWindowsEndpointId = {0.0.0}.{abc}\n[Osd]\nSummonHotkeyMods=3\nSummonHotkeyKey=66\n[Brightness]\nBrightnessUpHotkeyMods=3\nBrightnessUpHotkeyKey=38\nBrightnessDownHotkeyMods=3\nBrightnessDownHotkeyKey=40\nBrightnessStepPercent=25\n";

#[test]
fn imports_pin_hotkeys_and_step() {
    let (settings, taken) = import(FULL);
    let p = &settings.parity;
    assert_eq!(p.pin_id, "{0.0.0}.{abc}");
    assert_eq!(p.pin_name, "");
    assert_eq!(p.summon, Hotkey::from_wpf(3, 66));
    assert_eq!(p.brighter, Hotkey::from_wpf(3, 38));
    assert_eq!(p.dimmer, Hotkey::from_wpf(3, 40));
    assert!(p.summon.is_some() && p.brighter.is_some() && p.dimmer.is_some());
    assert_eq!(p.step, BrightnessStep::Twenty);
    assert_eq!(taken, 5);
}

#[test]
fn zero_mods_stay_unbound() {
    let (settings, taken) = import("[Osd]\nSummonHotkeyMods=0\nSummonHotkeyKey=66\n");
    assert_eq!(settings.parity.summon, None);
    assert_eq!(taken, 0);
}

#[test]
fn step_out_of_range_snaps() {
    let (low, _) = import("[Brightness]\nBrightnessStepPercent=0\n");
    let (high, _) = import("[Brightness]\nBrightnessStepPercent=90\n");
    assert_eq!(low.parity.step, BrightnessStep::Five);
    assert_eq!(high.parity.step, BrightnessStep::Twenty);
}

#[test]
fn legacy_summon_enum_ignored() {
    let (settings, taken) = import("[Osd]\nSummonHotkey=CtrlAltV\n");
    assert_eq!(settings.parity.summon, None);
    assert_eq!(taken, 0);
}

#[test]
fn equal_combos_later_wins() {
    let text = "[Osd]\nSummonHotkeyMods=3\nSummonHotkeyKey=66\n[Brightness]\nBrightnessUpHotkeyMods=3\nBrightnessUpHotkeyKey=66\n";
    let (settings, _) = import(text);
    assert_eq!(settings.parity.summon, None);
    assert_eq!(settings.parity.brighter, Hotkey::from_wpf(3, 66));
}
