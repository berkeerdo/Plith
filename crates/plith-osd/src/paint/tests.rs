use super::form::{FULL, SLIM};
use super::*;
use plith_core::lang::{Lang, Text};

fn frame(level: f32, muted: bool) -> OsdFrame {
    OsdFrame {
        opacity: 1.0,
        level,
        meter: Meter::Volume,
        muted,
        slim: false,
        label: String::from("Speakers"),
        muted_word: String::from("STUMM"),
    }
}

#[test]
fn a_repeated_text_failure_is_noted_once() {
    let mut notes = Vec::new();
    let mut latch = false;
    for _ in 0..5 {
        note_once(&mut notes, &mut latch, "paint: text skipped: boom");
    }
    assert_eq!(notes, ["paint: text skipped: boom"]);
    assert!(latch);
}

#[test]
fn value_is_a_whole_percent_or_the_mute_word() {
    assert_eq!(value_text(&frame(0.424, false)), "42");
    assert_eq!(value_text(&frame(1.0, false)), "100");
    assert_eq!(value_text(&frame(0.0, false)), "0");
    assert_eq!(value_text(&frame(0.5, true)), "STUMM");
}

#[test]
fn ticks_span_the_ruler_every_ten_percent() {
    assert!((FULL.tick_x(0) - FULL.ruler.0).abs() < f32::EPSILON);
    assert!((FULL.tick_x(10) - FULL.ruler.1).abs() < 1e-4);
    assert!((FULL.tick_x(5) - FULL.fill_right(0.5)).abs() < 1e-4);
}

#[test]
fn fill_is_clamped_to_the_ruler() {
    assert!((FULL.fill_right(-1.0) - FULL.ruler.0).abs() < f32::EPSILON);
    assert!((FULL.fill_right(2.0) - FULL.ruler.1).abs() < 1e-4);
}

#[test]
fn slots_do_not_overlap() {
    let (label, label_w) = FULL.label.expect("the full form names the device");
    assert!(FULL.left < label && label + label_w < FULL.ruler.0);
    for form in [FULL, SLIM] {
        assert!(form.left < form.ruler.0 && form.ruler.1 < form.value.0);
        assert!(form.value.0 + form.value.1 <= form.left + form.width);
    }
}

#[test]
fn the_slim_form_is_centred_at_the_top_of_the_window() {
    assert!((SLIM.width - 200.0).abs() < 1e-6 && (SLIM.height - 22.0).abs() < 1e-6);
    assert!((SLIM.left + SLIM.width / 2.0 - WIDTH / 2.0).abs() < 1e-6);
    assert!(SLIM.height < HEIGHT && SLIM.label.is_none());
}

#[test]
fn snap_lands_on_device_pixels() {
    for scale in [1.0_f32, 1.25, 1.5] {
        for dip in [0.0_f32, 19.5, 20.0, 20.4, 92.0, 236.0] {
            let px = snap(dip, scale) * scale;
            assert!((px - px.round()).abs() < 1e-4, "{dip} at {scale}: {px}");
            assert!((snap(dip, scale) - dip).abs() <= 0.5 / scale + 1e-4);
        }
    }
    assert!((snap(19.5, 1.0) - 20.0).abs() < 1e-6);
    assert!((snap(19.5, 1.25) - 19.2).abs() < 1e-4);
    assert!((snap(19.5, 1.5) - 19.333_334).abs() < 1e-4);
}

#[test]
fn snapped_span_is_at_least_one_device_pixel() {
    for scale in [1.0_f32, 1.25, 1.5] {
        let (a, b) = snap_span(19.5, 1.0, scale);
        let px = (b - a) * scale;
        assert!(px >= 1.0 - 1e-4, "1 DIP at {scale} is {px} px");
        assert!((px - px.round()).abs() < 1e-4);
        let (a, b) = snap_span(20.0, 0.1, scale);
        assert!(
            ((b - a) * scale - 1.0).abs() < 1e-4,
            "a hairline keeps one pixel"
        );
    }
}

#[test]
fn value_text_draws_the_sent_word() {
    let mut muted = frame(0.5, true);
    assert_eq!(value_text(&muted), "STUMM");
    "SESSİZ".clone_into(&mut muted.muted_word);
    assert_eq!(value_text(&muted), "SESSİZ");
    let unmuted = frame(0.5, false);
    assert_eq!(
        value_text(&unmuted),
        "50",
        "the word shows only while muted"
    );
}

#[test]
fn the_value_slot_is_the_width_the_fit_test_budgets() {
    // `plith_core::lang::fit` budgets every OSD word against this width; keep them equal.
    let slot = f64::from(FULL.value.1);
    assert!(
        (slot - plith_core::lang::fit::OSD_VALUE_W).abs() < 1e-9,
        "{slot}"
    );
}

#[test]
fn device_labels_upper_case_with_invariant_rules() {
    let mut text = TextSystem::new().expect("text system");
    let mut shown = |name: &str| {
        text.display_text(name, TextStyle::Label, 68.0, Trim::End)
            .expect("display text")
    };
    assert_eq!(shown("Display"), "DISPLAY");
    assert_eq!(shown("Speakers (Realtek)"), "SPEAKERS (REALTEK)");
    assert_eq!(shown("Mikrofon"), "MIKROFON", "no dotted capital I");
    assert_eq!(shown("Kulaklık şğüöç"), "KULAKLIK ŞĞÜÖÇ");
}

#[test]
fn both_forms_fit_100_and_every_muted_word() {
    let mut text = TextSystem::new().expect("text system");
    let slot = FULL.value.1.min(SLIM.value.1);
    let mut shown_words: Vec<&str> = Lang::ALL
        .iter()
        .map(|lang| plith_core::lang::text(Text::Muted, *lang))
        .collect();
    shown_words.push("100");
    for shown in shown_words {
        let width = text
            .measure(shown, TextStyle::Value, f32::INFINITY, Trim::Middle)
            .expect("measure");
        eprintln!("measured {shown}: {width} DIP of {slot}");
        assert!(width <= slot, "{shown} is {width} DIP, slot is {slot}");
    }
}

#[test]
fn text_is_centred_in_the_osd_height() {
    assert!((FULL.centred_top(10.0) - 15.0).abs() < 1e-6);
    assert!((SLIM.centred_top(10.0) - 6.0).abs() < 1e-6);
    assert!(FULL.centred_top(HEIGHT).abs() < 1e-6);
}

const SCALES: [f32; 3] = [1.0, 1.25, 1.5];

fn px(dip: f32, scale: f32) -> f32 {
    dip * scale
}

#[test]
fn every_tick_has_the_same_device_pixel_width() {
    for scale in SCALES {
        let want = scale.round().max(1.0);
        for i in 0..=10 {
            let (left, right) = FULL.tick_span(i, scale);
            let width = px(right - left, scale);
            assert!(
                (width - want).abs() < 1e-3,
                "tick {i} at {scale}: {width} px"
            );
            let edge = px(left, scale);
            assert!(
                (edge - edge.round()).abs() < 1e-3,
                "tick {i} at {scale} off-pixel"
            );
            assert!((f32::midpoint(left, right) - FULL.tick_x(i)).abs() <= 0.5 / scale + 1e-3);
        }
    }
}

#[test]
fn the_fill_is_twice_the_track_in_device_pixels() {
    for scale in SCALES {
        let t = scale.round().max(1.0);
        let ((track_top, track_bottom), (fill_top, fill_bottom)) = FULL.ruler_rows(scale);
        let track = px(track_bottom - track_top, scale);
        let fill = px(fill_bottom - fill_top, scale);
        assert!((track - t).abs() < 1e-3, "track at {scale}: {track} px");
        assert!((fill - 2.0 * t).abs() < 1e-3, "fill at {scale}: {fill} px");
        for edge in [track_top, track_bottom, fill_top, fill_bottom] {
            let p = px(edge, scale);
            assert!((p - p.round()).abs() < 1e-3, "edge {edge} at {scale}");
        }
    }
}
