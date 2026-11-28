use super::*;
use crate::app::material_art::builtin_pack;
use plith_core::theme::registry::ThemeId;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

fn com() {
    // SAFETY: initializes COM for this test thread; a repeat call returns S_FALSE and is fine.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

fn art_of(id: &str, scale: f64) -> (Arc<ArtPixels>, Pack) {
    com();
    let pack = builtin_pack(&ThemeId::parse(id).unwrap()).expect("a built-in pack");
    let parsed = parse_pack(pack.manifest).unwrap();
    (card_art(pack, &parsed, scale), parsed)
}

/// The BGRA pixel at (`x`, `y`).
fn at(art: &ArtPixels, x: u32, y: u32) -> [u8; 4] {
    let i = (y as usize * art.width as usize + x as usize) * 4;
    [
        art.bgra[i],
        art.bgra[i + 1],
        art.bgra[i + 2],
        art.bgra[i + 3],
    ]
}

fn near(got: u8, want: u8, tolerance: u8) -> bool {
    got.abs_diff(want) <= tolerance
}

#[test]
fn card_art_is_whole_floor() {
    for scale in [1.0, 2.0] {
        let (art, parsed) = art_of("halka", scale);
        let Floor::Material { mean, .. } = parsed.open.floor else {
            panic!("halka has a material floor");
        };
        // 87.2 by 48.8 DIP, from the top of the scaled floor.
        assert_eq!((art.width, art.height), card_px(scale));
        let [b, g, r, a] = at(&art, art.width / 2, art.height / 2);
        assert_eq!(a, 255);
        for (got, want) in [(r, mean.0[0]), (g, mean.0[1]), (b, mean.0[2])] {
            assert!(near(got, want, 12), "scale {scale}: {got} vs {want}");
        }
        // The island's bottom corners are cut, the top corners are square.
        assert_eq!(at(&art, 0, art.height - 1)[3], 0);
        assert_eq!(at(&art, art.width - 1, art.height - 1)[3], 0);
        assert_eq!(at(&art, 0, 0)[3], 255);
        assert_eq!(at(&art, art.width - 1, 0)[3], 255);
        assert_eq!(art.id, card_art_id("halka"));
    }
}

#[test]
fn gece_card_is_gradient() {
    let (art, parsed) = art_of("gece", 2.0);
    let Floor::Colour { top, high } = parsed.open.floor else {
        panic!("gece has a colour floor");
    };
    let mid = art.width / 2;
    let first = at(&art, mid, 0);
    let last = at(&art, mid, art.height - 3);
    assert!(
        near(first[2], top.0[0], 1) && near(first[0], top.0[2], 1),
        "{first:?}"
    );
    assert!(
        near(last[2], high.0[0], 2) && near(last[0], high.0[2], 2),
        "{last:?}"
    );
    assert_ne!(first, last, "the two stops differ");
    assert_eq!(at(&art, 0, art.height - 1)[3], 0);
}

#[test]
fn ids_differ_per_pack_and_not_per_scale() {
    assert_ne!(card_art_id("gece"), card_art_id("halka"));
    let (one, _) = art_of("halka", 1.0);
    let (two, _) = art_of("halka", 2.0);
    assert_eq!(one.id, two.id);
    assert!(two.width > one.width);
}

#[test]
fn every_built_in_pack_gets_a_thumbnail() {
    com();
    let all = all_card_art(1.0);
    assert_eq!(all.len(), BUILTIN.len());
}
