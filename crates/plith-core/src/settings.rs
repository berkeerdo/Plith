//! The idle look settings and their text file format: one `key=value` per line, `#` comments,
//! blank lines skipped. Parsing never fails; a bad line is reported and the default stays.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::setup::Version;
use crate::theme::colour::Rgb;
use crate::theme::registry::{AccentPick, ThemeId};
use parity::Parity;

/// What the collapsed island shows while nothing happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdleLook {
    /// The Karot look.
    #[default]
    Karot,
    /// A plain clock.
    Clock,
    /// The playing track.
    Playing,
    /// The seal look.
    Seal,
    /// A plain pill.
    Plain,
    /// No pill at rest.
    Hidden,
}

impl IdleLook {
    /// Every look, in the order the previews show them.
    pub const ALL: [IdleLook; 6] = [
        Self::Karot,
        Self::Clock,
        Self::Playing,
        Self::Seal,
        Self::Plain,
        Self::Hidden,
    ];

    /// The key shared by the settings file and `--idle-look`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Karot => "karot",
            Self::Clock => "clock",
            Self::Playing => "playing",
            Self::Seal => "seal",
            Self::Plain => "plain",
            Self::Hidden => "hidden",
        }
    }

    /// The look for a key, or `None` when the key is unknown.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "karot" => Self::Karot,
            "clock" => Self::Clock,
            "playing" => Self::Playing,
            "seal" => Self::Seal,
            "plain" => Self::Plain,
            "hidden" => Self::Hidden,
            _ => return None,
        })
    }
}

/// The span the run chart covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunSpan {
    /// Three hours.
    Three,
    /// Six hours.
    #[default]
    Six,
    /// A whole day.
    Day,
}

/// Where the weather location comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LocationMode {
    /// The Windows location service.
    #[default]
    Windows,
    /// A lookup by IP address.
    Ip,
    /// The city typed in the settings.
    City,
}

/// The temperature unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TempUnit {
    /// Celsius.
    #[default]
    C,
    /// Fahrenheit.
    F,
}

/// The page the island opens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OpenOn {
    /// The welcome view.
    #[default]
    Welcome,
    /// The page that was open last.
    LastPage,
}

/// What fills the top right of the welcome view. `Auto` is Weather while weather is on and
/// Sound otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeadSlot {
    /// Weather while weather is on, Sound otherwise.
    #[default]
    Auto,
    /// The weather station.
    Weather,
    /// The sound station.
    Sound,
    /// The playing station.
    Playing,
    /// Nothing.
    Empty,
}

/// The interface language: follow the system, or a lower-case primary language code. An unknown
/// code is kept as written and resolves to English.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LangChoice {
    /// Follow the system language.
    #[default]
    Auto,
    /// A language code such as `tr` or `en`.
    Code(String),
}

/// What to do with the Windows volume and brightness flyout while the OSD runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlyoutPref {
    /// Leave the flyout alone.
    #[default]
    Off,
    /// Hide the flyout while the OSD is connected.
    Hide,
}

/// Every idle look and welcome view setting.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // one independent on/off switch per settings key
pub struct Settings {
    /// The look of the collapsed island.
    pub look: IdleLook,
    /// The span of the run chart.
    pub span: RunSpan,
    /// Whether the plays chart is shown.
    pub plays: bool,
    /// Whether weather is on.
    pub weather: bool,
    /// Where the weather location comes from.
    pub location: LocationMode,
    /// The city for `LocationMode::City`, free text.
    pub city: String,
    /// The temperature unit.
    pub unit: TempUnit,
    /// Whether the clock is 24 hour.
    pub clock24: bool,
    /// The page the island opens on.
    pub open_on: OpenOn,
    /// The interface language.
    pub lang: LangChoice,
    /// What fills the top right of the welcome view.
    pub head: HeadSlot,
    /// Whether the volume and brightness OSD is on.
    pub osd: bool,
    /// What to do with the Windows flyout.
    pub flyout: FlyoutPref,
    /// The id of the colour theme pack of the island and the settings window.
    pub theme: ThemeId,
    /// The accent picked per theme pack; a pack with no entry keeps its own accent.
    pub accents: BTreeMap<ThemeId, AccentPick>,
    /// The floor colour picked per theme pack; a pack with no entry keeps its own floor.
    pub floors: BTreeMap<ThemeId, Rgb>,
    /// Whether the daily update check runs.
    pub update_check: bool,
    /// Unix seconds of the last successful update check; `0` means never.
    pub update_checked: u64,
    /// The version the user was last told about; empty when none.
    pub update_seen: String,
    /// The output pin, the hotkeys and the brightness step.
    pub parity: Parity,
    /// The monitor, the collapse delay and the OSD hold.
    pub display: display::DisplayPrefs,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            look: IdleLook::default(),
            span: RunSpan::default(),
            plays: true,
            weather: false,
            location: LocationMode::default(),
            city: String::new(),
            unit: TempUnit::default(),
            clock24: true,
            open_on: OpenOn::default(),
            lang: LangChoice::default(),
            head: HeadSlot::default(),
            osd: true,
            flyout: FlyoutPref::default(),
            theme: ThemeId::default(),
            accents: BTreeMap::new(),
            floors: BTreeMap::new(),
            update_check: true,
            update_checked: 0,
            update_seen: String::new(),
            parity: Parity::default(),
            display: display::DisplayPrefs::default(),
        }
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

fn parse_span(value: &str) -> Option<RunSpan> {
    match value {
        "3h" => Some(RunSpan::Three),
        "6h" => Some(RunSpan::Six),
        "day" => Some(RunSpan::Day),
        _ => None,
    }
}

fn parse_location(value: &str) -> Option<LocationMode> {
    match value {
        "windows" => Some(LocationMode::Windows),
        "ip" => Some(LocationMode::Ip),
        "city" => Some(LocationMode::City),
        _ => None,
    }
}

fn parse_unit(value: &str) -> Option<TempUnit> {
    match value {
        "c" => Some(TempUnit::C),
        "f" => Some(TempUnit::F),
        _ => None,
    }
}

fn parse_open_on(value: &str) -> Option<OpenOn> {
    match value {
        "welcome" => Some(OpenOn::Welcome),
        "last" => Some(OpenOn::LastPage),
        _ => None,
    }
}

fn parse_head(value: &str) -> Option<HeadSlot> {
    match value {
        "auto" => Some(HeadSlot::Auto),
        "weather" => Some(HeadSlot::Weather),
        "sound" => Some(HeadSlot::Sound),
        "playing" => Some(HeadSlot::Playing),
        "empty" => Some(HeadSlot::Empty),
        _ => None,
    }
}

fn parse_lang(value: &str) -> Option<LangChoice> {
    match value {
        "" => None,
        "auto" => Some(LangChoice::Auto),
        code => Some(LangChoice::Code(code.to_string())),
    }
}

fn parse_flyout(value: &str) -> Option<FlyoutPref> {
    match value {
        "off" => Some(FlyoutPref::Off),
        "hide" => Some(FlyoutPref::Hide),
        _ => None,
    }
}

/// A noticed version: empty (none) or a valid version, stored in its canonical text.
fn parse_seen(value: &str) -> Option<String> {
    if value.is_empty() {
        return Some(String::new());
    }
    Version::parse(value).map(|v| v.to_string())
}

/// Applies one value to the field named by `key`. Returns `false` when the value is bad.
fn apply(s: &mut Settings, key: &str, value: &str) -> bool {
    match key {
        "look" => IdleLook::from_key(value).map(|v| s.look = v).is_some(),
        "span" => parse_span(value).map(|v| s.span = v).is_some(),
        "plays" => parse_bool(value).map(|v| s.plays = v).is_some(),
        "weather" => parse_bool(value).map(|v| s.weather = v).is_some(),
        "location" => parse_location(value).map(|v| s.location = v).is_some(),
        "city" => {
            s.city = value.to_string();
            true
        }
        "unit" => parse_unit(value).map(|v| s.unit = v).is_some(),
        "clock24" => parse_bool(value).map(|v| s.clock24 = v).is_some(),
        "open_on" => parse_open_on(value).map(|v| s.open_on = v).is_some(),
        "lang" => parse_lang(value).map(|v| s.lang = v).is_some(),
        "head" => parse_head(value).map(|v| s.head = v).is_some(),
        "osd" => parse_bool(value).map(|v| s.osd = v).is_some(),
        "flyout" => parse_flyout(value).map(|v| s.flyout = v).is_some(),
        "theme" => ThemeId::parse(value).map(|v| s.theme = v).is_some(),
        "update_check" => parse_bool(value).map(|v| s.update_check = v).is_some(),
        "update_checked" => value.parse().map(|v| s.update_checked = v).is_ok(),
        "update_seen" => parse_seen(value).map(|v| s.update_seen = v).is_some(),
        _ => false,
    }
}

/// Applies an `accent.<id>` or `floor.<id>` line. `None` when `key` is neither family; otherwise
/// whether the id and the value were good.
fn apply_prefixed(s: &mut Settings, key: &str, value: &str) -> Option<bool> {
    if let Some(done) = parity::apply(&mut s.parity, key, value) {
        return Some(done);
    }
    if let Some(done) = display::apply(&mut s.display, key, value) {
        return Some(done);
    }
    if let Some(id) = key.strip_prefix("accent.") {
        let pick = if value == "windows" {
            Some(AccentPick::Windows)
        } else {
            Rgb::parse(value).map(AccentPick::Colour)
        };
        return Some(match (ThemeId::parse(id), pick) {
            (Some(id), Some(pick)) => {
                s.accents.insert(id, pick);
                true
            }
            _ => false,
        });
    }
    let id = key.strip_prefix("floor.")?;
    Some(match (ThemeId::parse(id), Rgb::parse(value)) {
        (Some(id), Some(rgb)) => {
            s.floors.insert(id, rgb);
            true
        }
        _ => false,
    })
}

/// The `accent.*` then `floor.*` lines, in id order, each ending with a newline.
fn pick_lines(s: &Settings) -> String {
    let mut out = String::new();
    for (id, pick) in &s.accents {
        let value = match pick {
            AccentPick::Colour(rgb) => rgb.to_hex(),
            AccentPick::Windows => "windows".to_owned(),
        };
        let _ = writeln!(out, "accent.{}={value}", id.as_str());
    }
    for (id, rgb) in &s.floors {
        let _ = writeln!(out, "floor.{}={}", id.as_str(), rgb.to_hex());
    }
    out
}

const KEYS: [&str; 17] = [
    "look",
    "span",
    "plays",
    "weather",
    "location",
    "city",
    "unit",
    "clock24",
    "open_on",
    "lang",
    "head",
    "osd",
    "flyout",
    "theme",
    "update_check",
    "update_checked",
    "update_seen",
];

/// Parses the settings text. Bad lines keep the default and add one entry to the problem list.
/// A problem names the key and the length of a bad value, never the value: a misplaced line
/// (`location=Ankara`) must not put a city into the log. A leading UTF-8 byte order mark (an
/// editor's "UTF-8 with BOM") is skipped, or it would glue itself to the first key.
#[must_use]
pub fn parse(text: &str) -> (Settings, Vec<String>) {
    let mut settings = Settings::default();
    let mut problems = Vec::new();
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut raw_theme = String::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let number = index + 1;
        let Some((key, value)) = line.split_once('=') else {
            problems.push(format!("line {number}: expected key=value"));
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        let applied = if KEYS.contains(&key) {
            Some(apply(&mut settings, key, value))
        } else {
            apply_prefixed(&mut settings, key, value)
        };
        match applied {
            None => problems.push(format!("line {number}: unknown key `{key}`")),
            Some(false) => {
                let length = value.chars().count();
                problems.push(format!(
                    "line {number}: bad value ({length} characters) for `{key}`"
                ));
            }
            Some(true) if key == "theme" => value.clone_into(&mut raw_theme),
            Some(true) => {}
        }
    }
    if migrate::retired(&mut settings, &raw_theme) {
        problems.push(format!("theme {raw_theme} moved to gece"));
    }
    (settings, problems)
}

/// Writes every key in a fixed order, one `key=value` per line, ending with a newline.
#[must_use]
pub fn serialize(s: &Settings) -> String {
    let span = match s.span {
        RunSpan::Three => "3h",
        RunSpan::Six => "6h",
        RunSpan::Day => "day",
    };
    let location = match s.location {
        LocationMode::Windows => "windows",
        LocationMode::Ip => "ip",
        LocationMode::City => "city",
    };
    let unit = match s.unit {
        TempUnit::C => "c",
        TempUnit::F => "f",
    };
    let open_on = match s.open_on {
        OpenOn::Welcome => "welcome",
        OpenOn::LastPage => "last",
    };
    let lang = match &s.lang {
        LangChoice::Auto => "auto",
        LangChoice::Code(code) => code.as_str(),
    };
    let head = match s.head {
        HeadSlot::Auto => "auto",
        HeadSlot::Weather => "weather",
        HeadSlot::Sound => "sound",
        HeadSlot::Playing => "playing",
        HeadSlot::Empty => "empty",
    };
    let flyout = match s.flyout {
        FlyoutPref::Off => "off",
        FlyoutPref::Hide => "hide",
    };
    format!(
        "look={}\nspan={span}\nplays={}\nweather={}\nlocation={location}\ncity={}\nunit={unit}\n\
         clock24={}\nopen_on={open_on}\nlang={lang}\nhead={head}\nosd={}\nflyout={flyout}\ntheme={}\n{}{}\
         update_check={}\nupdate_checked={}\nupdate_seen={}\n{}",
        s.look.key(),
        on_off(s.plays),
        on_off(s.weather),
        s.city,
        on_off(s.clock24),
        on_off(s.osd),
        s.theme.as_str(),
        pick_lines(s),
        parity::lines(&s.parity),
        on_off(s.update_check),
        s.update_checked,
        s.update_seen,
        display::lines(&s.display),
    )
}

pub mod change;
pub mod display;
pub mod migrate;
pub mod parity;
pub mod wpf;

#[cfg(test)]
mod tests;
