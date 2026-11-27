//! The Windows accent the app follows: a watcher wakes the UI thread, the wake reads the value
//! and calls [`App::on_windows_accent`], which re-runs the theme path only when it changed.

use super::App;
use plith_core::theme::colour::Rgb;
use plith_core::theme::registry::{AccentPick, ThemeId};

/// Reads the Windows accent now; the watcher's `current`, or a fake in tests.
pub type AccentReader = Box<dyn Fn() -> Option<Rgb>>;

impl App {
    /// Starts following the Windows accent through `reader` (which also keeps its watcher
    /// alive); the first value is taken at once.
    pub fn attach_accent(&mut self, reader: AccentReader) {
        let first = reader();
        self.accent_reader = Some(reader);
        self.on_windows_accent(first);
    }

    /// On a wake: reads the accent again. `ColorValuesChanged` also fires for colours that are
    /// not the accent, so the seam below drops an unchanged value.
    pub(super) fn poll_accent(&mut self) {
        let value = self.accent_reader.as_ref().and_then(|read| read());
        if self.accent_reader.is_some() {
            self.on_windows_accent(value);
        }
    }

    /// The seam: stores the Windows accent and, when it moved, re-runs the theme path (resolve,
    /// paint, send, window). A near-neutral value falls back to the pack's colour in the solve.
    pub fn on_windows_accent(&mut self, value: Option<Rgb>) {
        if self.windows_accent == value {
            return;
        }
        self.windows_accent = value;
        if self.follows_windows() && self.relayout.is_some() {
            let resolved = self.resolved();
            let paint = self.theme_paint(&resolved);
            if let Some(relayout) = &self.relayout {
                relayout.set_theme(paint);
            }
        }
        self.refresh_sheet();
    }

    /// True when the drawn theme's accent pick is the Windows one.
    fn follows_windows(&self) -> bool {
        let id: &ThemeId = &self.settings.theme;
        matches!(self.settings.accents.get(id), Some(AccentPick::Windows))
    }
}

#[cfg(test)]
mod tests;
