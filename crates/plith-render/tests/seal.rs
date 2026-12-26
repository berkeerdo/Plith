#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
//! Offscreen pixel tests of the OSD helper's pill on WARP: a plain palette set without a theme
//! pack, and the brief shape grown from nothing (spec `2026-12-26-one-volume-look-design.md`).

use plith_core::ambient::LiveValues;
use plith_core::draw::{DisplayList, Ink, Node, PageContent, Rect};
use plith_core::geometry::IslandShape;
use plith_core::material::MaterialLayers;
use plith_core::page::PageLayers;
use plith_core::shapes::{BRIEF, SEAL_REST};
use plith_core::theme::{Palette, hex};
use plith_render::TextSystem;
use plith_render::offscreen::Offscreen;
use plith_render::paint::PaintFrame;
use std::sync::Arc;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

const W: u32 = 300;
const H: u32 = 40;

fn com() {
    // SAFETY: initializes COM for this test thread; a repeat call returns S_FALSE and is fine.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

/// A palette with a flat floor in `floor`, so a floor pixel is one known colour.
fn flat(floor: [f32; 4]) -> Palette {
    Palette {
        floor,
        floor_high: floor,
        ..Palette::setup()
    }
}

/// The pill alone on `shape`, as the helper draws it: no pages, the idle look fully shown.
fn frame(shape: IslandShape, nodes: Vec<Node>) -> PaintFrame {
    let mut content = PageContent::empty();
    content.pill = Arc::new(DisplayList {
        nodes,
        size: (BRIEF.width, BRIEF.height),
    });
    PaintFrame {
        shape,
        origin: (0.0, 0.0),
        pages: PageLayers::empty(),
        content_opacity: 0.0,
        content: Arc::new(content),
        content_gen: 1,
        live: LiveValues::default(),
        material: MaterialLayers::OPEN,
    }
}

fn offscreen() -> Offscreen {
    com();
    let text = TextSystem::new().expect("text system");
    Offscreen::new(W, H, 1.0, Palette::default(), text).expect("offscreen")
}

fn pixel(buf: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
}

fn bgra(c: [f32; 4]) -> [u8; 4] {
    let b = |v: f32| (v * 255.0).round() as u8;
    [b(c[2]), b(c[1]), b(c[0]), 255]
}

fn near(got: [u8; 4], want: [u8; 4], tol: u8, what: &str) {
    let ok = got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= tol);
    assert!(ok, "{what}: got {got:?}, want {want:?} within {tol}");
}

fn count_near(buf: &[u8], want: [u8; 4], tol: u8) -> usize {
    buf.as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= tol))
        .count()
}

/// A bar across the whole pill height in the primary ink.
fn tall_bar() -> Node {
    Node::Fill {
        rect: Rect {
            x: 100.0,
            y: 0.0,
            w: 20.0,
            h: 32.0,
        },
        radius: 0.0,
        ink: Ink::Ink,
    }
}

#[test]
fn set_plain_repaints_the_pill_in_the_new_palette() {
    let mut off = offscreen();
    let (a, b) = (flat(hex(20, 40, 60)), flat(hex(200, 30, 90)));
    let f = frame(BRIEF, vec![tall_bar()]);
    off.set_plain(a, false);
    let first = off.render(&f).expect("render");
    near(
        pixel(&first, 250, 16),
        bgra(a.floor),
        3,
        "floor in the first palette",
    );
    let rebuilt = off.page_rebuilds();
    off.set_plain(b, false);
    let second = off.render(&f).expect("render");
    near(
        pixel(&second, 250, 16),
        bgra(b.floor),
        3,
        "floor in the second palette",
    );
    assert_eq!(
        off.page_rebuilds(),
        rebuilt + 1,
        "the pill is drawn again once"
    );
}

#[test]
fn zero_height_island_draws_nothing() {
    let mut off = offscreen();
    off.set_plain(flat(hex(20, 40, 60)), false);
    let buf = off
        .render(&frame(SEAL_REST, vec![tall_bar()]))
        .expect("render");
    assert!(
        buf.as_chunks::<4>().0.iter().all(|p| p[3] == 0),
        "every pixel clear"
    );
}

#[test]
fn a_growing_shape_clips_the_brief() {
    let mut off = offscreen();
    let palette = flat(hex(20, 40, 60));
    off.set_plain(palette, false);
    let short = IslandShape {
        width: 300.0,
        height: 10.0,
        radius: 0.0,
    };
    let buf = off.render(&frame(short, vec![tall_bar()])).expect("render");
    near(
        pixel(&buf, 110, 5),
        bgra(palette.ink),
        3,
        "the bar inside the shape",
    );
    assert_eq!(pixel(&buf, 110, 20)[3], 0, "the bar below the shape is cut");
}

#[test]
fn set_plain_with_punch_draws_the_bar_as_holes() {
    let line = Node::Stroke {
        points: vec![(20.0, 16.0), (220.0, 16.0)],
        width: 2.0,
        ink: Ink::Flow,
        dashed: false,
    };
    let palette = flat(hex(20, 40, 60));
    let f = frame(BRIEF, vec![line]);
    let mut off = offscreen();
    off.set_plain(palette, false);
    let plain = off.render(&f).expect("render");
    assert!(
        count_near(&plain, bgra(palette.flow), 4) > 0,
        "a plain line in flow"
    );
    off.set_plain(palette, true);
    let punched = off.render(&f).expect("render");
    assert_eq!(
        count_near(&punched, bgra(palette.flow), 4),
        0,
        "no flow colour left"
    );
}
