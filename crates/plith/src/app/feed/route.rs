//! The media page's output picker on the feed: opening and closing it, the click on a station
//! and the result of the write.

use super::Feed;
use crate::pages::Dirty;
use plith_core::pages::PageId;
use plith_core::pages::media::RoutePick;
use plith_core::scene::SceneMailbox;

impl Feed {
    /// The picker's state (tests read it; the pages read the field).
    #[cfg(test)]
    #[must_use]
    pub fn route_pick(&self) -> RoutePick {
        self.route_pick
    }

    /// Sets the picker's state and rebuilds the media page when it changed.
    pub fn set_route_pick(&mut self, pick: RoutePick, mailbox: &SceneMailbox) {
        if self.route_pick != pick {
            self.route_pick = pick;
            self.rebuild(Dirty::page(PageId::Media), mailbox);
        }
    }

    /// The island now shows `page` (a page turn or an opening). On the media page the route is
    /// asked again: a route changed in Windows' mixer, or an app whose session appeared after
    /// the last ask, would else leave the route text stale.
    pub fn page_shown(&mut self, page: PageId) {
        if page == PageId::Media {
            self.services.refresh_route();
        }
    }

    /// A click on the route's output: opens the picker (asking the service again, so the
    /// stations match what Windows says now), or closes it.
    pub fn toggle_route_pick(&mut self, mailbox: &SceneMailbox) {
        if self.route_pick.is_open() {
            self.set_route_pick(RoutePick::Closed, mailbox);
        } else {
            self.services.refresh_route();
            self.set_route_pick(RoutePick::Open, mailbox);
        }
    }

    /// A click on a station: routes the playing app. The picker stays open until the result
    /// arrives; a station click while the picker is closed does nothing.
    pub fn route_to(&mut self, endpoint_id: Option<String>, mailbox: &SceneMailbox) {
        if !self.route_pick.is_open() {
            return;
        }
        self.services.route_app(endpoint_id);
        // The caption of an earlier failure ends with the new try.
        self.set_route_pick(RoutePick::Open, mailbox);
    }

    /// Takes a finished route write: a route that took leaves pick mode, one that did not keeps
    /// it with the failure caption. Returns what to rebuild, so the caller publishes the new
    /// picker state and the facts the write changed in one rebuild.
    pub(super) fn take_route_result(&mut self) -> Dirty {
        let Some(took) = self.services.take_route_result() else {
            return Dirty::default();
        };
        let next = if took {
            RoutePick::Closed
        } else {
            RoutePick::Failed
        };
        if !self.route_pick.is_open() || self.route_pick == next {
            return Dirty::default();
        }
        self.route_pick = next;
        Dirty::page(PageId::Media)
    }
}

/// Opens the Windows volume mixer, where every app's output can be set by hand.
pub fn open_volume_mixer() {
    let _ = std::process::Command::new("explorer.exe")
        .arg("ms-settings:apps-volume")
        .spawn();
}

#[cfg(test)]
mod tests;
