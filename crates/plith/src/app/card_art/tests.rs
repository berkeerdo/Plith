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

/// FNV-1a over the thumbnail's bytes.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// The hashes of Halka's thumbnails at 1x and 2x. Re-recorded once (Ruling B8): a card now shows
/// the window the open island shows, the floor placed by its anchor and cropped to the 620 DIP
/// island, and Halka's floor is 640 wide, so the window is a little narrower than the old whole
/// floor. Halka rests with its rings faded out, so the card is still the plain fabric.
#[test]
fn halka_card_is_the_island_window() {
    let got: Vec<u64> = [1.0, 2.0]
        .iter()
        .map(|scale| fnv(&art_of("halka", *scale).0.bgra))
        .collect();
    assert_eq!(
        got,
        [14_555_397_401_034_898_405, 12_802_539_287_656_983_051],
        "hashes of the Halka cards"
    );
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for b in bytes {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

#[allow(clippy::cast_possible_truncation, clippy::trivially_copy_pass_by_ref)] // tiny test PNGs
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let body: Vec<u8> = kind.iter().chain(data).copied().collect();
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

/// A solid `width` by `height` RGBA PNG (uncompressed deflate blocks), leaked for `'static`.
#[allow(clippy::cast_possible_truncation, clippy::same_item_push)] // tiny test PNGs
fn png(width: u32, height: u32, rgba: [u8; 4]) -> &'static [u8] {
    png_by_column(width, height, |_| rgba)
}

/// As `png`, with the colour of each column given by `colour`.
#[allow(clippy::cast_possible_truncation, clippy::same_item_push)] // tiny test PNGs
fn png_by_column(width: u32, height: u32, colour: impl Fn(u32) -> [u8; 4]) -> &'static [u8] {
    let mut raw = Vec::new();
    for _ in 0..height {
        raw.push(0);
        for x in 0..width {
            raw.extend_from_slice(&colour(x));
        }
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (i, block) in blocks.iter().enumerate() {
        z.push(u8::from(i + 1 == blocks.len()));
        z.extend_from_slice(&(block.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(block.len() as u16)).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &raw {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut head = Vec::new();
    head.extend_from_slice(&width.to_be_bytes());
    head.extend_from_slice(&height.to_be_bytes());
    head.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    Box::leak(out.into_boxed_slice())
}

#[test]
fn edge_pack_card_shows_edge() {
    com();
    let files: &'static [(&'static str, &'static [u8])] = Box::leak(Box::new([
        ("floor-1x", png(620, 350, [255, 0, 0, 255])),
        ("edge-1x", png(620, 6, [0, 0, 255, 255])),
    ]));
    let fake = BuiltinPack {
        manifest: BUILTIN[1].manifest,
        files,
    };
    let mut parsed = parse_pack(BUILTIN[1].manifest).unwrap();
    parsed.signature = plith_core::theme::pack::Signature::Layers;
    parsed.placement.edge_height = Some(6.0);
    parsed.placement.overlays.clear();
    let art = card_art(&fake, &parsed, 1.0);
    let mid = art.width / 2;
    assert_eq!(at(&art, mid, art.height - 1), [255, 0, 0, 255], "the edge");
    assert_eq!(at(&art, mid, art.height / 2), [0, 0, 255, 255], "the floor");
}

#[test]
fn a_wide_floor_card_shows_the_island_window() {
    com();
    // A floor twice the island's width: green quarter, a red middle half, blue quarter. The
    // island, anchored at the centre, shows only the red middle.
    let floor = png_by_column(1240, 350, |x| match x {
        0..310 => [0, 255, 0, 255],
        310..930 => [255, 0, 0, 255],
        _ => [0, 0, 255, 255],
    });
    let files: &'static [(&'static str, &'static [u8])] =
        Box::leak(Box::new([("floor-1x", floor)]));
    let fake = BuiltinPack {
        manifest: BUILTIN[1].manifest,
        files,
    };
    let mut parsed = parse_pack(BUILTIN[1].manifest).unwrap();
    parsed.signature = plith_core::theme::pack::Signature::Feed;
    parsed.placement.anchor = (620.0, 33.0);
    parsed.placement.edge_height = None;
    parsed.placement.overlays.clear();
    let art = card_art(&fake, &parsed, 1.0);
    assert_eq!((art.width, art.height), card_px(1.0));
    for x in [4, art.width / 2, art.width - 6] {
        assert_eq!(
            at(&art, x, 10),
            [0, 0, 255, 255],
            "column {x} is the red middle"
        );
    }
}
