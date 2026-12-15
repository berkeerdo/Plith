//! Settings window copy in the eight languages. See ADR 0015.

use super::Lang;

pub use display::seconds_label;

mod colour;
mod de;
mod display;
mod en;
mod es;
mod field;
#[doc(hidden)]
pub mod fit;
mod fr;
mod games;
mod it;
mod keys;
mod pl;
mod pt;
mod tr;

#[cfg(test)]
mod tests;

/// A string of the settings window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetText {
    /// Title of the settings window.
    WindowTitle,
    /// Sidebar name of the General section.
    SectionGeneral,
    /// Sidebar name of the Look section.
    SectionLook,
    /// Sidebar name of the Idle section.
    SectionIdle,
    /// Sidebar name of the OSD section.
    SectionOsd,
    /// Sidebar name of the shortcuts section.
    SectionKeys,
    /// Sidebar name of the About section.
    SectionAbout,
    /// Line under the General section title.
    LineGeneral,
    /// Line under the Look section title.
    LineLook,
    /// Line under the Idle section title.
    LineIdle,
    /// Line under the OSD section title.
    LineOsd,
    /// Line under the shortcuts section title.
    LineKeys,
    /// Line under the About section title.
    LineAbout,
    /// Label of the language row.
    RowLanguage,
    /// Sub line of the language row.
    SubLanguage,
    /// Label of the row choosing the first page on open.
    RowOpens,
    /// Sub line of the open row.
    SubOpens,
    /// Caption above the closed island preview.
    CaptionClosed,
    /// Label of the strip row.
    RowStrip,
    /// Sub line of the strip row.
    SubStrip,
    /// Label of the top right row.
    RowTopRight,
    /// Sub line of the top right row.
    SubTopRight,
    /// Label of the played today row.
    RowPlayed,
    /// Sub line of the played today row.
    SubPlayed,
    /// Label of the weather row.
    RowWeather,
    /// Sub line of the weather row.
    SubWeather,
    /// Label of the location row.
    RowLocation,
    /// Sub line of the location row.
    SubLocation,
    /// Label of the temperature unit row.
    RowUnit,
    /// Label of the on-screen display row.
    RowOsd,
    /// Sub line of the on-screen display row.
    SubOsd,
    /// Label of the hide Windows indicator row.
    RowHideWindows,
    /// Sub line of the hide Windows indicator row.
    SubHideWindows,
    /// Label of the output pin row.
    RowOutputPin,
    /// Sub line of the output pin row.
    SubOutputPin,
    /// The list entry that follows the Windows default output.
    OutputDefault,
    /// Appended to a pinned output that is not connected.
    OutputAbsent,
    /// Name of a saved output that has no name of its own.
    OutputSaved,
    /// Label of the summon hotkey row.
    RowSummon,
    /// Label of the brightness up hotkey row.
    RowBrighter,
    /// Label of the brightness down hotkey row.
    RowDimmer,
    /// Label of the brightness step row.
    RowStep,
    /// A hotkey row with no combination.
    KeyUnbound,
    /// A hotkey row waiting for the combination.
    KeyPress,
    /// Status of a combination another app holds.
    KeyTaken,
    /// Status of a combination that could not be registered.
    KeyFailed,
    /// Label of the start with Windows row.
    RowAutostart,
    /// Sub line of the start with Windows row.
    SubAutostart,
    /// Label of the settings file row.
    RowFile,
    /// Label of the data row.
    RowData,
    /// Sub line of the data row.
    SubData,
    /// Choice: automatic.
    WordAuto,
    /// The automatic entry of the language list, in running case.
    NameAuto,
    /// Choice: the welcome view.
    WordWelcome,
    /// Choice: the last page.
    WordLastPage,
    /// Choice: plus or minus three hours.
    WordHours3,
    /// Choice: plus or minus six hours.
    WordHours6,
    /// Choice: the whole day.
    WordAllDay,
    /// Choice: weather.
    WordWeather,
    /// Choice: sound.
    WordSound,
    /// Choice: what plays.
    WordPlaying,
    /// Choice: nothing.
    WordEmpty,
    /// Choice: the Windows location.
    WordWindows,
    /// Choice: the IP location.
    WordIp,
    /// Choice: a city.
    WordCity,
    /// Choice: degrees Celsius.
    WordCelsius,
    /// Choice: degrees Fahrenheit.
    WordFahrenheit,
    /// Button: open.
    WordOpen,
    /// Button: all settings.
    WordAllSettings,
    /// Label of the update row in the About section.
    RowUpdate,
    /// Update state: up to date.
    StateUpdateCurrent,
    /// Update state: a version is ready, `{version}` is filled by code.
    StateUpdateReady,
    /// Update state: a check is running.
    StateUpdateChecking,
    /// Update state: downloading, `{percent}` is filled by code.
    StateUpdateDownloading,
    /// Update state: the downloaded file failed the signature check.
    StateUpdateBadSignature,
    /// Update state: the check or the download failed.
    StateUpdateFailed,
    /// Button: check for an update.
    WordCheck,
    /// Button: install the ready update.
    WordInstall,
    /// Label of the update check switch.
    RowUpdateCheck,
    /// Sub line of the update check switch.
    SubUpdateCheck,
    /// Shown when the settings file cannot be written.
    SaveError,
    /// Boxed word: pick a custom colour.
    WordCustom,
    /// Boxed word: remove the pick of the active theme.
    WordReset,
    /// Label of the accent row.
    RowAccent,
    /// Sub line of the accent row.
    SubAccent,
    /// Label of the floor row.
    RowFloor,
    /// Sub line of the floor row.
    SubFloor,
    /// Shift line: the solve made the accent lighter.
    ShiftLighter,
    /// Shift line: the solve made the accent darker.
    ShiftDarker,
    /// Shift line: no lightness passed, the theme colour is used.
    ShiftFallback,
    /// Line of the floor row when the picked floor was refused.
    FloorRefused,
    /// Line of the floor row on a pack that fixes its floor.
    FloorFixed,
    /// Line of the accent row on a pack that fixes its accent.
    AccentFixed,
    /// The hint in the custom colour field.
    FieldHint,
    /// The keys line of the custom colour field.
    FieldKeys,
    /// Label of the display row.
    RowDisplay,
    /// Sub line of the display row.
    SubDisplay,
    /// The display list's first entry: the primary monitor, whichever it is.
    WordPrimaryDisplay,
    /// The word a monitor with no name of its own is listed by, numbered (`Ekran 2`).
    WordDisplayN,
    /// Label of the collapse delay row.
    RowCollapse,
    /// Sub line of the collapse delay row.
    SubCollapse,
    /// Label of the rest delay row.
    RowRest,
    /// Sub line of the rest delay row.
    SubRest,
    /// Label of the OSD hold row.
    RowOsdHold,
    /// Sub line of the OSD hold row.
    SubOsdHold,
    /// Label of the media brief switch row.
    RowBriefMedia,
    /// Sub line of the media brief switch row.
    SubBriefMedia,
    /// The seconds unit after a delay choice (`0,4 SN`).
    UnitSeconds,
    /// Label of the games list row.
    RowGames,
    /// Sub line of the games list row.
    SubGames,
    /// The button that takes a game off the list.
    WordRemove,
    /// The games list when it is empty.
    LineNoGames,
    /// Label of the game key row.
    RowGameKey,
    /// Sub line of the game key row.
    SubGameKey,
}

impl SheetText {
    /// Every variant, for exhaustive checks.
    pub const ALL: [SheetText; 114] = [
        SheetText::WindowTitle,
        SheetText::SectionGeneral,
        SheetText::SectionLook,
        SheetText::SectionIdle,
        SheetText::SectionOsd,
        SheetText::SectionKeys,
        SheetText::SectionAbout,
        SheetText::LineGeneral,
        SheetText::LineLook,
        SheetText::LineIdle,
        SheetText::LineOsd,
        SheetText::LineKeys,
        SheetText::LineAbout,
        SheetText::RowLanguage,
        SheetText::SubLanguage,
        SheetText::RowOpens,
        SheetText::SubOpens,
        SheetText::CaptionClosed,
        SheetText::RowStrip,
        SheetText::SubStrip,
        SheetText::RowTopRight,
        SheetText::SubTopRight,
        SheetText::RowPlayed,
        SheetText::SubPlayed,
        SheetText::RowWeather,
        SheetText::SubWeather,
        SheetText::RowLocation,
        SheetText::SubLocation,
        SheetText::RowUnit,
        SheetText::RowOsd,
        SheetText::SubOsd,
        SheetText::RowHideWindows,
        SheetText::SubHideWindows,
        SheetText::RowOutputPin,
        SheetText::SubOutputPin,
        SheetText::OutputDefault,
        SheetText::OutputAbsent,
        SheetText::OutputSaved,
        SheetText::RowSummon,
        SheetText::RowBrighter,
        SheetText::RowDimmer,
        SheetText::RowStep,
        SheetText::KeyUnbound,
        SheetText::KeyPress,
        SheetText::KeyTaken,
        SheetText::KeyFailed,
        SheetText::RowAutostart,
        SheetText::SubAutostart,
        SheetText::RowFile,
        SheetText::RowData,
        SheetText::SubData,
        SheetText::WordAuto,
        SheetText::NameAuto,
        SheetText::WordWelcome,
        SheetText::WordLastPage,
        SheetText::WordHours3,
        SheetText::WordHours6,
        SheetText::WordAllDay,
        SheetText::WordWeather,
        SheetText::WordSound,
        SheetText::WordPlaying,
        SheetText::WordEmpty,
        SheetText::WordWindows,
        SheetText::WordIp,
        SheetText::WordCity,
        SheetText::WordCelsius,
        SheetText::WordFahrenheit,
        SheetText::WordOpen,
        SheetText::WordAllSettings,
        SheetText::RowUpdate,
        SheetText::StateUpdateCurrent,
        SheetText::StateUpdateReady,
        SheetText::StateUpdateChecking,
        SheetText::StateUpdateDownloading,
        SheetText::StateUpdateBadSignature,
        SheetText::StateUpdateFailed,
        SheetText::WordCheck,
        SheetText::WordInstall,
        SheetText::RowUpdateCheck,
        SheetText::SubUpdateCheck,
        SheetText::SaveError,
        SheetText::WordCustom,
        SheetText::WordReset,
        SheetText::RowAccent,
        SheetText::SubAccent,
        SheetText::RowFloor,
        SheetText::SubFloor,
        SheetText::ShiftLighter,
        SheetText::ShiftDarker,
        SheetText::ShiftFallback,
        SheetText::FloorRefused,
        SheetText::FloorFixed,
        SheetText::AccentFixed,
        SheetText::FieldHint,
        SheetText::FieldKeys,
        SheetText::RowDisplay,
        SheetText::SubDisplay,
        SheetText::WordPrimaryDisplay,
        SheetText::WordDisplayN,
        SheetText::RowCollapse,
        SheetText::SubCollapse,
        SheetText::RowRest,
        SheetText::SubRest,
        SheetText::RowOsdHold,
        SheetText::SubOsdHold,
        SheetText::RowBriefMedia,
        SheetText::SubBriefMedia,
        SheetText::UnitSeconds,
        SheetText::RowGames,
        SheetText::SubGames,
        SheetText::WordRemove,
        SheetText::LineNoGames,
        SheetText::RowGameKey,
        SheetText::SubGameKey,
    ];

    /// Whether the string is drawn in the upper-cased caption style (`Label`), so its copy is
    /// upper case under its language's rules.
    #[must_use]
    pub fn is_caption(self) -> bool {
        matches!(
            self,
            SheetText::CaptionClosed
                | SheetText::WordAuto
                | SheetText::WordWelcome
                | SheetText::WordLastPage
                | SheetText::WordHours3
                | SheetText::WordHours6
                | SheetText::WordAllDay
                | SheetText::WordWeather
                | SheetText::WordSound
                | SheetText::WordPlaying
                | SheetText::WordEmpty
                | SheetText::WordWindows
                | SheetText::WordIp
                | SheetText::WordCity
                | SheetText::WordCelsius
                | SheetText::WordFahrenheit
                | SheetText::WordOpen
                | SheetText::WordAllSettings
                | SheetText::StateUpdateCurrent
                | SheetText::StateUpdateReady
                | SheetText::StateUpdateChecking
                | SheetText::StateUpdateDownloading
                | SheetText::StateUpdateBadSignature
                | SheetText::StateUpdateFailed
                | SheetText::WordCheck
                | SheetText::WordInstall
                | SheetText::WordCustom
                | SheetText::WordReset
                | SheetText::FieldKeys
                | SheetText::UnitSeconds
                | SheetText::WordRemove
        )
    }
}

/// The string for `t` in `lang`.
#[must_use]
pub fn sheet_text(t: SheetText, lang: Lang) -> &'static str {
    match lang {
        Lang::En => en::text(t),
        Lang::Tr => tr::text(t),
        Lang::De => de::text(t),
        Lang::Es => es::text(t),
        Lang::Fr => fr::text(t),
        Lang::Pt => pt::text(t),
        Lang::It => it::text(t),
        Lang::Pl => pl::text(t),
    }
}

/// `text` with `{key}` replaced by `value`: the copy holds the placeholder, the code fills it.
#[must_use]
pub fn fill(text: &str, key: &str, value: &str) -> String {
    text.replace(&format!("{{{key}}}"), value)
}

/// A language named in itself, for the language picker.
#[must_use]
pub fn lang_name(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "English",
        Lang::Tr => "T\u{fc}rk\u{e7}e",
        Lang::De => "Deutsch",
        Lang::Es => "Espa\u{f1}ol",
        Lang::Fr => "Fran\u{e7}ais",
        Lang::Pt => "Portugu\u{ea}s",
        Lang::It => "Italiano",
        Lang::Pl => "Polski",
    }
}
