//! Demo scripts: a tiny step language that drives the island without any input.

use crate::shapes::PAGES;
use crate::situation::Quns;
use std::fmt;

/// One step of a demo script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoStep {
    /// Expand the island.
    Expand,
    /// Collapse the island.
    Collapse,
    /// Act as if the pointer left the open island: the collapse delay runs.
    Leave,
    /// Switch to the page with this index.
    Page(usize),
    /// Ask the fixture services to switch to this content variant (0 to 3); ignored without one.
    Content(u8),
    /// Wait this many milliseconds.
    Wait(u64),
    /// Set the collapse delay of this run to this many milliseconds (snapped to a choice), so
    /// a demo can time each delay. Never saved.
    Delay(u32),
    /// Set the rest delay of this run to this many milliseconds (snapped to a choice), so a demo
    /// can run at each rest. Never saved.
    RestDelay(u32),
    /// A fullscreen window opened (`on`) or closed, as the shell reports it.
    Fullscreen(bool),
    /// The foreground is this process image (lower case), or nothing known (`none`).
    Foreground(Option<String>),
    /// The notification state the foreground facts carry; the last facts are fed again.
    Quns(Quns),
    /// Set the volume of the attached output to this percent (0 to 100) through the services.
    Volume(u8),
    /// Press the action of the summon hotkey.
    Summon,
    /// Stand in for a pointer resting on the pill (`true`) or away from it, for the click gate.
    Rest(bool),
    /// The process in front plays, pauses or closes a film.
    Film(FilmStep),
}

/// What a `film` step makes the process in front do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilmStep {
    /// Plays a film.
    Play,
    /// Pauses it.
    Pause,
    /// Closes it: its media session is gone.
    Off,
}

/// A sequence of steps and how many times to run it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoScript {
    /// The steps of one pass.
    pub steps: Vec<DemoStep>,
    /// Number of passes, at least 1.
    pub repeat: u32,
}

/// Why a demo script was rejected; each variant carries the offending text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoError {
    /// The step is not part of the grammar.
    UnknownStep(String),
    /// A number is missing, malformed or out of its allowed range.
    BadNumber(String),
    /// A `page` step names a page that does not exist.
    PageOutOfRange(String),
    /// `repeat` appears before the last step.
    RepeatNotLast(String),
}

impl fmt::Display for DemoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownStep(s) => write!(f, "unknown demo step: {s}"),
            Self::BadNumber(s) => write!(f, "bad number in demo step: {s}"),
            Self::PageOutOfRange(s) => write!(f, "page does not exist: {s}"),
            Self::RepeatNotLast(s) => write!(f, "repeat must be the last step: {s}"),
        }
    }
}

impl std::error::Error for DemoError {}

/// Two plain pauses, then play inside the fade in, a pause inside the fade out, a volume change
/// on the pause pill and over the playing film, and the island opened over a paused film.
const FILM: &str = "foreground film.exe; fullscreen on; film play; wait 1500; film pause; wait 2500; film play; wait 1500; film pause; wait 780; film play; wait 1500; film pause; wait 2000; film play; wait 80; film pause; wait 2000; volume 30; wait 2500; film play; wait 1500; volume 36; wait 2500; film pause; wait 1500; summon; wait 1500; film play; wait 1000; collapse; wait 1500; film off; fullscreen off; foreground none; wait 1500";

const BASIC: &str = "expand; wait 1500; page 1; wait 1200; page 2; wait 1200; page 0; wait 1200; collapse; wait 1500; repeat 3";
const PAGES_DEMO: &str = "content 0; expand; wait 1500; page 1; wait 1200; page 2; wait 1200; page 3; wait 1200; page 0; wait 600; content 1; wait 900; page 1; wait 200; content 2; wait 1300; collapse; wait 1500; repeat 3";
/// The highest content variant a `content` step may name.
const MAX_CONTENT: u64 = 3;
const BRIEF: &str = "wait 1500; volume 30; wait 2500; volume 32; wait 80; volume 34; wait 80; volume 36; wait 80; volume 38; wait 1900; volume 36; wait 2500; content 1; wait 2500";
const GAME: &str = "foreground demo.exe; fullscreen on; wait 4000; summon; wait 1500; collapse; wait 1500; fullscreen off; foreground none; repeat 3";
const GATE: &str = "wait 1500; rest on; wait 1500; rest off; wait 1500; rest on; wait 60; rest off; wait 1500; volume 30; wait 600; rest on; wait 2500; rest off; wait 2500; rest on; wait 400; expand; wait 1500; collapse; wait 100; rest on; wait 1500; rest off; wait 1500";
const INTERRUPT: &str = "expand; wait 200; collapse; wait 150; expand; wait 1500; page 1; wait 120; page 0; wait 1500; collapse; wait 100; expand; wait 1500; collapse; wait 1500; repeat 3";

/// A parsed step line: either a real step or the repeat count.
enum Parsed {
    Step(DemoStep),
    Repeat(u32),
}

fn parse_step(text: &str) -> Result<Parsed, DemoError> {
    let mut words = text.split_whitespace();
    let name = words.next().unwrap_or_default();
    let arg = words.next();
    let extra = words.next().is_some();
    let number = |arg: Option<&str>| -> Result<u64, DemoError> {
        match arg {
            Some(a) if !extra => a
                .parse()
                .map_err(|_| DemoError::BadNumber(text.to_string())),
            _ => Err(DemoError::BadNumber(text.to_string())),
        }
    };
    match name {
        "expand" | "collapse" | "leave" | "summon" if arg.is_some() => {
            Err(DemoError::UnknownStep(text.to_string()))
        }
        "expand" => Ok(Parsed::Step(DemoStep::Expand)),
        "collapse" => Ok(Parsed::Step(DemoStep::Collapse)),
        "leave" => Ok(Parsed::Step(DemoStep::Leave)),
        "summon" => Ok(Parsed::Step(DemoStep::Summon)),
        "fullscreen" | "foreground" | "quns" | "rest" | "film" => {
            parse_game_step(name, arg, extra, text)
        }
        "page" => {
            let index = usize::try_from(number(arg)?)
                .map_err(|_| DemoError::PageOutOfRange(text.to_string()))?;
            if index < PAGES.len() {
                Ok(Parsed::Step(DemoStep::Page(index)))
            } else {
                Err(DemoError::PageOutOfRange(text.to_string()))
            }
        }
        "content" => match number(arg)? {
            n if n <= MAX_CONTENT => Ok(Parsed::Step(DemoStep::Content(
                u8::try_from(n).map_err(|_| DemoError::BadNumber(text.to_string()))?,
            ))),
            _ => Err(DemoError::BadNumber(text.to_string())),
        },
        "volume" => match number(arg)? {
            n if n <= 100 => Ok(Parsed::Step(DemoStep::Volume(
                u8::try_from(n).map_err(|_| DemoError::BadNumber(text.to_string()))?,
            ))),
            _ => Err(DemoError::BadNumber(text.to_string())),
        },
        "wait" => Ok(Parsed::Step(DemoStep::Wait(number(arg)?))),
        "delay" => u32::try_from(number(arg)?)
            .map(|ms| Parsed::Step(DemoStep::Delay(ms)))
            .map_err(|_| DemoError::BadNumber(text.to_string())),
        "restdelay" => u32::try_from(number(arg)?)
            .map(|ms| Parsed::Step(DemoStep::RestDelay(ms)))
            .map_err(|_| DemoError::BadNumber(text.to_string())),
        "repeat" => match u32::try_from(number(arg)?) {
            Ok(n) if n >= 1 => Ok(Parsed::Repeat(n)),
            _ => Err(DemoError::BadNumber(text.to_string())),
        },
        _ => Err(DemoError::UnknownStep(text.to_string())),
    }
}

/// The game-mode steps: `fullscreen on|off`, `foreground <exe>|none`, `quns clear|d3d|busy` and
/// the gate's `rest on|off`, and film mode's `film play|pause|off`.
fn parse_game_step(
    name: &str,
    arg: Option<&str>,
    extra: bool,
    text: &str,
) -> Result<Parsed, DemoError> {
    let bad = || DemoError::UnknownStep(text.to_string());
    let arg = arg.filter(|_| !extra).ok_or_else(bad)?;
    let step = match (name, arg) {
        ("fullscreen", "on") => DemoStep::Fullscreen(true),
        ("fullscreen", "off") => DemoStep::Fullscreen(false),
        ("rest", "on") => DemoStep::Rest(true),
        ("rest", "off") => DemoStep::Rest(false),
        ("film", "play") => DemoStep::Film(FilmStep::Play),
        ("film", "pause") => DemoStep::Film(FilmStep::Pause),
        ("film", "off") => DemoStep::Film(FilmStep::Off),
        ("foreground", "none") => DemoStep::Foreground(None),
        ("foreground", exe) => DemoStep::Foreground(Some(exe.to_lowercase())),
        ("quns", "clear") => DemoStep::Quns(Quns::Clear),
        ("quns", "d3d") => DemoStep::Quns(Quns::D3dFullscreen),
        ("quns", "busy") => DemoStep::Quns(Quns::Busy),
        _ => return Err(bad()),
    };
    Ok(Parsed::Step(step))
}

impl DemoScript {
    /// Parses `step; step; ...`. Whitespace is trimmed, empty steps are ignored and `repeat N`
    /// may only be the last step (default 1).
    ///
    /// # Errors
    /// Returns a [`DemoError`] naming the first offending step.
    pub fn parse(text: &str) -> Result<Self, DemoError> {
        let mut steps = Vec::new();
        let mut repeat = None;
        for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            if repeat.is_some() {
                return Err(DemoError::RepeatNotLast(part.to_string()));
            }
            match parse_step(part)? {
                Parsed::Step(step) => steps.push(step),
                Parsed::Repeat(n) => repeat = Some(n),
            }
        }
        Ok(Self {
            steps,
            repeat: repeat.unwrap_or(1),
        })
    }

    /// The built-in script with this name, if there is one.
    #[must_use]
    pub fn builtin(name: &str) -> Option<Self> {
        match name {
            "basic" => Self::parse(BASIC).ok(),
            "pages" => Self::parse(PAGES_DEMO).ok(),
            "interrupt" => Self::parse(INTERRUPT).ok(),
            "game" => Self::parse(GAME).ok(),
            "brief" => Self::parse(BRIEF).ok(),
            "gate" => Self::parse(GATE).ok(),
            "film" => Self::parse(FILM).ok(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
