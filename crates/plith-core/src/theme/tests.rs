use super::*;

/// A colour's channels as bits, for exact comparisons.
fn bits(c: [f32; 4]) -> [u32; 4] {
    c.map(f32::to_bits)
}

#[test]
fn contrast_matches_wcag_extremes() {
    let black = [0.0, 0.0, 0.0, 1.0];
    let white = [1.0, 1.0, 1.0, 1.0];
    assert!((contrast(black, white) - 21.0).abs() < 1e-6);
    assert!((contrast(white, black) - 21.0).abs() < 1e-6);
    assert!((contrast(white, white) - 1.0).abs() < 1e-9);
}

#[test]
fn resolve_maps_every_role() {
    let p = Palette::setup();
    assert_eq!(bits(p.resolve(Ink::Floor)), bits(p.floor));
    assert_eq!(bits(p.resolve(Ink::FloorHigh)), bits(p.floor_high));
    assert_eq!(bits(p.resolve(Ink::Border)), bits(p.border));
    assert_eq!(bits(p.resolve(Ink::Ink)), bits(p.ink));
    assert_eq!(bits(p.resolve(Ink::Muted)), bits(p.muted));
    assert_eq!(bits(p.resolve(Ink::Faint)), bits(p.faint));
    assert_eq!(bits(p.resolve(Ink::Track)), bits(p.track));
    assert_eq!(bits(p.resolve(Ink::FaintTrack)), bits(p.faint_track));
    assert_eq!(bits(p.resolve(Ink::Flow)), bits(p.flow));
}

#[test]
fn hex_channels_are_straight_rgba() {
    assert_eq!(bits(hex(0xFF, 0x00, 0x33)), bits([1.0, 0.0, 0.2, 1.0]));
}

#[test]
fn setup_palette_is_lime_with_readable_text() {
    let p = Palette::setup();
    assert_eq!(bits(p.floor), bits(hex(204, 251, 12)));
    for (name, ink) in [("ink", p.ink), ("muted", p.muted), ("faint", p.faint)] {
        assert!(contrast(ink, p.floor) >= 4.5, "{name} on the lime floor");
    }
    // The button label is lime on the black pill.
    assert!(contrast(p.flow, [0.0, 0.0, 0.0, 1.0]) >= 7.0);
}

#[test]
fn fixed_ink_is_its_own_colour_in_any_palette() {
    let want = hex(200, 50, 100);
    for p in [Palette::default(), Palette::setup()] {
        assert_eq!(bits(p.resolve(Ink::Fixed([200, 50, 100]))), bits(want));
    }
}

#[test]
fn rgba8_round_trips_an_8_bit_palette() {
    let p = Palette::setup();
    assert_eq!(Palette::from_rgba8(p.to_rgba8()), p);
}

#[test]
fn rgba8_order_is_floor_to_flow() {
    let roles = Palette::setup().to_rgba8();
    assert_eq!(roles[0], [204, 251, 12, 255]);
    assert_eq!(roles[8], [0xCA, 0xFF, 0x33, 255]);
}

#[test]
fn rgba8_rounds_and_clamps() {
    let mut p = Palette::setup();
    p.floor = [0.5, 1.2, -0.1, 1.0];
    assert_eq!(p.to_rgba8()[0], [128, 255, 0, 255]);
}

#[test]
fn pill_palette_of_a_plain_world_takes_floor_and_border_from_open() {
    let (open, collapsed) = (Palette::setup(), Palette::default());
    let pill = pill_palette(&open, &collapsed, false);
    assert_eq!(
        (pill.floor, pill.floor_high, pill.border),
        (open.floor, open.floor_high, open.border)
    );
    assert_eq!(
        (pill.ink, pill.track, pill.flow),
        (collapsed.ink, collapsed.track, collapsed.flow)
    );
}

#[test]
fn pill_palette_of_a_material_world_is_the_collapsed_face() {
    let (open, collapsed) = (Palette::setup(), Palette::default());
    assert_eq!(pill_palette(&open, &collapsed, true), collapsed);
}

#[test]
fn pill_default_is_gece_plain_pill_palette() {
    use registry::{Picks, Registry, ThemeId};
    let picks = Picks {
        accent: None,
        floor: None,
        windows_accent: None,
    };
    let gece = Registry::builtin().resolve(&ThemeId::gece(), picks);
    assert_eq!(
        Palette::pill_default(),
        pill_palette(&gece.open, &gece.collapsed, gece.material)
    );
}
