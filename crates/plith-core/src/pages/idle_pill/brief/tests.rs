#![allow(clippy::float_cmp)]

use super::*;
use crate::draw::{DisplayList, Ink, Node, Rect};
use crate::lang::{Lang, Text, text};
use crate::osd::{OsdLevel, OsdMeter};
use crate::pages::idle_pill::{IdleFacts, idle_pill};
use crate::pages::pill::{PillFacts, PillState};
use crate::settings::IdleLook;
use crate::shapes;

/// The side inset of the brief, the real content edge.
const INSET: f64 = 16.0;

fn level(percent: u8, muted: bool) -> Brief {
    Brief::Level(OsdLevel {
        meter: OsdMeter::Volume,
        percent,
        muted,
        slim: false,
        label: "G733 KULAKLIK".into(),
        muted_word: "SESSİZ".into(),
    })
}

fn track(title: &str, artist: &str) -> Brief {
    Brief::Track {
        title: title.into(),
        artist: artist.into(),
    }
}

fn texts(list: &DisplayList) -> Vec<(Rect, String)> {
    list.nodes
        .iter()
        .filter_map(|n| match n {
            Node::Text { rect, text, .. } => Some((*rect, text.to_string())),
            _ => None,
        })
        .collect()
}

fn strings(list: &DisplayList) -> Vec<String> {
    texts(list).into_iter().map(|t| t.1).collect()
}

fn idle_facts(brief: Option<Brief>) -> IdleFacts {
    IdleFacts {
        time: "14:05".into(),
        turn: None,
        now_sky: None,
        playing: None,
        seal: PillFacts {
            output: "G733".into(),
            value: Some(62),
            state: PillState::Live,
        },
        sound: None,
        lang: Lang::Tr,
        scroll_start: None,
        hint: None,
        brief,
    }
}

#[test]
fn level_brief_size_and_text() {
    let list = brief_pill(&level(35, false), Lang::Tr);
    assert_eq!(list.size, (shapes::BRIEF.width, shapes::BRIEF.height));
    let all = strings(&list);
    assert!(all.contains(&"G733 KULAKLIK".to_string()));
    assert!(all.contains(&"35".to_string()));
}

#[test]
fn muted_brief_shows_the_word() {
    let all = strings(&brief_pill(&level(35, true), Lang::Tr));
    assert!(all.contains(&"SESSİZ".to_string()));
    assert!(!all.contains(&"35".to_string()));
}

#[test]
fn level_bar_fill_follows_the_percent() {
    let fills = |p| -> Vec<f64> {
        brief_pill(&level(p, false), Lang::Tr)
            .nodes
            .iter()
            .filter_map(|n| match n {
                Node::Fill {
                    rect,
                    ink: Ink::Flow,
                    ..
                } => Some(rect.w),
                _ => None,
            })
            .collect()
    };
    assert_eq!(fills(0), vec![0.0]);
    let (half, full) = (fills(50)[0], fills(100)[0]);
    assert!((half * 2.0 - full).abs() < 1e-9);
}

#[test]
fn track_brief_holds_title_and_artist() {
    let all = strings(&brief_pill(&track("Teardrop", "Massive Attack"), Lang::Tr));
    assert!(all.contains(&"Teardrop".to_string()));
    assert!(all.iter().any(|s| s.contains("MASSİVE ATTACK")));
}

#[test]
fn track_brief_without_artist_has_no_separator() {
    let all = strings(&brief_pill(&track("Teardrop", ""), Lang::Tr));
    assert_eq!(all, vec!["Teardrop".to_string()]);
}

#[test]
fn output_brief_holds_label_and_name() {
    let brief = Brief::Output {
        name: "Voicemeeter Input".into(),
    };
    let all = strings(&brief_pill(&brief, Lang::En));
    assert!(all.contains(&text(Text::DefaultOutput, Lang::En).to_string()));
    assert!(all.contains(&"Voicemeeter Input".to_string()));
}

#[test]
fn long_title_fits() {
    let long = "A".repeat(200);
    let mut long_label = level(35, false);
    if let Brief::Level(l) = &mut long_label {
        l.label.clone_from(&long);
    }
    let briefs = [
        track(&long, "Frank Sinatra"),
        track("Short", &long),
        long_label,
        Brief::Output { name: long },
    ];
    let edge = shapes::BRIEF.width - INSET;
    for brief in &briefs {
        for lang in [Lang::Tr, Lang::En, Lang::De] {
            let list = brief_pill(brief, lang);
            assert!(!texts(&list).is_empty());
            for (r, s) in texts(&list) {
                assert!(r.x >= INSET && r.w > 0.0, "{s}");
                assert!(r.x + r.w <= edge + 1e-9, "{s} ends at {}", r.x + r.w);
            }
        }
    }
}

#[test]
fn long_level_label_stays_in_its_slot() {
    let mut brief = level(35, false);
    if let Brief::Level(l) = &mut brief {
        l.label = "A".repeat(200);
    }
    let list = brief_pill(&brief, Lang::Tr);
    let label = texts(&list)
        .into_iter()
        .find(|t| t.1.starts_with('A'))
        .unwrap();
    assert_eq!((label.0.x, label.0.w), (36.0, 96.0));
}

#[test]
fn track_artist_is_uppercased_for_the_language() {
    let all = strings(&brief_pill(&track("Song", "izle"), Lang::Tr));
    assert!(all.iter().any(|s| s.ends_with("İZLE")));
}

#[test]
fn empty_title_shows_just_the_artist() {
    let all = strings(&brief_pill(&track("", "Massive Attack"), Lang::Tr));
    assert_eq!(all, vec!["MASSİVE ATTACK".to_string()]);
    assert!(strings(&brief_pill(&track("", ""), Lang::Tr)).is_empty());
}

#[test]
fn level_value_is_clamped_like_the_bar() {
    let all = strings(&brief_pill(&level(250, false), Lang::Tr));
    assert!(all.contains(&"100".to_string()));
}

#[test]
fn idle_pill_prefers_brief_over_look() {
    let facts = idle_facts(Some(level(35, false)));
    for look in [
        IdleLook::Karot,
        IdleLook::Clock,
        IdleLook::Playing,
        IdleLook::Seal,
        IdleLook::Plain,
        IdleLook::Hidden,
    ] {
        let list = idle_pill(look, &facts);
        assert_eq!(list.size, (shapes::BRIEF.width, shapes::BRIEF.height));
        assert!(strings(&list).contains(&"35".to_string()), "{look:?}");
    }
}

#[test]
fn hidden_draws_the_brief() {
    let facts = idle_facts(Some(level(35, false)));
    let list = idle_pill(IdleLook::Hidden, &facts);
    assert_eq!(list, brief_pill(&level(35, false), facts.lang));
    assert_eq!(list.size, (shapes::BRIEF.width, shapes::BRIEF.height));
    assert!(!list.nodes.is_empty());
}

#[test]
fn hint_wins_over_brief() {
    let mut facts = idle_facts(Some(level(35, false)));
    facts.hint = Some("HINT".into());
    let list = idle_pill(IdleLook::Karot, &facts);
    assert_eq!(list.size, (shapes::REST.width, shapes::REST.height));
    assert_eq!(strings(&list), vec!["HINT".to_string()]);
}

fn paused(left_s: u64) -> Brief {
    Brief::Paused(Some(crate::situation::film::FilmTime {
        left_s,
        length_s: 5400,
    }))
}

/// The fills on the bar's line: the track first, then what was seen.
fn bars(list: &DisplayList) -> Vec<Rect> {
    let y = (shapes::BRIEF.height - 4.0) / 2.0;
    list.nodes
        .iter()
        .filter_map(|n| match n {
            Node::Fill { rect, .. } if rect.y == y => Some(*rect),
            _ => None,
        })
        .collect()
}

#[test]
fn a_pause_names_the_time_left_and_the_share_seen() {
    let list = brief_pill(&paused(2700), Lang::Tr);
    assert_eq!(strings(&list), vec!["45:00 KALDI".to_string()]);
    let bars = bars(&list);
    assert_eq!(bars.len(), 2);
    assert!((bars[1].w - bars[0].w / 2.0).abs() < 1e-9, "half seen");
    assert!(bars[0].x + bars[0].w <= shapes::BRIEF.width - INSET + 1e-9);
}

#[test]
fn a_pause_without_a_time_says_paused() {
    let list = brief_pill(&Brief::Paused(None), Lang::Tr);
    assert_eq!(
        strings(&list),
        vec![text(Text::Paused, Lang::Tr).to_string()]
    );
    assert!(bars(&list).is_empty());
}

#[test]
fn every_language_keeps_a_bar_beside_the_longest_time() {
    for lang in Lang::ALL {
        let list = brief_pill(&paused(9 * 3600 + 59 * 60 + 59), lang);
        let bars = bars(&list);
        assert!(bars[0].w >= 100.0, "{lang:?}: bar {}", bars[0].w);
    }
}

#[test]
fn the_hidden_look_draws_a_pause() {
    let facts = idle_facts(Some(paused(2700)));
    let list = idle_pill(IdleLook::Hidden, &facts);
    assert_eq!(list, brief_pill(&paused(2700), Lang::Tr));
}
