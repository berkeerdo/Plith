//! Fit budgets of the settings window copy, merged into `lang::fit::places`.
//!
//! Row labels are set in `Name`, sub lines and notes in `Body` (mixed case, never upper-cased),
//! captions and choice words in `Label`.

use super::{SheetText, fill, seconds_label, sheet_text};
use crate::draw::TextStyle;
use crate::lang::fit::{Budget, Place};
use crate::lang::{Lang, Text, text};

/// Room of a look name in a preview cell: 96 wide, minus the station and its gap, minus a margin.
const LOOK_W: f64 = 70.0;

/// Room of a row label.
const LABEL_W: f64 = 300.0;
/// Room of a sub line, a section line, a note or the save error.
const LINE_W: f64 = 400.0;
/// Room of the text of one choice word. The cell adds 9 DIP of padding each side; a group wraps
/// whole boxes at 420, so the all-language fit of the window test guards the cell.
const WORD_W: f64 = 90.0;
/// Room of a sidebar section name.
const SECTION_W: f64 = 120.0;
/// Room of the text of the `all settings` button and the update buttons; the box adds 12 DIP of
/// padding each side and a 1 DIP border.
const BUTTON_W: f64 = 150.0;
/// Room of the update state caption, as laid out in the About section.
const STATE_W: f64 = 260.0;
/// Room of the keys line of the custom colour field: its right column.
const FIELD_W: f64 = 310.0;
/// Room of the text of a recorder box: the box adds 12 DIP of padding each side.
const KEY_W: f64 = 190.0;
/// Room of the picked name in a closed dropdown box: 168 wide, minus 10 padding, the chevron
/// column and its gap.
const BOX_NAME_W: f64 = 137.0;
/// Room of a sub line in a row with no control on its right (the data row).
const WIDE_W: f64 = 560.0;

fn place(id: SheetText, lang: Lang, style: TextStyle, dip: f64) -> Place {
    Place {
        name: format!("sheet {id:?}"),
        text: sheet_text(id, lang).to_owned(),
        style,
        budget: Budget::Dip(dip),
    }
}

/// The six look names under the preview cells.
fn look_places(lang: Lang) -> impl Iterator<Item = Place> {
    [
        ("sheet look karot", Text::LookKarot),
        ("sheet look clock", Text::LookClock),
        ("sheet look playing", Text::LookPlaying),
        ("sheet look seal", Text::LookSeal),
        ("sheet look plain", Text::LookPlain),
        ("sheet look hidden", Text::LookHidden),
    ]
    .into_iter()
    .map(move |(name, id)| Place {
        name: name.to_owned(),
        text: text(id, lang).to_owned(),
        style: TextStyle::Label,
        budget: Budget::Dip(LOOK_W),
    })
}

/// The five planned theme names, upper case under Turkish rules, as the Look row sets them
/// (spec 4.4). They read the same in every language.
pub(super) const THEME_NAMES: [&str; 5] =
    ["GECE", "HALKA", "F\u{130}RN", "KABLO", "\u{15e}ER\u{130}T"];

/// The planned theme names as choice words.
fn theme_places() -> impl Iterator<Item = Place> {
    THEME_NAMES.into_iter().map(|name| Place {
        name: format!("sheet theme {name}"),
        text: name.to_owned(),
        style: TextStyle::Label,
        budget: Budget::Dip(WORD_W),
    })
}

/// The labels and lines of the Vurgu and Zemin rows.
fn colour_places(lang: Lang) -> impl Iterator<Item = Place> {
    use SheetText as S;
    let labels = [S::RowAccent, S::RowFloor].map(|id| place(id, lang, TextStyle::Name, LABEL_W));
    let lines = [
        S::SubAccent,
        S::SubFloor,
        S::ShiftLighter,
        S::ShiftDarker,
        S::ShiftFallback,
        S::FloorRefused,
        S::FloorFixed,
        S::AccentFixed,
    ]
    .map(|id| place(id, lang, TextStyle::Body, LINE_W));
    labels.into_iter().chain(lines)
}

/// The update state captions, which hold a placeholder the code fills.
fn is_state(id: SheetText) -> bool {
    matches!(
        id,
        SheetText::StateUpdateCurrent
            | SheetText::StateUpdateReady
            | SheetText::StateUpdateChecking
            | SheetText::StateUpdateDownloading
            | SheetText::StateUpdateBadSignature
            | SheetText::StateUpdateFailed
    )
}

/// The update state captions with the widest value the code puts in.
fn state_places(lang: Lang) -> impl Iterator<Item = Place> {
    SheetText::ALL
        .into_iter()
        .filter(|id| is_state(*id))
        .map(move |id| {
            let mut shown = place(id, lang, TextStyle::Label, STATE_W);
            shown.text = fill(
                &fill(&shown.text, "version", "100.100.100"),
                "percent",
                "100",
            );
            shown
        })
}

/// Every settings window string with its style and room. The window title is not budgeted.
#[must_use]
pub fn places(lang: Lang) -> Vec<Place> {
    use SheetText as S;
    let mut out = Vec::new();
    for id in [
        S::SectionGeneral,
        S::SectionLook,
        S::SectionIdle,
        S::SectionOsd,
        S::SectionAbout,
    ] {
        out.push(place(id, lang, TextStyle::Name, SECTION_W));
        let mut heading = place(id, lang, TextStyle::Heading, LINE_W);
        heading.name = format!("sheet heading {id:?}");
        out.push(heading);
    }
    for id in [
        S::RowLanguage,
        S::RowOpens,
        S::RowStrip,
        S::RowTopRight,
        S::RowPlayed,
        S::RowWeather,
        S::RowLocation,
        S::RowUnit,
        S::RowOsd,
        S::RowHideWindows,
        S::RowOutputPin,
        S::RowAutostart,
        S::RowFile,
        S::RowData,
        S::RowUpdate,
        S::RowUpdateCheck,
    ] {
        out.push(place(id, lang, TextStyle::Name, LABEL_W));
    }
    for id in [
        S::LineGeneral,
        S::LineLook,
        S::LineIdle,
        S::LineOsd,
        S::LineAbout,
        S::SubLanguage,
        S::SubOpens,
        S::SubStrip,
        S::SubTopRight,
        S::SubPlayed,
        S::SubWeather,
        S::SubLocation,
        S::SubOsd,
        S::SubHideWindows,
        S::SubOutputPin,
        S::SubAutostart,
        S::SubUpdateCheck,
        S::SaveError,
    ] {
        out.push(place(id, lang, TextStyle::Body, LINE_W));
    }
    out.extend(display_places(lang));
    out.extend(keys_places(lang));
    out.extend(games_places(lang));
    out.extend(output_places(lang));
    out.extend(look_places(lang));
    out.extend(colour_places(lang));
    out.extend(theme_places());
    out.extend(state_places(lang));
    out.push(place(S::SubData, lang, TextStyle::Body, WIDE_W));
    for id in S::ALL {
        if !id.is_caption() || is_state(id) {
            continue;
        }
        let dip = match id {
            S::CaptionClosed => LINE_W,
            S::WordAllSettings | S::WordCheck | S::WordInstall => BUTTON_W,
            S::FieldKeys => FIELD_W,
            _ => WORD_W,
        };
        out.push(place(id, lang, TextStyle::Label, dip));
    }
    out
}

/// The strings of the pin row: the entries as the closed box shows them (its name room is the
/// box minus both paddings, the chevron and its gap). A device name is the system's and may be
/// longer; the text trims it at the chevron.
fn output_places(lang: Lang) -> Vec<Place> {
    use SheetText as S;
    [
        S::OutputDefault,
        S::OutputAbsent,
        S::OutputSaved,
        S::WordPrimaryDisplay,
        S::WordDisplayN,
    ]
    .into_iter()
    .map(|id| place(id, lang, TextStyle::Name, BOX_NAME_W))
    .collect()
}

/// The strings of the Ekran, Tıklama, Kapanma and Ekranda kalma rows: labels, sub lines and the
/// delay choice words as the code builds them.
fn display_places(lang: Lang) -> Vec<Place> {
    use SheetText as S;
    let mut out: Vec<Place> = [
        S::RowDisplay,
        S::RowCollapse,
        S::RowRest,
        S::RowOsdHold,
        S::RowBriefMedia,
    ]
    .into_iter()
    .map(|id| place(id, lang, TextStyle::Name, LABEL_W))
    .collect();
    for id in [
        S::SubDisplay,
        S::SubCollapse,
        S::SubRest,
        S::SubOsdHold,
        S::SubBriefMedia,
    ] {
        out.push(place(id, lang, TextStyle::Body, LINE_W));
    }
    out.extend(
        [100, 200, 400, 700, 1000, 1500, 2000, 3000, 5000]
            .into_iter()
            .map(|ms| Place {
                name: format!("sheet seconds {ms}"),
                text: seconds_label(ms, lang),
                style: TextStyle::Label,
                budget: Budget::Dip(WORD_W),
            }),
    );
    out
}

/// The strings of the shortcuts section: the sidebar name and heading, row labels, the line and
/// status lines, and the text inside a recorder box.
fn keys_places(lang: Lang) -> Vec<Place> {
    use SheetText as S;
    let mut out = vec![place(S::SectionKeys, lang, TextStyle::Name, SECTION_W)];
    let mut heading = place(S::SectionKeys, lang, TextStyle::Heading, LINE_W);
    heading.name = format!("sheet heading {:?}", S::SectionKeys);
    out.push(heading);
    for id in [S::RowSummon, S::RowBrighter, S::RowDimmer, S::RowStep] {
        out.push(place(id, lang, TextStyle::Name, LABEL_W));
    }
    for id in [S::LineKeys, S::KeyTaken, S::KeyFailed] {
        out.push(place(id, lang, TextStyle::Body, LINE_W));
    }
    for id in [S::KeyUnbound, S::KeyPress] {
        out.push(place(id, lang, TextStyle::Name, KEY_W));
    }
    out
}

/// The strings of the games list and the game key row: labels, sub lines, the empty line and the
/// remove button as the code builds them.
fn games_places(lang: Lang) -> Vec<Place> {
    use SheetText as S;
    vec![
        place(S::RowGames, lang, TextStyle::Name, LABEL_W),
        place(S::RowGameKey, lang, TextStyle::Name, LABEL_W),
        place(S::SubGames, lang, TextStyle::Body, LINE_W),
        place(S::SubGameKey, lang, TextStyle::Body, LINE_W),
        place(S::LineNoGames, lang, TextStyle::Body, WIDE_W),
        place(S::WordRemove, lang, TextStyle::Label, BUTTON_W),
    ]
}
