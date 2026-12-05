//! Settings changed while running: the language, the idle look and the welcome view follow at
//! once, without a collapse or a page change.

use super::{Armed, Dirty, Feed, PAGE_COUNT, WeatherLink, wanted};
use crate::app::idle_facts::PlaySaver;
use plith_core::lang::Lang;
use plith_core::pages::PageId;
use plith_core::plays::PlayLog;
use plith_core::scene::{Scene, SceneMailbox};
use plith_core::settings::Settings;
use plith_core::settings::change::Effects;

impl Feed {
    /// Takes `settings` and `lang` (resolved by the caller) and rebuilds what `effects` names:
    /// every page and the pill for a language switch, the welcome view and the pill otherwise,
    /// plus whatever the new idle facts changed. The scene's page and expansion stay; a closed
    /// island rebuilds the pill now and the pages when it opens (G2). The OSD word follows on
    /// the next level, which reads the feed's language. A weather change (on, off, place)
    /// drops the held forecast: no temperature shows until the next fetch.
    pub fn apply_settings(
        &mut self,
        settings: &Settings,
        lang: Lang,
        effects: Effects,
        mailbox: &SceneMailbox,
    ) {
        self.lang = lang;
        let look_before = self.look();
        if let Some(idle) = self.idle.as_mut() {
            idle.set_settings(settings.clone());
            idle.set_lang(lang);
            if effects.weather {
                idle.clear_forecast();
            }
        }
        // A new look ends the brief: the rest shape below is the new look's own.
        if self.look() != look_before {
            self.forget_brief();
        }
        if let Some(idle) = self
            .idle
            .as_ref()
            .filter(|idle| Some(idle.look()) != look_before)
        {
            let rest = idle.rest();
            let _ = mailbox.update(|scene| Scene { rest, ..scene });
        }
        let named = if effects.lang {
            Dirty {
                pages: [true; PAGE_COUNT],
                pill: true,
            }
        } else {
            let mut dirty = Dirty {
                pill: effects.pill,
                ..Dirty::default()
            };
            dirty.pages[PageId::Welcome.index()] = effects.welcome;
            dirty
        };
        let dirty = named.union(self.refresh_idle());
        self.apply(dirty, mailbox);
        self.sync_timers(mailbox);
    }

    /// Plays turned on while running: loads the saved log and its saver through `load` when
    /// the idle model has none yet (the run started with plays off). Call it before
    /// [`Self::apply_settings`], which rebuilds the views.
    pub fn enable_plays(&mut self, load: impl FnOnce() -> (PlayLog, PlaySaver)) {
        if let Some(idle) = self.idle.as_mut() {
            idle.enable_plays(load);
        }
    }

    /// The drawn pack's bottom strip height changed (a theme switch): every page is rebuilt to
    /// keep clear of it. The same value changes nothing.
    pub fn set_reserve_bottom(&mut self, reserve: f64, mailbox: &SceneMailbox) {
        if (self.reserve_bottom - reserve).abs() < f64::EPSILON {
            return;
        }
        self.reserve_bottom = reserve;
        let all = Dirty {
            pages: [true; PAGE_COUNT],
            pill: false,
        };
        self.apply(all, mailbox);
    }

    /// The settings window opened or closed. While it is open the minute clock runs for every
    /// look and island state, so its pill previews (the Karot clock) follow the time.
    pub fn set_sheet_open(&mut self, open: bool, mailbox: &SceneMailbox) {
        self.sheet_open = open;
        self.sync_timers(mailbox);
    }

    /// The timers this feed wants for `scene`: [`wanted`], plus the clock while the settings
    /// window is open.
    pub(super) fn want(&self, scene: &Scene) -> Armed {
        let mut armed = wanted(scene, self.look());
        armed.clock |= self.sheet_open;
        armed
    }

    /// Takes the weather link out, to reconfigure, stop or replace it.
    pub fn take_weather(&mut self) -> Option<WeatherLink> {
        self.weather.take()
    }
}

#[cfg(test)]
mod tests;
