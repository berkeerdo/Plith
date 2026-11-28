#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
//! Offscreen tests of the material worlds on WARP: the edge strip that follows the island's
//! bottom, overlays placed from the bottom edge, the feed floor's offset, a theme switch in the
//! middle of a motion, and the Halka frames the painter must keep drawing pixel for pixel.
//!
//! The fake packs use 1 DIP solid rasters (or a few DIP) so every pixel's colour says which
//! picture drew it.

use plith_core::ambient::LiveValues;
use plith_core::draw::{ArtId, ArtPixels, PageContent};
use plith_core::geometry::IslandShape;
use plith_core::lang::Lang;
use plith_core::material::art::{MaterialArt, ThemePaint};
use plith_core::material::{MaterialLayers, MaterialMotion, Overlay, Reveal};
use plith_core::page::{PageLayer, PageLayers};
use plith_core::pages::PageId;
use plith_core::pages::audio::{PickMode, audio_page, audio_view};
use plith_core::pages::fixtures;
use plith_core::theme::Palette;
use plith_core::theme::builtin::{BUILTIN, BuiltinPack};
use plith_core::theme::pack::{Edge, OverlayAt, Placement, Signature, parse_pack};
use plith_core::theme::registry::{Picks, Registry, ThemeId};
use plith_render::TextSystem;
use plith_render::offscreen::Offscreen;
use plith_render::paint::PaintFrame;
use std::sync::Arc;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

#[path = "support/halka_layers.rs"]
mod halka_layers;
use halka_layers::halka_layers;

const RED: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [255, 0, 0, 255];
const YELLOW: [u8; 4] = [0, 255, 255, 255];

fn com() {
    // SAFETY: initializes COM for this test thread; a repeat call returns S_FALSE and is fine.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

fn island(width: f64, height: f64) -> IslandShape {
    IslandShape {
        width,
        height,
        radius: 24.0,
    }
}

fn offscreen(shape: IslandShape) -> Offscreen {
    let text = TextSystem::new().expect("text system");
    let (w, h) = (shape.width.ceil() as u32, shape.height.ceil() as u32);
    Offscreen::new(w, h, 1.0, Palette::default(), text).expect("offscreen")
}

fn pixel(buf: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * width + x) * 4) as usize;
    [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
}

/// A frame of `shape` with no page content, painted with `layers`.
fn bare(shape: IslandShape, layers: MaterialLayers) -> PaintFrame {
    PaintFrame {
        shape,
        origin: (0.0, 0.0),
        pages: PageLayers::of(&[]),
        content_opacity: 0.0,
        content: Arc::new(PageContent::empty()),
        content_gen: 1,
        live: LiveValues::default(),
        material: layers,
    }
}

/// Fully revealed layers with `overlays` in the first slots, no floor offset, no pill.
fn shown(overlays: &[Overlay], floor_dx: f64) -> MaterialLayers {
    let mut slots = [Overlay::NONE; 4];
    slots[..overlays.len()].copy_from_slice(overlays);
    MaterialLayers {
        reveal: Reveal::Full,
        overlays: slots,
        floor_dx,
        pill: 0.0,
    }
}

fn solid(id: u64, (width, height): (u32, u32), bgra: [u8; 4]) -> Arc<ArtPixels> {
    Arc::new(ArtPixels {
        id: ArtId(id),
        width,
        height,
        bgra: bgra.repeat((width * height) as usize).into(),
    })
}

/// What a fake pack needs besides its rasters.
struct Fake {
    signature: Signature,
    anchor: (f64, f64),
    edge_height: Option<f64>,
    overlays: Vec<(Edge, f64, f64)>,
}

/// A material paint with the placement and signature of `fake` over Halka's palettes and the
/// given 1x rasters.
fn paint(
    fake: &Fake,
    floor: Arc<ArtPixels>,
    edge: Option<Arc<ArtPixels>>,
    overlays: Vec<Arc<ArtPixels>>,
) -> ThemePaint {
    let mut pack = parse_pack(BUILTIN[1].manifest).expect("halka parses");
    pack.signature = fake.signature;
    pack.placement = Placement {
        anchor: fake.anchor,
        edge_height: fake.edge_height,
        reserve_bottom: 0.0,
        overlays: fake
            .overlays
            .iter()
            .enumerate()
            .map(|(i, (from, x, y))| OverlayAt {
                name: format!("o{i}"),
                from: *from,
                x: *x,
                y: *y,
            })
            .collect(),
    };
    let id = ThemeId::parse("halka").expect("id");
    let picks = Picks {
        accent: None,
        floor: None,
        windows_accent: None,
    };
    let resolved = Registry::builtin().resolve(&id, picks);
    let art = MaterialArt {
        floor,
        edge,
        overlays,
        scale_class: 1,
    };
    ThemePaint::material(id, resolved.open, resolved.collapsed, Arc::new(art), &pack)
        .expect("a matching set")
}

#[test]
fn edge_follows_bottom_while_growing() {
    let fake = Fake {
        signature: Signature::Layers,
        anchor: (0.0, 0.0),
        edge_height: Some(6.0),
        overlays: vec![(Edge::Bottom, 0.0, -20.0); 3],
    };
    let dots = (1..=3).map(|n| solid(10 + n, (1, 1), GREEN)).collect();
    let paint = paint(
        &fake,
        solid(1, (1, 1), RED),
        Some(solid(2, (1, 1), BLUE)),
        dots,
    );
    for height in [120.0, 200.0] {
        let shape = island(300.0, height);
        let mut off = offscreen(shape);
        off.set_theme(paint.clone());
        let buf = off.render(&bare(shape, shown(&[], 0.0))).expect("frame");
        let h = height as u32;
        assert_eq!(
            pixel(&buf, 300, 150, h - 3),
            BLUE,
            "near the bottom at {height}"
        );
        assert_eq!(pixel(&buf, 300, 150, h - 6), BLUE, "top row at {height}");
        assert_eq!(pixel(&buf, 300, 150, h - 7), RED, "floor above at {height}");
        assert_eq!(
            pixel(&buf, 300, 20, h - 3),
            BLUE,
            "the strip spans the width"
        );
    }
}

#[test]
fn overlay_bottom_anchor() {
    let fake = Fake {
        signature: Signature::Tension,
        anchor: (0.0, 0.0),
        edge_height: None,
        overlays: vec![(Edge::Bottom, -2.0, -10.0), (Edge::Bottom, -2.0, -8.0)],
    };
    let wires = vec![solid(11, (4, 4), GREEN), solid(12, (4, 4), YELLOW)];
    let paint = paint(&fake, solid(1, (1, 1), RED), None, wires);
    let taut = |dy| shown(&[Overlay::NONE, Overlay { alpha: 1.0, dy }], 0.0);
    for (height, dy) in [(120.0, 0.0), (200.0, 0.0), (120.0, -4.0)] {
        let shape = island(300.0, height);
        let mut off = offscreen(shape);
        off.set_theme(paint.clone());
        let buf = off.render(&bare(shape, taut(dy))).expect("frame");
        let top = (height - 8.0 + dy) as u32;
        let at = |x, y| pixel(&buf, 300, x, y);
        assert_eq!(at(150, top), YELLOW, "first row, height {height} dy {dy}");
        assert_eq!(
            at(150, top + 3),
            YELLOW,
            "last row, height {height} dy {dy}"
        );
        assert_eq!(at(148, top + 1), YELLOW, "left column, height {height}");
        assert_eq!(at(151, top + 1), YELLOW, "right column, height {height}");
        assert_eq!(at(150, top - 1), RED, "above, height {height} dy {dy}");
        assert_eq!(at(150, top + 4), RED, "below, height {height} dy {dy}");
        assert_eq!(at(147, top + 1), RED, "left of it, height {height}");
        assert_eq!(at(152, top + 1), RED, "right of it, height {height}");
    }
}

#[test]
fn feed_floor_offset_left() {
    // A floor twice the island's width: red on the left half, blue on the right half.
    let mut bgra = Vec::new();
    for _row in 0..4 {
        for x in 0..600 {
            bgra.extend_from_slice(if x < 300 { &RED } else { &BLUE });
        }
    }
    let floor = Arc::new(ArtPixels {
        id: ArtId(1),
        width: 600,
        height: 4,
        bgra: bgra.into(),
    });
    let fake = Fake {
        signature: Signature::Feed,
        anchor: (150.0, 0.0),
        edge_height: None,
        overlays: Vec::new(),
    };
    let paint = paint(&fake, floor, None, Vec::new());
    let shape = island(300.0, 120.0);
    // dx as a fraction of the island's width: 0 in place, -0.5 half a width to the left.
    for (dx, left, right) in [(0.0, RED, RED), (-0.5, RED, BLUE), (-1.0, BLUE, BLUE)] {
        let mut off = offscreen(shape);
        off.set_theme(paint.clone());
        let buf = off.render(&bare(shape, shown(&[], dx))).expect("frame");
        assert_eq!(pixel(&buf, 300, 10, 60), left, "left side at dx {dx}");
        assert_eq!(pixel(&buf, 300, 290, 60), right, "right side at dx {dx}");
    }
}

#[test]
fn switch_mid_layers_to_feed_is_clean() {
    let layers = Fake {
        signature: Signature::Layers,
        anchor: (0.0, 0.0),
        edge_height: Some(6.0),
        overlays: vec![(Edge::Bottom, 0.0, -20.0); 3],
    };
    let dots = (1..=3).map(|n| solid(10 + n, (1, 1), YELLOW)).collect();
    let firn = paint(
        &layers,
        solid(1, (1, 1), RED),
        Some(solid(2, (1, 1), BLUE)),
        dots,
    );
    let feed = Fake {
        signature: Signature::Feed,
        anchor: (150.0, 0.0),
        edge_height: None,
        overlays: Vec::new(),
    };
    let serit = paint(&feed, solid(3, (600, 1), GREEN), None, Vec::new());

    let shape = island(300.0, 120.0);
    let mut off = offscreen(shape);
    off.set_theme(firn);
    let mid = shown(
        &[Overlay {
            alpha: 0.5,
            dy: -3.0,
        }; 3],
        0.0,
    );
    let buf = off.render(&bare(shape, mid)).expect("layers frame");
    assert_eq!(
        pixel(&buf, 300, 150, 116),
        BLUE,
        "the edge shows before the switch"
    );

    // The timeline switches with the theme: the new signature starts from its open rest.
    let mut motion = MaterialMotion::new(Signature::Layers);
    motion.expand(0.0, 0.0);
    motion.advance(100.0, 0.3);
    motion.set_signature(Signature::Feed);
    assert_eq!(motion.signature(), Signature::Feed);
    for progress in [0.3, 0.5, 0.8] {
        assert_eq!(
            motion.layers(120.0, progress),
            MaterialLayers::open(Signature::Feed),
            "no mid-timeline state at progress {progress}"
        );
    }
    let rest = motion.layers(120.0, 0.5);

    off.set_theme(serit);
    let buf = off.render(&bare(shape, rest)).expect("feed frame");
    for (x, y) in [(150, 117), (150, 114), (10, 60), (290, 60), (150, 100)] {
        assert_eq!(pixel(&buf, 300, x, y), GREEN, "stale pixel at ({x}, {y})");
    }
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01B3)
    })
}

fn halka_pack() -> &'static BuiltinPack {
    &BUILTIN[1]
}

fn decode(name: &str) -> Arc<ArtPixels> {
    com();
    let bytes = halka_pack()
        .files
        .iter()
        .find(|(file, _)| *file == name)
        .unwrap_or_else(|| panic!("no file {name}"))
        .1;
    let art = plith_media::art::decode_image(bytes, u32::MAX).expect("decodes");
    Arc::new(ArtPixels {
        id: ArtId(art.id),
        width: art.width,
        height: art.height,
        bgra: art.bgra,
    })
}

fn halka() -> ThemePaint {
    let overlays = ["ring-1", "ring-2", "ring-3", "disc"]
        .map(|n| decode(&format!("{n}-1x")))
        .to_vec();
    let art = MaterialArt::without_edge(decode("floor-1x"), overlays, 1);
    let id = ThemeId::parse("halka").expect("id");
    let picks = Picks {
        accent: None,
        floor: None,
        windows_accent: None,
    };
    let resolved = Registry::builtin().resolve(&id, picks);
    let parsed = parse_pack(halka_pack().manifest).expect("parses");
    ThemePaint::material(
        id,
        resolved.open,
        resolved.collapsed,
        Arc::new(art),
        &parsed,
    )
    .expect("a matching set")
}

/// The open audio page's frame with `layers`.
fn audio_frame(layers: MaterialLayers) -> PaintFrame {
    let view = audio_view(
        &fixtures::lit(&fixtures::banana()),
        PickMode::None,
        Lang::Tr,
    );
    let build = audio_page(&view, fixtures::CLOCK, Lang::Tr);
    let mut content = PageContent::empty();
    content.pages[PageId::Audio.index()] = Arc::new(build.list.clone());
    let mut f = bare(build.shape, layers);
    f.content = Arc::new(content);
    f.content_opacity = 1.0;
    f.pages = PageLayers::of(&[PageLayer {
        page: PageId::Audio.index(),
        offset: 0.0,
        opacity: 1.0,
    }]);
    f
}

/// The hash of the Halka frames as drawn before the worlds (recorded at a21bdb5): the open
/// floor at rest, and mid-open (a partial reveal, rings and the lifted disc).
#[test]
fn halka_frames_unchanged() {
    let rest = audio_frame(MaterialLayers::OPEN);
    let mid = audio_frame(halka_layers(0.5, [0.6, 0.3, 0.1], (0.8, 6.0), 0.5));
    let mut got = Vec::new();
    for frame in [&rest, &mid] {
        let mut off = offscreen(frame.shape);
        off.set_theme(halka());
        got.push(fnv(&off.render(frame).expect("frame")));
    }
    assert_eq!(
        got,
        [1_396_045_020_672_491_461, 11_680_545_285_250_203_345],
        "hashes of the Halka frames"
    );
}
