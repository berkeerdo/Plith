#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
//! Offscreen pixel tests of the punch flow style on WARP: levels and marks drawn as rows of
//! round holes in the primary ink, and the fill style left exactly as it was.
//!
//! The theme is Halka's pack with a flat 1 DIP floor and the flow style forced to punch, so the
//! floor pixels are one known colour and every hole is easy to tell from it.

use plith_core::ambient::{LiveValues, TraceSamples};
use plith_core::draw::{
    ArtId, ArtPixels, DisplayList, Ink, LiveNode, LiveRail, Node, PageContent, Rect, SeekTimeline,
    StationMark,
};
use plith_core::geometry::IslandShape;
use plith_core::material::MaterialLayers;
use plith_core::material::art::{MaterialArt, ThemePaint};
use plith_core::page::{PageLayer, PageLayers};
use plith_core::theme::Palette;
use plith_core::theme::builtin::BUILTIN;
use plith_core::theme::pack::{FlowStyle, Placement, parse_pack};
use plith_core::theme::registry::{Picks, Registry, ThemeId};
use plith_render::TextSystem;
use plith_render::offscreen::Offscreen;
use plith_render::paint::PaintFrame;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

const W: u32 = 300;
const H: u32 = 140;
const SHAPE: IslandShape = IslandShape {
    width: 300.0,
    height: 140.0,
    radius: 24.0,
};

fn com() {
    // SAFETY: initializes COM for this test thread; a repeat call returns S_FALSE and is fine.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

fn frame(nodes: Vec<Node>, live: LiveValues) -> PaintFrame {
    let mut content = PageContent::empty();
    content.pages[0] = Arc::new(DisplayList {
        nodes,
        size: (SHAPE.width, SHAPE.height),
    });
    PaintFrame {
        shape: SHAPE,
        origin: (0.0, 0.0),
        pages: PageLayers::of(&[PageLayer {
            page: 0,
            offset: 0.0,
            opacity: 1.0,
        }]),
        content_opacity: 1.0,
        content: Arc::new(content),
        content_gen: 1,
        live,
        material: MaterialLayers::OPEN,
    }
}

/// Halka's palettes over a flat floor, drawn with `style`.
fn paint(style: FlowStyle) -> ThemePaint {
    let mut pack = parse_pack(BUILTIN[1].manifest).expect("halka parses");
    pack.flow_style = style;
    pack.placement = Placement {
        anchor: (0.0, 0.0),
        edge_height: None,
        reserve_bottom: 0.0,
        overlays: Vec::new(),
    };
    let id = ThemeId::parse("halka").expect("id");
    let picks = Picks {
        accent: None,
        floor: None,
        windows_accent: None,
    };
    let resolved = Registry::builtin().resolve(&id, picks);
    let floor = Arc::new(ArtPixels {
        id: ArtId(900),
        width: 1,
        height: 1,
        bgra: vec![40, 40, 40, 255].into(),
    });
    let art = MaterialArt::without_edge(floor, Vec::new(), 1);
    ThemePaint::material(id, resolved.open, resolved.collapsed, Arc::new(art), &pack)
        .expect("a matching set")
}

fn render_with(theme: ThemePaint, f: &PaintFrame) -> Vec<u8> {
    com();
    let text = TextSystem::new().expect("text system");
    let mut off = Offscreen::new(W, H, 1.0, Palette::default(), text).expect("offscreen");
    off.set_theme(theme);
    off.render(f).expect("render")
}

fn punched(f: &PaintFrame) -> (Vec<u8>, Palette) {
    let theme = paint(FlowStyle::Punch);
    let palette = theme.open();
    assert_ne!(
        bgra(palette.flow),
        bgra(palette.ink),
        "the test needs flow apart from ink"
    );
    (render_with(theme, f), palette)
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

/// How many pixels are within `tol` of `want`.
fn count_near(buf: &[u8], want: [u8; 4], tol: u8) -> usize {
    buf.as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= tol))
        .count()
}

/// The island floor where nothing is drawn.
fn floor(buf: &[u8]) -> [u8; 4] {
    pixel(buf, 150, 125)
}

#[test]
fn punch_ruler_is_holes() {
    // A 2 DIP flow line from x 20 to 120 at y 70: 3 DIP holes, pitch 5, 20 of them centred in
    // the span, so centres run 22.5, 27.5 ... 117.5.
    let line = Node::Stroke {
        points: vec![(20.0, 70.0), (120.0, 70.0)],
        width: 2.0,
        ink: Ink::Flow,
        dashed: false,
    };
    let (buf, p) = punched(&frame(vec![line], LiveValues::default()));
    near(pixel(&buf, 22, 69), bgra(p.ink), 3, "first hole");
    near(pixel(&buf, 117, 70), bgra(p.ink), 3, "last hole");
    near(
        pixel(&buf, 25, 69),
        floor(&buf),
        3,
        "between holes is floor",
    );
    near(
        pixel(&buf, 25, 70),
        floor(&buf),
        3,
        "between holes is floor, below",
    );
    near(pixel(&buf, 72, 69), bgra(p.ink), 3, "a hole mid-row");
    near(
        pixel(&buf, 22, 67),
        floor(&buf),
        3,
        "a hole is 3 DIP across, above",
    );
    near(
        pixel(&buf, 22, 72),
        floor(&buf),
        3,
        "a hole is 3 DIP across, below",
    );
    assert_eq!(count_near(&buf, bgra(p.flow), 4), 0, "no flow colour left");
}

#[test]
fn punch_station_is_one_hole() {
    let station = Node::Station {
        x: 240.0,
        y: 60.0,
        mark: StationMark::Filled,
        ink: Ink::Flow,
    };
    let (buf, p) = punched(&frame(vec![station], LiveValues::default()));
    near(pixel(&buf, 240, 60), bgra(p.ink), 3, "hole centre");
    near(
        pixel(&buf, 238, 60),
        bgra(p.ink),
        3,
        "inside the 6 DIP hole",
    );
    near(pixel(&buf, 244, 60), floor(&buf), 3, "right of the hole");
    near(pixel(&buf, 236, 60), floor(&buf), 3, "left of the hole");
    near(
        pixel(&buf, 237, 56),
        floor(&buf),
        3,
        "round, not the 8 DIP square",
    );
    assert_eq!(count_near(&buf, bgra(p.flow), 4), 0, "no flow colour left");
}

#[test]
fn punch_meter_and_seek_are_holes() {
    let meter = Node::Live(LiveNode::Meter {
        rect: Rect {
            x: 20.0,
            y: 20.0,
            w: 100.0,
            h: 6.0,
        },
        rail: LiveRail::Strip,
        index: 0,
    });
    let stamp = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
    let seek = Node::Live(LiveNode::Seek {
        rect: Rect {
            x: 20.0,
            y: 95.0,
            w: 200.0,
            h: 10.0,
        },
        timeline: SeekTimeline {
            position_s: 60.0,
            duration_s: 120.0,
            stamp,
            playing: true,
        },
        ink: Ink::Flow,
    });
    let live = LiveValues {
        strips: vec![[0.5, 0.5]],
        now: stamp,
        ..LiveValues::default()
    };
    let (buf, p) = punched(&frame(vec![meter, seek], live));
    // Meter: 50 DIP wide, 10 holes from centre 22.5 at y 23.
    near(pixel(&buf, 22, 22), bgra(p.ink), 3, "meter hole");
    near(pixel(&buf, 25, 22), floor(&buf), 3, "between meter holes");
    near(pixel(&buf, 100, 22), floor(&buf), 3, "past the level");
    // Seek: the played half is holes from 22.5 at y 100, a 6 DIP hole at the head (120).
    near(pixel(&buf, 22, 99), bgra(p.ink), 3, "seek hole");
    near(pixel(&buf, 25, 99), floor(&buf), 3, "between seek holes");
    near(pixel(&buf, 121, 100), bgra(p.ink), 3, "head hole");
    assert_eq!(count_near(&buf, bgra(p.flow), 4), 0, "no flow colour left");
}

#[test]
fn punch_trace_puts_a_hole_at_each_sample() {
    let trace = Node::Live(LiveNode::Trace {
        rect: Rect {
            x: 100.5,
            y: 40.5,
            w: 64.0,
            h: 16.0,
        },
        rail: LiveRail::Strip,
        index: 0,
    });
    let live = LiveValues {
        traces: vec![TraceSamples(vec![1.0; 9])],
        ..LiveValues::default()
    };
    let (buf, p) = punched(&frame(vec![trace], live));
    // Full scale: samples sit 14 DIP above the baseline, x = 100 + 8 i; a hole is 2 DIP across.
    near(pixel(&buf, 108, 41), bgra(p.ink), 3, "a sample hole");
    near(pixel(&buf, 104, 41), floor(&buf), 3, "between sample holes");
}

/// FNV-1a over the pixels: a stable stand-in for a stored fixture.
fn fnv(buf: &[u8]) -> u64 {
    buf.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Every flow-ink shape the fill style draws: a fill, a dashed and a solid stroke, stations of
/// both marks, a meter, a trace and a seek.
fn fill_frame() -> PaintFrame {
    let rect = |x, y, w, h| Rect { x, y, w, h };
    let stamp = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
    let nodes = vec![
        Node::Fill {
            rect: rect(20.0, 10.0, 40.0, 16.0),
            radius: 4.0,
            ink: Ink::Flow,
        },
        Node::Stroke {
            points: vec![(20.0, 40.0), (160.0, 40.0), (200.0, 60.0)],
            width: 2.0,
            ink: Ink::Flow,
            dashed: false,
        },
        Node::Stroke {
            points: vec![(20.0, 50.0), (160.0, 50.0)],
            width: 1.0,
            ink: Ink::Flow,
            dashed: true,
        },
        Node::Station {
            x: 240.0,
            y: 30.0,
            mark: StationMark::Filled,
            ink: Ink::Flow,
        },
        Node::Station {
            x: 260.0,
            y: 30.0,
            mark: StationMark::Hollow,
            ink: Ink::Flow,
        },
        Node::Live(LiveNode::Meter {
            rect: rect(20.0, 70.0, 100.0, 6.0),
            rail: LiveRail::Strip,
            index: 0,
        }),
        Node::Live(LiveNode::Trace {
            rect: rect(150.0, 70.0, 64.0, 16.0),
            rail: LiveRail::Strip,
            index: 0,
        }),
        Node::Live(LiveNode::Seek {
            rect: rect(20.0, 100.0, 200.0, 10.0),
            timeline: SeekTimeline {
                position_s: 60.0,
                duration_s: 120.0,
                stamp,
                playing: true,
            },
            ink: Ink::Flow,
        }),
    ];
    let live = LiveValues {
        strips: vec![[0.6, 0.6]],
        traces: vec![TraceSamples(vec![0.2, 0.9, 0.4, 0.7, 0.1])],
        now: stamp,
        ..LiveValues::default()
    };
    frame(nodes, live)
}

/// The hashes of the fill frame under Gece and under Halka (fill), recorded before the punch rule existed.
const FILL_HASH: (u64, u64) = (15_870_111_888_812_873_552, 1_671_919_610_556_625_676);

#[test]
fn fill_style_unchanged() {
    let f = fill_frame();
    let plain = fnv(&render_with(ThemePaint::plain(Palette::default()), &f));
    let halka = fnv(&render_with(paint(FlowStyle::Fill), &f));
    assert_eq!(
        (plain, halka),
        FILL_HASH,
        "fill pixels moved (plain, halka)"
    );
}

#[test]
fn a_flow_style_change_alone_redraws_the_pages() {
    // Same palettes, same frame, same list: only the flow style differs between the renders.
    let line = Node::Stroke {
        points: vec![(20.0, 70.0), (120.0, 70.0)],
        width: 2.0,
        ink: Ink::Flow,
        dashed: false,
    };
    let f = frame(vec![line], LiveValues::default());
    com();
    let text = TextSystem::new().expect("text system");
    let mut off = Offscreen::new(W, H, 1.0, Palette::default(), text).expect("offscreen");
    off.set_theme(paint(FlowStyle::Fill));
    let filled = off.render(&f).expect("render");
    let p = paint(FlowStyle::Fill).open();
    near(
        pixel(&filled, 25, 69),
        bgra(p.flow),
        3,
        "the fill style draws a line",
    );
    off.set_theme(paint(FlowStyle::Punch));
    let holes = off.render(&f).expect("render");
    near(
        pixel(&holes, 25, 69),
        floor(&holes),
        3,
        "between holes after the switch",
    );
    near(
        pixel(&holes, 22, 69),
        bgra(p.ink),
        3,
        "a hole after the switch",
    );
    off.set_theme(paint(FlowStyle::Fill));
    let back = off.render(&f).expect("render");
    near(
        pixel(&back, 25, 69),
        bgra(p.flow),
        3,
        "the line again after switching back",
    );
}

#[test]
fn punch_hollow_station_is_a_ring_and_dashed_is_muted() {
    let station = |x, mark| Node::Station {
        x,
        y: 60.5,
        mark,
        ink: Ink::Flow,
    };
    let stroke = |y, dashed| Node::Stroke {
        points: vec![(20.0, y), (120.0, y)],
        width: 2.0,
        ink: Ink::Flow,
        dashed,
    };
    let nodes = vec![
        station(200.5, StationMark::Hollow),
        station(260.5, StationMark::Filled),
        stroke(100.0, true),
        stroke(120.0, false),
    ];
    let (buf, p) = punched(&frame(nodes, LiveValues::default()));
    assert_ne!(
        bgra(p.muted),
        bgra(p.ink),
        "the test needs muted apart from ink"
    );
    // Ring: the hole around an open 2 DIP centre in the floor colour at that height.
    let t = 60.5 / 140.0;
    let mix = |i: usize| p.floor[i] + (p.floor_high[i] - p.floor[i]) * t;
    let open = bgra([mix(0), mix(1), mix(2), 1.0]);
    near(pixel(&buf, 198, 60), bgra(p.ink), 3, "ring, left side");
    near(pixel(&buf, 202, 60), bgra(p.ink), 3, "ring, right side");
    near(pixel(&buf, 200, 60), open, 3, "hollow centre is open");
    near(
        pixel(&buf, 260, 60),
        bgra(p.ink),
        3,
        "filled centre is punched",
    );
    // Dashed holes are muted, solid ones primary.
    near(pixel(&buf, 22, 99), bgra(p.muted), 3, "dashed hole");
    near(pixel(&buf, 22, 119), bgra(p.ink), 3, "solid hole");
}
