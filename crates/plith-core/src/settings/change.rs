//! One edit of the settings and what it makes the running app redo.

use super::display::{CollapseDelay, OsdHold, RestDelay};
use super::parity::BrightnessStep;
use super::{
    FlyoutPref, HeadSlot, IdleLook, LangChoice, LocationMode, OpenOn, RunSpan, Settings, TempUnit,
};
use crate::hotkey::{Hotkey, HotkeyId};
use crate::theme::colour::Rgb;
use crate::theme::registry::{AccentPick, ThemeId};
use std::collections::BTreeMap;

/// One setting the window can change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingChange {
    /// The resting look.
    Look(IdleLook),
    /// The run chart span.
    Span(RunSpan),
    /// The welcome head slot.
    Head(HeadSlot),
    /// The plays chart on or off.
    Plays(bool),
    /// Weather on or off.
    Weather(bool),
    /// Where the weather location comes from.
    Location(LocationMode),
    /// The city, free text.
    City(String),
    /// The temperature unit.
    Unit(TempUnit),
    /// The page the island opens on.
    OpenOn(OpenOn),
    /// The interface language.
    Lang(LangChoice),
    /// The OSD on or off.
    Osd(bool),
    /// What to do with the Windows flyout.
    Flyout(FlyoutPref),
    /// The colour theme pack.
    Theme(ThemeId),
    /// The accent of a pack; `None` resets it to the pack's own.
    Accent(ThemeId, Option<AccentPick>),
    /// The floor colour of a pack; `None` resets it to the pack's own.
    Floor(ThemeId, Option<Rgb>),
    /// The daily update check on or off.
    UpdateCheck(bool),
    /// The pinned output device; an empty id unpins (the default output).
    Pin {
        /// The device id.
        id: String,
        /// The device name as last seen.
        name: String,
    },
    /// A hotkey; `None` unbinds it. A combination another hotkey holds moves here.
    Hotkey(HotkeyId, Option<Hotkey>),
    /// The brightness step.
    Step(BrightnessStep),
    /// The monitor for the island and the OSD; an empty path is the primary.
    Monitor {
        /// The device path.
        path: String,
        /// The monitor name as shown.
        name: String,
    },
    /// The collapse delay.
    Collapse(CollapseDelay),
    /// The rest before the collapsed pill takes clicks.
    Rest(RestDelay),
    /// The OSD hold.
    OsdHold(OsdHold),
    /// Whether track and output changes show as a brief.
    BriefMedia(bool),
    /// Lists the process when absent and takes it off when listed.
    GameToggle(String),
    /// Takes the process off the games list.
    GameRemove(String),
}

/// What a change makes the running app redo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent redo flags, any mix can be set
pub struct Effects {
    /// Rebuild the resting pill.
    pub pill: bool,
    /// Rebuild the welcome view.
    pub welcome: bool,
    /// Restart the weather service.
    pub weather: bool,
    /// Switch the interface language.
    pub lang: bool,
    /// Restart the OSD side.
    pub osd: bool,
    /// Switch the palette; the page bitmaps are redrawn in it.
    pub theme: bool,
    /// Start or stop the update check service.
    pub update: bool,
    /// Register the hotkeys again.
    pub hotkeys: bool,
    /// Send the pinned output to the volume display.
    pub pin: bool,
    /// The brightness step changed; nothing to redo, the value only needs saving.
    pub step: bool,
    /// Move the island to the chosen monitor.
    pub display: bool,
    /// The collapse delay changed; the next leave uses it, the value only needs saving.
    pub collapse: bool,
    /// The rest delay changed; the gate reads it per reading, the value only needs saving.
    pub rest: bool,
    /// Send the monitor and the hold to the OSD helper.
    pub osd_prefs: bool,
    /// The media brief switch changed; nothing to redo, the feed reads it from the settings it
    /// is handed.
    pub brief: bool,
    /// The games list changed; the foreground is classified again.
    pub games: bool,
}

/// Stores `new` in `slot` and returns whether it differed.
fn set<T: PartialEq>(slot: &mut T, new: T) -> bool {
    if *slot == new {
        return false;
    }
    *slot = new;
    true
}

/// Sets or removes the pick for `id` and returns whether the map changed.
fn set_pick<V: PartialEq + Copy>(
    map: &mut BTreeMap<ThemeId, V>,
    id: ThemeId,
    new: Option<V>,
) -> bool {
    match new {
        Some(v) => map.insert(id, v) != Some(v),
        None => map.remove(&id).is_some(),
    }
}

/// Applies `change` and returns the effects it needs; the default (nothing to redo) when the
/// value was already set. A look change reports only the pill: the quick page is the
/// controller's business.
pub fn apply_change(settings: &mut Settings, change: SettingChange) -> Effects {
    let mut effects = Effects::default();
    match change {
        SettingChange::Look(v) => effects.pill = set(&mut settings.look, v),
        SettingChange::Span(v) => effects.welcome = set(&mut settings.span, v),
        SettingChange::Head(v) => effects.welcome = set(&mut settings.head, v),
        SettingChange::Plays(v) => effects.welcome = set(&mut settings.plays, v),
        SettingChange::Unit(v) => {
            let changed = set(&mut settings.unit, v);
            effects.welcome = changed;
            effects.pill = changed;
        }
        SettingChange::OpenOn(v) => effects.welcome = set(&mut settings.open_on, v),
        SettingChange::Weather(v) => effects.weather = set(&mut settings.weather, v),
        SettingChange::Location(v) => effects.weather = set(&mut settings.location, v),
        SettingChange::City(v) => effects.weather = set(&mut settings.city, v),
        SettingChange::Lang(v) => effects.lang = set(&mut settings.lang, v),
        SettingChange::Osd(v) => effects.osd = set(&mut settings.osd, v),
        SettingChange::Flyout(v) => effects.osd = set(&mut settings.flyout, v),
        SettingChange::Theme(v) => effects.theme = set(&mut settings.theme, v),
        SettingChange::Accent(id, v) => effects.theme = set_pick(&mut settings.accents, id, v),
        SettingChange::Floor(id, v) => effects.theme = set_pick(&mut settings.floors, id, v),
        SettingChange::UpdateCheck(v) => effects.update = set(&mut settings.update_check, v),
        SettingChange::Pin { id, name } => {
            let p = &mut settings.parity;
            let changed = set(&mut p.pin_id, id) | set(&mut p.pin_name, name);
            effects.pin = changed;
        }
        SettingChange::Hotkey(id, v) => effects.hotkeys = settings.parity.set_hotkey(id, v),
        SettingChange::Step(v) => effects.step = set(&mut settings.parity.step, v),
        SettingChange::Monitor { path, name } => {
            let d = &mut settings.display;
            let changed = set(&mut d.monitor_path, path) | set(&mut d.monitor_name, name);
            effects.display = changed;
            effects.osd_prefs = changed;
        }
        SettingChange::Collapse(v) => effects.collapse = set(&mut settings.display.collapse, v),
        SettingChange::Rest(v) => effects.rest = set(&mut settings.display.rest, v),
        SettingChange::OsdHold(v) => effects.osd_prefs = set(&mut settings.display.osd_hold, v),
        SettingChange::BriefMedia(v) => effects.brief = set(&mut settings.display.brief_media, v),
        SettingChange::GameToggle(exe) => {
            let before = settings.games.contains(&exe);
            effects.games = before != settings.games.toggle(&exe);
        }
        SettingChange::GameRemove(exe) => {
            effects.games = settings.games.contains(&exe);
            settings.games.remove(&exe);
        }
    }
    effects
}

#[cfg(test)]
mod tests;
