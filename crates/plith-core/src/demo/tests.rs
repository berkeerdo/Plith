use super::*;
use crate::shapes::PAGES;
use crate::situation::Quns;

#[test]
fn builtins_parse_and_page_indices_are_in_range() {
    for name in ["basic", "interrupt"] {
        let script = DemoScript::builtin(name).expect("builtin exists");
        assert_eq!(script.repeat, 3, "{name}");
        assert!(!script.steps.is_empty(), "{name}");
        for step in &script.steps {
            if let DemoStep::Page(page) = step {
                assert!(*page < PAGES.len(), "{name}");
            }
        }
    }
    assert_eq!(DemoScript::builtin("nope"), None);
}

#[test]
fn basic_matches_the_pinned_script() {
    let script = DemoScript::builtin("basic").unwrap();
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Expand,
            DemoStep::Wait(1500),
            DemoStep::Page(1),
            DemoStep::Wait(1200),
            DemoStep::Page(2),
            DemoStep::Wait(1200),
            DemoStep::Page(0),
            DemoStep::Wait(1200),
            DemoStep::Collapse,
            DemoStep::Wait(1500),
        ]
    );
}

#[test]
fn parse_trims_whitespace_and_ignores_empty_steps() {
    let script = DemoScript::parse(" expand ;; wait  5 ; collapse ; ").unwrap();
    assert_eq!(
        script.steps,
        vec![DemoStep::Expand, DemoStep::Wait(5), DemoStep::Collapse]
    );
    assert_eq!(script.repeat, 1);
}

#[test]
fn repeat_must_be_last_and_page_index_must_exist() {
    assert!(matches!(
        DemoScript::parse("repeat 2; expand"),
        Err(DemoError::RepeatNotLast(_))
    ));
    assert!(matches!(
        DemoScript::parse("page 6"),
        Err(DemoError::PageOutOfRange(_))
    ));
    assert!(DemoScript::parse("page 3").is_ok());
}

#[test]
fn repeat_must_be_at_least_one_and_numbers_must_parse() {
    assert!(matches!(
        DemoScript::parse("expand; repeat 0"),
        Err(DemoError::BadNumber(_))
    ));
    assert!(matches!(
        DemoScript::parse("wait soon"),
        Err(DemoError::BadNumber(_))
    ));
    assert!(matches!(
        DemoScript::parse("wait"),
        Err(DemoError::BadNumber(_))
    ));
}

#[test]
fn unknown_steps_carry_their_text() {
    let error = DemoScript::parse("expand; dance").unwrap_err();
    assert_eq!(error, DemoError::UnknownStep("dance".to_string()));
    assert!(error.to_string().contains("dance"));
}

#[test]
fn pages_demo_parses() {
    let script = DemoScript::builtin("pages").expect("builtin exists");
    assert_eq!(script.repeat, 3);
    // Every pass starts from the launched content, so each pass measures the same swaps.
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Content(0),
            DemoStep::Expand,
            DemoStep::Wait(1500),
            DemoStep::Page(1),
            DemoStep::Wait(1200),
            DemoStep::Page(2),
            DemoStep::Wait(1200),
            DemoStep::Page(3),
            DemoStep::Wait(1200),
            DemoStep::Page(0),
            DemoStep::Wait(600),
            DemoStep::Content(1),
            DemoStep::Wait(900),
            DemoStep::Page(1),
            DemoStep::Wait(200),
            DemoStep::Content(2),
            DemoStep::Wait(1300),
            DemoStep::Collapse,
            DemoStep::Wait(1500),
        ]
    );
}

#[test]
fn content_step_parses_zero_to_three() {
    for n in 0..=3_u8 {
        let script = DemoScript::parse(&format!("content {n}")).unwrap();
        assert_eq!(script.steps, vec![DemoStep::Content(n)]);
    }
}

#[test]
fn content_step_out_of_range_rejected() {
    assert!(matches!(
        DemoScript::parse("content 4"),
        Err(DemoError::BadNumber(_))
    ));
    assert!(matches!(
        DemoScript::parse("content 300"),
        Err(DemoError::BadNumber(_))
    ));
    assert!(matches!(
        DemoScript::parse("content"),
        Err(DemoError::BadNumber(_))
    ));
    assert!(matches!(
        DemoScript::parse("content x"),
        Err(DemoError::BadNumber(_))
    ));
}

#[test]
fn leave_is_a_step_like_the_pointer_leaving() {
    let script = DemoScript::parse("expand; leave; wait 500").unwrap();
    assert_eq!(
        script.steps,
        vec![DemoStep::Expand, DemoStep::Leave, DemoStep::Wait(500)]
    );
    assert!(DemoScript::parse("leave 3").is_err());
}

#[test]
fn delay_sets_the_collapse_delay_for_the_run() {
    let script = DemoScript::parse("delay 2000; expand; leave; wait 2500").unwrap();
    assert_eq!(script.steps[0], DemoStep::Delay(2000));
    assert!(DemoScript::parse("delay").is_err());
    assert!(DemoScript::parse("delay soon").is_err());
}

#[test]
fn parse_fullscreen_foreground_quns() {
    let script = DemoScript::parse(
        "fullscreen on; fullscreen off; foreground Demo.exe; foreground none; quns clear; quns d3d; quns busy; summon",
    )
    .unwrap();
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Fullscreen(true),
            DemoStep::Fullscreen(false),
            DemoStep::Foreground(Some("demo.exe".to_string())),
            DemoStep::Foreground(None),
            DemoStep::Quns(Quns::Clear),
            DemoStep::Quns(Quns::D3dFullscreen),
            DemoStep::Quns(Quns::Busy),
            DemoStep::Summon,
        ]
    );
}

#[test]
fn game_steps_reject_bad_arguments() {
    for bad in [
        "fullscreen",
        "fullscreen maybe",
        "fullscreen on off",
        "foreground",
        "foreground a.exe b.exe",
        "quns",
        "quns loud",
        "summon now",
    ] {
        assert!(DemoScript::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn builtin_game_parses() {
    let script = DemoScript::builtin("game").expect("builtin exists");
    assert_eq!(script.repeat, 3);
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Foreground(Some("demo.exe".to_string())),
            DemoStep::Fullscreen(true),
            DemoStep::Wait(4000),
            DemoStep::Summon,
            DemoStep::Wait(1500),
            DemoStep::Collapse,
            DemoStep::Wait(1500),
            DemoStep::Fullscreen(false),
            DemoStep::Foreground(None),
        ]
    );
}

#[test]
fn parse_volume() {
    let script = DemoScript::parse("volume 30; volume 0; volume 100").expect("parses");
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Volume(30),
            DemoStep::Volume(0),
            DemoStep::Volume(100)
        ]
    );
    for bad in [
        "volume 101",
        "volume",
        "volume x",
        "volume 30 40",
        "volume -1",
    ] {
        assert!(DemoScript::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn builtin_brief_parses() {
    let script = DemoScript::builtin("brief").expect("builtin exists");
    assert_eq!(script.repeat, 1);
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Wait(1500),
            DemoStep::Volume(30),
            DemoStep::Wait(2500),
            DemoStep::Volume(32),
            DemoStep::Wait(80),
            DemoStep::Volume(34),
            DemoStep::Wait(80),
            DemoStep::Volume(36),
            DemoStep::Wait(80),
            DemoStep::Volume(38),
            // 400 ms into the shrink: the brief must come back (ADR 0031).
            DemoStep::Wait(1900),
            DemoStep::Volume(36),
            DemoStep::Wait(2500),
            DemoStep::Content(1),
            DemoStep::Wait(2500),
        ]
    );
}

#[test]
fn rest_words_parse() {
    let script = DemoScript::parse("rest on; rest off").unwrap();
    assert_eq!(
        script.steps,
        vec![DemoStep::Rest(true), DemoStep::Rest(false)]
    );
}

#[test]
fn rest_needs_on_or_off() {
    for bad in ["rest", "rest maybe", "rest on off", "rest 1"] {
        assert!(DemoScript::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn builtin_gate_parses() {
    let script = DemoScript::builtin("gate").expect("builtin exists");
    assert_eq!(script.repeat, 1);
    let rests: Vec<bool> = script
        .steps
        .iter()
        .filter_map(|step| match step {
            DemoStep::Rest(on) => Some(*on),
            _ => None,
        })
        .collect();
    assert_eq!(
        rests,
        vec![true, false, true, false, true, false, true, true, false]
    );
    assert_eq!(script.steps.first(), Some(&DemoStep::Wait(1500)));
    assert_eq!(script.steps.last(), Some(&DemoStep::Wait(1500)));
    assert!(script.steps.contains(&DemoStep::Volume(30)));
}

#[test]
fn restdelay_step_parses() {
    let script = DemoScript::parse("restdelay 400; rest on").unwrap();
    assert_eq!(
        script.steps,
        vec![DemoStep::RestDelay(400), DemoStep::Rest(true)]
    );
    assert!(DemoScript::parse("restdelay").is_err());
    assert!(DemoScript::parse("restdelay x").is_err());
}

#[test]
fn film_steps_parse() {
    let script = DemoScript::parse("film play; film pause; film off").unwrap();
    assert_eq!(
        script.steps,
        vec![
            DemoStep::Film(FilmStep::Play),
            DemoStep::Film(FilmStep::Pause),
            DemoStep::Film(FilmStep::Off),
        ]
    );
    for bad in ["film", "film stop", "film play now"] {
        assert!(DemoScript::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn builtin_film_parses_and_closes_its_film() {
    let script = DemoScript::builtin("film").expect("builtin exists");
    let last = script
        .steps
        .iter()
        .rev()
        .find(|step| matches!(step, DemoStep::Film(_)));
    assert_eq!(last, Some(&DemoStep::Film(FilmStep::Off)));
}
