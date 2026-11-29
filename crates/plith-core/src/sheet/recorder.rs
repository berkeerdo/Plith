//! The hotkey recorder: the state of an armed row and what each key does to it.
//!
//! Arming goes through the row's click or Enter as `SheetAction::Record`; the app then calls
//! [`arm`] and suspends the hotkeys. While `SheetView::recording` is set every key goes to
//! [`route`] first. A commit, a clear and a cancel all end recording and answer with
//! `KeyOutcome::Recorded`, so the app resumes the hotkeys on any of them. Losing focus is an app
//! event: it calls [`disarm`] and resumes.

use super::SheetView;
use super::keys::{KeyOutcome, SheetKey};
use crate::hotkey::{Hotkey, HotkeyId};
use crate::settings::change::SettingChange;

/// How the last registration of a hotkey went, as the row shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundRow {
    /// Registered.
    Ok,
    /// No combination is set.
    Unbound,
    /// Another app holds the combination.
    Taken,
    /// Registration failed for another reason.
    Failed,
}

/// What a key means to an armed recorder row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecorderOutcome {
    /// A valid combination: bind it.
    Commit(SettingChange),
    /// Delete or Backspace: unbind.
    Clear(SettingChange),
    /// Escape: leave the row as it was.
    Cancel,
    /// Not a combination: keep waiting.
    Ignore,
}

/// What `key` does to the armed row of `id`.
#[must_use]
pub fn on_key(id: HotkeyId, key: &SheetKey) -> RecorderOutcome {
    match key {
        SheetKey::Chord { mods, vk } => Hotkey::new(*mods, *vk)
            .map_or(RecorderOutcome::Ignore, |hotkey| {
                RecorderOutcome::Commit(SettingChange::Hotkey(id, Some(hotkey)))
            }),
        SheetKey::Escape => RecorderOutcome::Cancel,
        SheetKey::Delete | SheetKey::Backspace => {
            RecorderOutcome::Clear(SettingChange::Hotkey(id, None))
        }
        _ => RecorderOutcome::Ignore,
    }
}

/// Arms the row of `id`; the app suspends the hotkeys.
pub fn arm(view: &mut SheetView, id: HotkeyId) {
    view.recording = Some(id);
}

/// Ends recording without a change, as losing focus does; the app resumes the hotkeys.
pub fn disarm(view: &mut SheetView) {
    view.recording = None;
}

/// Routes a key to the armed row. Only called while `view.recording` is set; a key that is not
/// a combination, Escape, Delete or Backspace (Tab included) is ignored.
pub(super) fn route(view: &mut SheetView, key: &SheetKey) -> KeyOutcome {
    let Some(id) = view.recording else {
        return KeyOutcome::Nothing;
    };
    match on_key(id, key) {
        RecorderOutcome::Commit(change) | RecorderOutcome::Clear(change) => {
            disarm(view);
            KeyOutcome::Recorded(Some(change))
        }
        RecorderOutcome::Cancel => {
            disarm(view);
            KeyOutcome::Recorded(None)
        }
        RecorderOutcome::Ignore => KeyOutcome::Nothing,
    }
}

#[cfg(test)]
mod tests;
