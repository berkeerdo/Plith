use super::*;
use crate::theme::builtin::BUILTIN;
use crate::theme::pack::parse_pack;

fn px(art: &ArtPixels, x: u32, y: u32) -> [u8; 4] {
    let at = (y * art.width + x) as usize * 4;
    [
        art.bgra[at],
        art.bgra[at + 1],
        art.bgra[at + 2],
        art.bgra[at + 3],
    ]
}

fn halka() -> Backdrop {
    let b = BUILTIN
        .iter()
        .find(|b| b.manifest.contains("id=halka"))
        .unwrap();
    let pack = parse_pack(b.manifest).unwrap();
    pack.backdrop(&pack.open)
}

fn gece() -> Backdrop {
    let b = BUILTIN
        .iter()
        .find(|b| b.manifest.contains("id=gece"))
        .unwrap();
    let pack = parse_pack(b.manifest).unwrap();
    pack.backdrop(&pack.open)
}

#[test]
fn hue_strip_ends_red() {
    let art = hue_strip(200, 12);
    assert_eq!((art.width, art.height), (200, 12));
    assert_eq!(art.id, HUE_STRIP_ART);
    // BGRA: the first and the last column are red, the middle ones are not.
    let [b, g, r, a] = px(&art, 0, 5);
    assert!(r >= 250 && g <= 8 && b <= 8 && a == 255, "{r} {g} {b}");
    let [b, g, r, a] = px(&art, 199, 5);
    assert!(r >= 250 && g <= 8 && b <= 8 && a == 255, "{r} {g} {b}");
    let [b, _, r, _] = px(&art, 100, 5);
    assert!(r < 20 && b > 200, "the middle is cyan: {r} {b}");
}

#[test]
fn pick_at_round_trips_hex() {
    for r in (0..=255u8).step_by(15) {
        for g in (0..=255u8).step_by(15) {
            for b in (0..=255u8).step_by(15) {
                let rgb = Rgb([r, g, b]);
                let (h, s, l) = hsl_of(rgb);
                assert_eq!(pick_at(h, s, l), rgb, "{}", rgb.to_hex());
            }
        }
    }
    assert_eq!(pick_at(0.0, 1.0, 0.5), Rgb([255, 0, 0]));
    assert_eq!(pick_at(120.0, 1.0, 0.5), Rgb([0, 255, 0]));
    assert_eq!(pick_at(40.0, 0.3, 1.0), Rgb([255, 255, 255]));
    assert_eq!(pick_at(40.0, 0.3, 0.0), Rgb([0, 0, 0]));
}

#[test]
fn sl_square_greys_unreachable() {
    let art = sl_square(30.0, 200, 100, &halka());
    // Top right: near white, which Halka's light floor cannot show: blended 70% toward #2B2824.
    let clear = sl_square(30.0, 200, 100, &gece());
    let [rb, rg, rr, _] = px(&clear, 199, 0);
    assert!(rr >= 250 && rg >= 250 && rb >= 250, "the corner is white");
    let [b, g, r, a] = px(&art, 199, 0);
    assert_eq!(a, 255);
    // Integer form of round(raw * 0.3 + grey * 0.7).
    let want = |raw: u8, grey: u32| u8::try_from((u32::from(raw) * 3 + grey * 7 + 5) / 10).unwrap();
    assert_eq!([r, g, b], [want(rr, 43), want(rg, 40), want(rb, 36)]);
    // Bottom: black passes 3:1 and is untouched.
    let none = sl_square(30.0, 200, 100, &Backdrop::Flat { lums: Vec::new() });
    assert_eq!(px(&art, 100, 99), px(&none, 100, 99));
    assert!(px(&art, 100, 99)[2] < 8, "near black");
}

#[test]
fn the_square_runs_saturation_across_and_lightness_down() {
    let art = sl_square(0.0, 100, 100, &Backdrop::Flat { lums: Vec::new() });
    // Left column is grey, the right column at mid height is the pure hue.
    let [b, g, r, _] = px(&art, 0, 50);
    assert!(r.abs_diff(g) < 4 && g.abs_diff(b) < 4, "{r} {g} {b}");
    let [b, g, r, _] = px(&art, 99, 50);
    assert!(r > 250 && g < 8 && b < 8, "{r} {g} {b}");
    // Lightness falls downwards: a lighter top than bottom.
    assert!(px(&art, 50, 5)[2] > px(&art, 50, 95)[2]);
}

#[test]
fn the_art_id_follows_the_hue_and_the_backdrop() {
    let (a, b) = (halka(), gece());
    assert_eq!(sl_art_id(30.0, &a), sl_art_id(30.2, &a), "whole degrees");
    assert_ne!(sl_art_id(30.0, &a), sl_art_id(32.0, &a));
    assert_ne!(sl_art_id(30.0, &a), sl_art_id(30.0, &b));
    assert_ne!(sl_art_id(30.0, &a), HUE_STRIP_ART);
    assert_eq!(sl_square(30.0, 20, 10, &a).id, sl_art_id(30.0, &a));
}

#[test]
#[ignore = "timing: run in release"]
fn sl_square_120_px_under_2_ms() {
    // One 2x regeneration: 400 x 200 pixels.
    let backdrop = halka();
    let started = std::time::Instant::now();
    let art = sl_square(200.0, 400, 200, &backdrop);
    let took = started.elapsed();
    assert_eq!(art.width, 400);
    println!("sl_square 400x200: {took:?}");
    assert!(took.as_secs_f64() < 0.002, "{took:?}");
}
