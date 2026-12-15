use super::*;
use crate::settings::change::{Effects, SettingChange, apply_change};
use crate::settings::{Settings, parse, serialize};

#[test]
fn defaults_are_primary_and_today_timings() {
    let (s, problems) = parse("");
    assert!(problems.is_empty());
    assert_eq!(s.display, DisplayPrefs::default());
    assert_eq!(s.display.collapse.ms(), 400);
    assert!((s.display.collapse.secs() - 0.4).abs() < 1e-9);
    assert_eq!(s.display.osd_hold.ms(), 1500);
    assert!(s.display.monitor_path.is_empty());
}

#[test]
fn delays_round_trip_through_the_file() {
    let s = Settings {
        display: DisplayPrefs {
            monitor_path: r"\\?\DISPLAY#GSM5B09#5&2e3c#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}"
                .to_owned(),
            monitor_name: "LG ULTRAGEAR".to_owned(),
            collapse: CollapseDelay::S5,
            rest: RestDelay::Ms700,
            osd_hold: OsdHold::S3,
            brief_media: false,
        },
        ..Settings::default()
    };
    let text = serialize(&s);
    assert!(text.contains("display.collapse_ms=5000\n"), "{text}");
    assert!(text.contains("display.osd_hold_ms=3000\n"), "{text}");
    assert!(text.contains("display.rest_ms=700\n"), "{text}");
    let (back, problems) = parse(&text);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(back.display, s.display);
}

#[test]
fn defaults_write_every_key() {
    let text = serialize(&Settings::default());
    for line in [
        "display.monitor=\n",
        "display.monitor_name=\n",
        "display.collapse_ms=400\n",
        "display.osd_hold_ms=1500\n",
        "display.brief_media=on\n",
    ] {
        assert!(text.contains(line), "missing {line:?} in {text}");
    }
}

#[test]
fn off_list_values_snap_on_read() {
    let (s, problems) = parse("display.collapse_ms=700\ndisplay.osd_hold_ms=2400\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(s.display.collapse, CollapseDelay::S1);
    assert_eq!(s.display.osd_hold, OsdHold::S3);
    assert_eq!(CollapseDelay::nearest(450), CollapseDelay::Ms400);
    assert_eq!(CollapseDelay::nearest(-5), CollapseDelay::Ms400);
    assert_eq!(CollapseDelay::nearest(3500), CollapseDelay::S5);
    assert_eq!(OsdHold::nearest(99_999), OsdHold::S5);
    assert_eq!(OsdHold::nearest(2250), OsdHold::S3);
    assert_eq!(
        serialize(&s).matches("display.collapse_ms=1000\n").count(),
        1
    );
}

#[test]
fn a_word_in_a_delay_is_a_problem_and_keeps_the_default() {
    let (s, problems) = parse("display.collapse_ms=slow\n");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(s.display.collapse, CollapseDelay::Ms400);
}

#[test]
fn a_gone_monitor_keeps_its_path_through_a_round_trip() {
    let (s, _) = parse("display.monitor=\\\\?\\DISPLAY#X\ndisplay.monitor_name=DELL\n");
    assert_eq!(s.display.monitor_path, r"\\?\DISPLAY#X");
    let (back, _) = parse(&serialize(&s));
    assert_eq!(back.display.monitor_path, r"\\?\DISPLAY#X");
    assert_eq!(back.display.monitor_name, "DELL");
}

#[test]
fn each_change_reports_its_effect() {
    let mut s = Settings::default();
    let monitor = SettingChange::Monitor {
        path: "p".to_owned(),
        name: "n".to_owned(),
    };
    let effects = apply_change(&mut s, monitor.clone());
    assert_eq!(
        effects,
        Effects {
            display: true,
            osd_prefs: true,
            ..Effects::default()
        }
    );
    assert_eq!(apply_change(&mut s, monitor), Effects::default());
    let effects = apply_change(&mut s, SettingChange::Collapse(CollapseDelay::S2));
    assert_eq!(
        effects,
        Effects {
            collapse: true,
            ..Effects::default()
        }
    );
    let effects = apply_change(&mut s, SettingChange::OsdHold(OsdHold::S5));
    assert_eq!(
        effects,
        Effects {
            osd_prefs: true,
            ..Effects::default()
        }
    );
    assert_eq!(s.display.collapse, CollapseDelay::S2);
    assert_eq!(s.display.osd_hold, OsdHold::S5);
}

#[test]
fn brief_media_parses_on_off_and_rejects_others() {
    let mut d = DisplayPrefs::default();
    assert!(d.brief_media, "on by default");
    assert_eq!(apply(&mut d, "display.brief_media", "off"), Some(true));
    assert!(!d.brief_media);
    assert_eq!(apply(&mut d, "display.brief_media", "maybe"), Some(false));
    assert!(!d.brief_media, "a bad value keeps what was there");
    assert_eq!(apply(&mut d, "display.brief_media", "on"), Some(true));
    assert!(d.brief_media);
    assert!(lines(&DisplayPrefs::default()).ends_with("display.brief_media=on\n"));
    let (s, problems) = parse("display.brief_media=maybe\n");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(s.display.brief_media);
}

#[test]
fn brief_media_change_sets_the_pref_and_its_effect() {
    let mut s = Settings::default();
    let effects = apply_change(&mut s, SettingChange::BriefMedia(false));
    assert_eq!(
        effects,
        Effects {
            brief: true,
            ..Effects::default()
        }
    );
    assert!(!s.display.brief_media);
    assert_eq!(
        apply_change(&mut s, SettingChange::BriefMedia(false)),
        Effects::default()
    );
}

#[test]
fn rest_delay_defaults_to_200() {
    assert_eq!(DisplayPrefs::default().rest.ms(), 200);
    assert_eq!(RestDelay::default(), RestDelay::Ms200);
}

#[test]
fn a_file_without_rest_ms_reads_200_and_writes_it_back() {
    let (s, problems) = parse("display.collapse_ms=1000\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(s.display.rest, RestDelay::Ms200);
    assert!(serialize(&s).contains("display.rest_ms=200\n"));
}

#[test]
fn rest_delay_snaps_to_the_nearest_step() {
    assert_eq!(RestDelay::nearest(150), RestDelay::Ms200);
    assert_eq!(RestDelay::nearest(0), RestDelay::Ms100);
    assert_eq!(RestDelay::nearest(-40), RestDelay::Ms100);
    assert_eq!(RestDelay::nearest(550), RestDelay::Ms700);
    assert_eq!(RestDelay::nearest(99_999), RestDelay::Ms700);
    for step in RestDelay::ALL {
        assert_eq!(RestDelay::nearest(i64::from(step.ms())), step);
    }
    let ms: Vec<u32> = RestDelay::ALL.iter().map(|r| r.ms()).collect();
    assert_eq!(ms, [100, 200, 400, 700]);
}

#[test]
fn rest_ms_line_round_trips() {
    let mut d = DisplayPrefs::default();
    assert_eq!(apply(&mut d, "display.rest_ms", "400"), Some(true));
    assert_eq!(d.rest, RestDelay::Ms400);
    assert_eq!(apply(&mut d, "display.rest_ms", "x"), Some(false));
    assert_eq!(d.rest, RestDelay::Ms400, "a bad value keeps what was there");
    assert!(lines(&d).contains("display.rest_ms=400\n"));
}

#[test]
fn rest_change_sets_and_flags() {
    let mut s = Settings::default();
    let effects = apply_change(&mut s, SettingChange::Rest(RestDelay::Ms700));
    assert_eq!(
        effects,
        Effects {
            rest: true,
            ..Effects::default()
        }
    );
    assert_eq!(s.display.rest, RestDelay::Ms700);
    assert_eq!(
        apply_change(&mut s, SettingChange::Rest(RestDelay::Ms700)),
        Effects::default()
    );
}
