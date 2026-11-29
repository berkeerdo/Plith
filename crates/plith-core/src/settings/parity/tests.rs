use super::*;
use crate::settings::{parse, serialize};

fn key(text: &str) -> Option<Hotkey> {
    Hotkey::parse(text)
}

#[test]
fn defaults_are_unbound_and_ten() {
    let (s, problems) = parse("");
    assert!(problems.is_empty());
    assert_eq!(s.parity, Parity::default());
    assert_eq!(s.parity.step.percent(), 10);
}

#[test]
fn round_trip_all_six_keys() {
    let mut s = parse("").0;
    s.parity = Parity {
        pin_id: "{0.0.0.00000000}.{abc}".to_owned(),
        pin_name: "Speakers (USB DAC)".to_owned(),
        summon: key("ctrl+alt+i"),
        brighter: key("ctrl+alt+up"),
        dimmer: key("ctrl+alt+down"),
        step: BrightnessStep::Twenty,
    };
    assert!(s.parity.summon.is_some() && s.parity.dimmer.is_some());
    let (back, problems) = parse(&serialize(&s));
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(back.parity, s.parity);
}

#[test]
fn bare_key_line_rejected() {
    let (s, problems) = parse("hotkey_summon=q\n");
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("hotkey_summon"));
    assert_eq!(s.parity.summon, None);
}

#[test]
fn empty_value_unbinds() {
    let (s, problems) = parse("hotkey_dimmer=ctrl+alt+d\nhotkey_dimmer=\n");
    assert!(problems.is_empty());
    assert_eq!(s.parity.dimmer, None);
}

#[test]
fn bad_step_rejected() {
    let (s, problems) = parse("brightness_step=7\n");
    assert_eq!(problems.len(), 1);
    assert_eq!(s.parity.step, BrightnessStep::Ten);
}

#[test]
fn nearest_snaps() {
    assert_eq!(BrightnessStep::nearest(7), BrightnessStep::Ten);
    assert_eq!(BrightnessStep::nearest(8), BrightnessStep::Ten);
    assert_eq!(BrightnessStep::nearest(15), BrightnessStep::Twenty);
    assert_eq!(BrightnessStep::nearest(1), BrightnessStep::Five);
    assert_eq!(BrightnessStep::nearest(50), BrightnessStep::Twenty);
}

#[test]
fn lines_sit_between_picks_and_update_check() {
    let text = serialize(&parse("accent.gece=#FFB224\n").0);
    let pin = text.find("output_pin=").expect("pin line");
    assert!(text.find("accent.gece=").expect("accent line") < pin);
    assert!(pin < text.find("update_check=").expect("update line"));
}
