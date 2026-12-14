use super::wire::{decode, encode, publish, read};
use super::*;
use crate::geometry::IslandShape;
use crate::layout::{RectPx, SurfaceLayout};
use crate::pages::idle_pill::rest_shape_for;
use crate::scene::{Scene, Suppression};
use crate::settings::IdleLook;
use crate::shapes;
use crate::situation::Situation;
use crate::theme::colour::Rgb;
use crate::theme::registry::{Picks, Registry, ResolvedTheme, ThemeId};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

fn blank() -> [AtomicU32; WORDS] {
    std::array::from_fn(|_| AtomicU32::new(0))
}

fn full_state() -> IslandState {
    IslandState {
        pid: 4242,
        phase: Phase::Expanded,
        situation: SituationCode::GameExclusive,
        create_time: 0x0123_4567_89AB_CDEF,
        hwnd: 0x0000_0001_FEDC_BA98,
        monitor: 0x0000_0002_0000_0007,
        monitor_rect: [-1920, 0, 0, 1080],
        rest_rect: [-1060, 8, -860, 40],
        theme_id: std::array::from_fn(|i| u8::try_from(i + 1).unwrap()),
        accent_wanted: Rgb([1, 2, 3]),
        flow_collapsed: Rgb([200, 100, 50]),
    }
}

fn display(scale: f64, surface_x: i32) -> Display {
    Display {
        layout: SurfaceLayout {
            surface: RectPx {
                x: surface_x,
                y: 0,
                width: 1000,
                height: 600,
            },
            scale,
        },
        monitor: 7,
        monitor_rect: RectPx {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        },
        hz: 60.0,
        remote: false,
    }
}

fn theme() -> ResolvedTheme {
    let picks = Picks {
        accent: None,
        floor: None,
        windows_accent: None,
    };
    Registry::builtin().resolve(&ThemeId::gece(), picks)
}

fn derive_with(scene: &Scene, situation: &Situation, look: IdleLook, d: &Display) -> IslandState {
    let theme = theme();
    derive(&Facts {
        pid: 1,
        create_time: 2,
        hwnd: 3,
        display: d,
        look,
        scene,
        situation,
        theme: &theme,
    })
}

fn game(exclusive: bool) -> Situation {
    Situation::Game {
        exe: "g.exe".to_owned(),
        exclusive,
    }
}

#[test]
fn encode_decode_round_trips() {
    let s = full_state();
    assert_eq!(decode(&encode(&s)), Some(s));
}

#[test]
fn layout_is_word_zero_and_seq_word_one() {
    let w = encode(&full_state());
    assert_eq!(w[0], 1);
    assert_eq!(w[1], 0);
}

#[test]
fn theme_id_of_32_bytes_round_trips() {
    let id = ThemeId::parse(&"a".repeat(32)).unwrap();
    let bytes = theme_id_bytes(&id);
    assert_eq!(bytes, [b'a'; 32]);
    let s = IslandState {
        theme_id: bytes,
        ..IslandState::default()
    };
    assert_eq!(decode(&encode(&s)).unwrap().theme_id, [b'a'; 32]);
}

#[test]
fn read_refuses_other_layout() {
    let words = blank();
    words[0].store(2, Ordering::Relaxed);
    assert_eq!(read(&words), Read::OtherLayout(2));
}

#[test]
fn read_empty_mapping() {
    assert_eq!(read(&blank()), Read::Empty);
}

#[test]
fn publish_bumps_seq_by_two() {
    let words = blank();
    publish(&words, &full_state());
    assert_eq!(words[1].load(Ordering::Relaxed), 2);
    publish(&words, &full_state());
    assert_eq!(words[1].load(Ordering::Relaxed), 4);
}

#[test]
fn publish_after_odd_seq_makes_it_even() {
    let words = blank();
    words[1].store(5, Ordering::Relaxed);
    publish(&words, &full_state());
    assert_eq!(words[1].load(Ordering::Relaxed), 8);
}

#[test]
fn read_while_odd_is_busy() {
    let words = blank();
    publish(&words, &full_state());
    words[1].store(3, Ordering::Relaxed);
    assert_eq!(read(&words), Read::Busy);
}

#[test]
fn read_returns_the_published_state() {
    let words = blank();
    publish(&words, &full_state());
    assert_eq!(read(&words), Read::State(full_state()));
}

fn counter_state(n: u32) -> IslandState {
    let v = u64::from(n);
    let i = i32::try_from(n).unwrap();
    let b = u8::try_from(n % 256).unwrap();
    IslandState {
        pid: n,
        phase: Phase::from_byte(u8::try_from(n % 4).unwrap()),
        situation: SituationCode::from_byte(u8::try_from(n % 5).unwrap()),
        create_time: v,
        hwnd: v,
        monitor: v,
        monitor_rect: [i; 4],
        rest_rect: [i; 4],
        theme_id: [b; 32],
        accent_wanted: Rgb([b; 3]),
        flow_collapsed: Rgb([b; 3]),
    }
}

fn consistent(state: &IslandState) -> bool {
    *state == counter_state(state.pid)
}

#[test]
fn no_torn_reads_under_race() {
    let words = Arc::new(blank());
    let done = Arc::new(AtomicU32::new(0));
    let readers: Vec<_> = (0..4)
        .map(|_| {
            let (words, done) = (Arc::clone(&words), Arc::clone(&done));
            std::thread::spawn(move || {
                let mut states = 0u32;
                // Keep going until one state was seen, so the test cannot pass without reading.
                while done.load(Ordering::Acquire) == 0 || states == 0 {
                    if let Read::State(s) = read(&words) {
                        assert!(consistent(&s), "torn read: {s:?}");
                        states += 1;
                    }
                }
                states
            })
        })
        .collect();
    for n in 1..=20_000 {
        publish(&words, &counter_state(n));
    }
    done.store(1, Ordering::Release);
    let seen: u32 = readers.into_iter().map(|r| r.join().unwrap()).sum();
    assert!(seen > 0, "no reader saw a state");
    assert_eq!(read(&words), Read::State(counter_state(20_000)));
}

#[test]
fn suppression_beats_game() {
    let scene = Scene {
        expanded: true,
        suppression: Suppression {
            locked: true,
            ..Suppression::default()
        },
        ..Scene::default()
    };
    let s = derive_with(&scene, &game(true), IdleLook::Karot, &display(1.0, 0));
    assert_eq!((s.phase, s.situation), (Phase::Hidden, SituationCode::Away));
}

#[test]
fn presence_away_is_hidden_with_game() {
    let scene = Scene {
        suppression: Suppression {
            away: true,
            ..Suppression::default()
        },
        ..Scene::default()
    };
    let s = derive_with(&scene, &game(false), IdleLook::Karot, &display(1.0, 0));
    assert_eq!((s.phase, s.situation), (Phase::Hidden, SituationCode::Game));
}

#[test]
fn expanded_beats_brief() {
    let scene = Scene {
        expanded: true,
        rest: shapes::BRIEF,
        ..Scene::default()
    };
    let s = derive_with(
        &scene,
        &Situation::Desktop,
        IdleLook::Karot,
        &display(1.0, 0),
    );
    assert_eq!(s.phase, Phase::Expanded);
}

#[test]
fn brief_when_rest_is_brief_ready() {
    let scene = Scene {
        rest: shapes::BRIEF_READY,
        ..Scene::default()
    };
    let s = derive_with(
        &scene,
        &Situation::Desktop,
        IdleLook::Karot,
        &display(1.0, 0),
    );
    assert_eq!(s.phase, Phase::Brief);
}

#[test]
fn hint_is_collapsed() {
    let d = display(1.0, 0);
    let scene = Scene {
        rest: shapes::plain(rest_shape_for(IdleLook::Hidden, true, false, false)),
        ..Scene::default()
    };
    assert_eq!(scene.rest, shapes::REST);
    let s = derive_with(&scene, &Situation::Desktop, IdleLook::Hidden, &d);
    assert_eq!(s.phase, Phase::Collapsed);
    assert_eq!(s.situation, SituationCode::Normal);
    assert_eq!(s.rest_rect, rest_rect_px(&d.layout, shapes::REST_HIDDEN));
}

#[test]
fn other_fullscreen_is_fullscreen() {
    let s = derive_with(
        &Scene::default(),
        &Situation::OtherFullscreen,
        IdleLook::Karot,
        &display(1.0, 0),
    );
    assert_eq!(s.situation, SituationCode::Fullscreen);
}

#[test]
fn hidden_look_rest_is_sliver() {
    let s = derive_with(
        &Scene::default(),
        &Situation::Desktop,
        IdleLook::Hidden,
        &display(1.5, 100),
    );
    let r = s.rest_rect;
    assert_eq!(r[3] - r[1], 5);
    assert_eq!(r[2] - r[0], 300);
}

#[test]
fn rest_ignores_ready_and_brief() {
    let d = display(1.0, 0);
    let scene = Scene {
        rest: shapes::BRIEF_READY,
        ..Scene::default()
    };
    let s = derive_with(&scene, &Situation::Desktop, IdleLook::Karot, &d);
    assert_eq!(s.rest_rect, rest_rect_px(&d.layout, shapes::REST));
}

#[test]
fn rest_rect_uses_surface_origin_and_scale() {
    let d = display(1.0, 100);
    let shape = IslandShape {
        width: 200.0,
        height: 32.0,
        radius: 16.0,
    };
    let r = rest_rect_px(&d.layout, shape);
    assert_eq!(r[2] - r[0], 200);
    assert_eq!(r[3] - r[1], 32);
    assert_eq!(r[0], 100 + (1000 - 200) / 2);
}

#[test]
fn derive_copies_the_identity_fields() {
    let s = derive_with(
        &Scene::default(),
        &Situation::Desktop,
        IdleLook::Karot,
        &display(1.0, 0),
    );
    assert_eq!((s.pid, s.create_time, s.hwnd, s.monitor), (1, 2, 3, 7));
    assert_eq!(s.monitor_rect, [0, 0, 1920, 1080]);
    assert_eq!(&s.theme_id[..4], b"gece");
    assert_eq!(s.theme_id[4], 0);
}

#[test]
fn exit_state_is_away_with_zero_hwnd() {
    let last = full_state();
    let e = exit_state(&last);
    assert_eq!(e.situation, SituationCode::Away);
    assert_eq!(e.hwnd, 0);
    assert_eq!(e.phase, Phase::Hidden);
    assert_eq!(e.rest_rect, last.rest_rect);
    assert_eq!(e.pid, last.pid);
}

#[test]
fn names_follow_the_contract() {
    assert_eq!(mapping_name("S-1-5"), "Local\\Plith.Island.S-1-5");
    assert_eq!(event_name("S-1-5"), "Local\\Plith.Island.S-1-5.Changed");
    assert_eq!(
        probe_mapping_name("S-1-5"),
        "Local\\Plith.Island.S-1-5.Probe"
    );
    assert_eq!(
        probe_event_name("S-1-5"),
        "Local\\Plith.Island.S-1-5.Probe.Changed"
    );
    assert_eq!(BYTES, WORDS * 4);
}

#[test]
fn unknown_bytes_decode_to_defaults() {
    let mut w = encode(&full_state());
    w[3] = 0xEE | (0xEF << 8);
    let s = decode(&w).unwrap();
    assert_eq!(
        (s.phase, s.situation),
        (Phase::Collapsed, SituationCode::Normal)
    );
}
