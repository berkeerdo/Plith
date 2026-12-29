use super::*;
use crate::lang::upper;

#[test]
fn every_sheet_text_in_every_language() {
    for lang in Lang::ALL {
        for t in SheetText::ALL {
            assert!(
                !sheet_text(t, lang).trim().is_empty(),
                "{lang:?} {t:?} is empty"
            );
        }
    }
}

#[test]
fn turkish_copy_exact() {
    let tr = |t| sheet_text(t, Lang::Tr);
    assert_eq!(tr(SheetText::WindowTitle), "Plith \u{b7} Ayarlar");
    assert_eq!(tr(SheetText::SectionAbout), "Hakk\u{131}nda");
    assert_eq!(
        tr(SheetText::SubWeather),
        "A\u{e7}\u{131}kken konum Open-Meteo'ya gider"
    );
    assert_eq!(tr(SheetText::WordHours3), "\u{b1}3 SA");
    assert_eq!(
        tr(SheetText::SaveError),
        "Ayarlar kaydedilemedi, bu oturumda ge\u{e7}erli."
    );
    assert_eq!(tr(SheetText::WordAllSettings), "T\u{dc}M AYARLAR");
}

#[test]
fn turkish_display_and_timing_copy_exact() {
    let tr = |t| sheet_text(t, Lang::Tr);
    assert_eq!(tr(SheetText::RowDisplay), "Ekran");
    assert_eq!(tr(SheetText::SubDisplay), "Ada ve OSD bu ekranda");
    assert_eq!(tr(SheetText::WordPrimaryDisplay), "Birincil ekran");
    assert_eq!(tr(SheetText::WordDisplayN), "Ekran");
    assert_eq!(tr(SheetText::RowCollapse), "Kapanma");
    assert_eq!(
        tr(SheetText::SubCollapse),
        "\u{130}mle\u{e7} ayr\u{131}l\u{131}nca bekleme"
    );
    assert_eq!(tr(SheetText::RowOsdHold), "Ekranda kalma");
    assert_eq!(tr(SheetText::SubOsdHold), "De\u{11f}i\u{15f}iklikten sonra");
    assert_eq!(tr(SheetText::UnitSeconds), "SN");
    assert_eq!(
        tr(SheetText::RowBriefMedia),
        "Par\u{e7}a ve \u{e7}\u{131}k\u{131}\u{15f}"
    );
    assert_eq!(
        tr(SheetText::SubBriefMedia),
        "De\u{11f}i\u{15f}ince adada g\u{f6}ster"
    );
}

#[test]
fn seconds_use_the_language_decimal_separator() {
    assert_eq!(seconds_label(400, Lang::Tr), "0,4 SN");
    assert_eq!(seconds_label(400, Lang::En), "0.4 S");
    assert_eq!(seconds_label(1500, Lang::De), "1,5 S");
    assert_eq!(seconds_label(1000, Lang::Tr), "1 SN");
    assert_eq!(seconds_label(5000, Lang::Pl), "5 S");
}

#[test]
fn captions_are_upper() {
    for lang in Lang::ALL {
        for t in SheetText::ALL {
            if t.is_caption() {
                // The copy holds placeholders the code fills with a number.
                let s = fill(
                    &fill(sheet_text(t, lang), "version", "1.0.0"),
                    "percent",
                    "1",
                );
                assert_eq!(s, upper(&s, lang), "{lang:?} {t:?} is not upper case");
            }
        }
    }
}

#[test]
fn the_five_planned_theme_names_have_a_place_in_every_language() {
    use super::fit::THEME_NAMES;
    use crate::lang::fit::places;
    let lower = ["gece", "halka", "firn", "kablo", "\u{15f}erit"];
    for (name, low) in THEME_NAMES.into_iter().zip(lower) {
        assert_eq!(name, upper(low, Lang::Tr), "{name}");
    }
    for lang in Lang::ALL {
        let all = places(lang);
        for name in THEME_NAMES {
            assert!(
                all.iter().any(|p| p.text == name),
                "{lang:?} {name} has no place in the fit list"
            );
        }
    }
}

#[test]
fn the_look_section_copy_is_per_language() {
    assert_eq!(
        sheet_text(SheetText::SectionLook, Lang::Tr),
        "G\u{f6}r\u{fc}n\u{fc}m"
    );
    let en = sheet_text(SheetText::SectionLook, Lang::En);
    for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        assert_ne!(sheet_text(SheetText::SectionLook, lang), en, "{lang:?}");
    }
}

#[test]
fn language_names_are_in_themselves() {
    assert_eq!(lang_name(Lang::Tr), "T\u{fc}rk\u{e7}e");
    assert_eq!(lang_name(Lang::De), "Deutsch");
    for lang in Lang::ALL {
        assert!(!lang_name(lang).is_empty());
    }
}

#[test]
fn no_em_dash_anywhere() {
    for lang in Lang::ALL {
        for t in SheetText::ALL {
            assert!(!sheet_text(t, lang).contains('\u{2014}'), "{lang:?} {t:?}");
        }
    }
}

#[test]
fn turkish_rest_copy_exact() {
    let tr = |t| sheet_text(t, Lang::Tr);
    assert_eq!(tr(SheetText::RowRest), "T\u{131}klama");
    assert_eq!(
        tr(SheetText::SubRest),
        "\u{130}mle\u{e7} durunca t\u{131}klan\u{131}r"
    );
    assert_eq!(sheet_text(SheetText::RowRest, Lang::En), "Click");
    assert_eq!(
        sheet_text(SheetText::SubRest, Lang::En),
        "Clickable once the pointer rests"
    );
}
