//! The one constants table: island shapes and surface sizing (all DIP). Colours live in `theme`.

use crate::geometry::IslandShape;
use crate::pages::PAGE_COUNT;

/// The collapsed island.
pub const REST: IslandShape = IslandShape {
    width: 200.0,
    height: 32.0,
    radius: 16.0,
};

/// The collapsed island briefly widened to show a change (volume, track, output).
pub const BRIEF: IslandShape = IslandShape {
    width: 300.0,
    height: 32.0,
    radius: 16.0,
};

/// `REST` once the pointer has rested on it and a click would open the island: a little larger,
/// so the user can see the island is ready.
pub const REST_READY: IslandShape = IslandShape {
    width: 208.0,
    height: 34.0,
    radius: 17.0,
};

/// `BRIEF` in the ready state.
pub const BRIEF_READY: IslandShape = IslandShape {
    width: 308.0,
    height: 34.0,
    radius: 17.0,
};

/// True for the pill shapes: `REST`, `BRIEF` and their ready twins.
#[must_use]
pub fn is_pill(s: IslandShape) -> bool {
    s == REST || s == BRIEF || s == REST_READY || s == BRIEF_READY
}

/// The plain twin of a ready shape; any other shape comes back unchanged.
#[must_use]
pub fn plain(s: IslandShape) -> IslandShape {
    if s == REST_READY {
        REST
    } else if s == BRIEF_READY {
        BRIEF
    } else if s == REST_HIDDEN_READY {
        REST_HIDDEN
    } else {
        s
    }
}

/// `REST_HIDDEN` in the ready state: the sliver grows a little, still no rounding.
pub const REST_HIDDEN_READY: IslandShape = IslandShape {
    width: 200.0,
    height: 8.0,
    radius: 0.0,
};

/// The collapsed island when the look is `Hidden`: a 3 DIP sliver, no rounding.
pub const REST_HIDDEN: IslandShape = IslandShape {
    width: 200.0,
    height: 3.0,
    radius: 0.0,
};

/// Where the OSD helper's brief grows from and shrinks back to: the Hidden sliver with no height,
/// since over a game no sliver is on screen.
pub const SEAL_REST: IslandShape = IslandShape {
    width: 200.0,
    height: 0.0,
    radius: 0.0,
};

/// The pages: audio, media, shelf, system, the welcome view and the quick page. These are
/// pre-feed defaults
/// only: the feed publishes the shapes of the built pages at once (`pages::*::*_page().shape`).
pub const PAGES: [IslandShape; PAGE_COUNT] = [
    IslandShape {
        width: 620.0,
        height: 300.0,
        radius: 24.0,
    },
    IslandShape {
        width: 620.0,
        height: 232.0,
        radius: 24.0,
    },
    IslandShape {
        width: 620.0,
        height: 170.0,
        radius: 24.0,
    },
    IslandShape {
        width: 620.0,
        height: 178.0,
        radius: 24.0,
    },
    WELCOME,
    QUICK,
];

/// The welcome view, the fifth page: the island's opening view, with no tab.
pub const WELCOME: IslandShape = IslandShape {
    width: 620.0,
    height: 232.0,
    radius: 24.0,
};

/// The widest page, in DIP; the surface is sized for it.
pub const PAGE_MAX_WIDTH: f64 = 620.0;
/// The tallest page the surface has room for, in DIP.
pub const PAGE_MAX_HEIGHT: f64 = 420.0;

/// Gap between the monitor top and the island, in DIP: zero, the island is flush with the top.
pub const TOP_GAP: f64 = 0.0;
/// Empty margin around the largest page on the surface, in DIP.
pub const SURFACE_MARGIN: f64 = 20.0;
/// Room reserved for spring overshoot, as a factor of the page size.
pub const OVERSHOOT: f64 = 1.05;

/// The quick settings page behind the gear mark: the tab row, the closed island caption, six look
/// previews, a rule and one row that opens the settings window.
pub const QUICK: IslandShape = IslandShape {
    width: 620.0,
    height: 208.0,
    radius: 24.0,
};

#[cfg(test)]
mod tests;
