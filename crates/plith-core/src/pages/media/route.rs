//! The output picker on the media page's route row: a click on the output opens pick mode in
//! place. Under the lit route a branch line carries one station per reachable output (mock
//! `ray-paneli.html:207-214`): `VARSAYILAN` first, then the outputs, the current one filled.

use super::super::kit::{line, rect, station, text};
use super::super::{Action, HitTarget, PAGE_W};
use super::ROUTE_X1;
use crate::app_route::stations::{Output, Stations, Target, choose};
use crate::draw::{Align, Ink, Node, StationMark, TextStyle};
use crate::lang::{Lang, Text, text as word};

/// The playing app's output route, as the services last read it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RouteFacts {
    /// Whether routing works on this machine this run (else the route stays read-only).
    pub available: bool,
    /// Whether the playing app has an audio session to route.
    pub found: bool,
    /// The endpoint id the app is routed to; `None` follows the Windows default.
    pub current: Option<String>,
    /// Every active render output.
    pub outputs: Vec<Output>,
}

/// The picker's state; it belongs to the UI, not to the facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RoutePick {
    /// Not picking.
    #[default]
    Closed,
    /// Picking: the stations are shown.
    Open,
    /// Picking, after a route that did not take: the caption `ÇIKIŞ DEĞİŞMEDİ` shows.
    Failed,
}

impl RoutePick {
    /// Whether the picker is shown.
    #[must_use]
    pub fn is_open(self) -> bool {
        self != RoutePick::Closed
    }
}

/// Extra page height while picking: the branch row, its names and the caption row.
pub(super) const PICK_EXTRA: f64 = 48.0;
/// Branch row offset below the route row.
const BRANCH_DY: f64 = 26.0;
/// Top of the station names below the branch line (a metro map: the line runs free, every name
/// hangs under its station).
const NAME_DY: f64 = 7.0;
/// Caption row offset below the route row.
const CAPTION_DY: f64 = 62.0;
/// Where the branch leaves the route (mock x 300).
const BRANCH_FROM_X: f64 = 300.0;
/// Width of one cell on the branch row and the x where the row starts.
const CELL_W: f64 = 112.0;
const CELL_X0: f64 = 30.0;
/// The caption row box (the no-app and unchanged words).
pub const CAPTION_W: f64 = PAGE_W - 60.0;
/// The box of the last word on the branch row, `RouteMore`.
pub const MORE_W: f64 = CELL_W - 10.0;

/// The route facts from a reading of the route service. A reading made for another source (the
/// track changed app before the service answered) says nothing about this one.
#[must_use]
pub fn route_facts(
    available: bool,
    reading: (&str, bool, Option<&str>),
    media_source: &str,
    outputs: Vec<Output>,
) -> RouteFacts {
    let (reading_source, found, current) = reading;
    let fresh = !media_source.is_empty() && reading_source == media_source;
    RouteFacts {
        available,
        found: fresh && found,
        current: current.filter(|_| fresh && found).map(str::to_owned),
        outputs,
    }
}

/// The text after the route's arrow: the output the app really plays on when it has its own,
/// else the Windows default.
#[must_use]
pub fn route_output_text(route: &RouteFacts, default_text: Option<String>) -> Option<String> {
    let own = route.current.as_deref().and_then(|id| {
        route
            .outputs
            .iter()
            .find(|o| o.id.eq_ignore_ascii_case(id))
            .map(|o| o.label.clone())
    });
    own.or(default_text)
}

/// Whether the app is routed to an output that is not active (unplugged): Windows then plays it
/// on the default output, and the picker says why no station is filled.
#[must_use]
pub fn route_gone(route: &RouteFacts) -> bool {
    route.found
        && route
            .current
            .as_deref()
            .is_some_and(|id| !route.outputs.iter().any(|o| o.id.eq_ignore_ascii_case(id)))
}

/// The click zone of the route's output: the text and the end station.
pub(super) fn trigger(y: f64) -> HitTarget {
    HitTarget {
        rect: rect(
            ROUTE_X1 - 8.0,
            y - 10.0,
            PAGE_W - 30.0 - ROUTE_X1 + 8.0,
            20.0,
        ),
        action: Action::RoutePicker,
    }
}

/// The stations the picker shows for `route`.
#[must_use]
pub fn stations_of(route: &RouteFacts) -> Stations {
    if route.found {
        choose(&route.outputs, route.current.as_deref())
    } else {
        Stations::default()
    }
}

/// The picker below the route row at `y`: branch, stations and captions, with their targets.
pub(super) fn pick_body(
    route: &RouteFacts,
    pick: RoutePick,
    y: f64,
    lang: Lang,
    nodes: &mut Vec<Node>,
    targets: &mut Vec<HitTarget>,
) {
    if !route.available {
        // A failed write ended routing for the run: no stations to offer, so the result takes
        // their row.
        nodes.push(unchanged_caption(y + BRANCH_DY, lang));
        return;
    }
    let row = y + BRANCH_DY;
    let stations = stations_of(route);
    if stations.items.is_empty() {
        nodes.push(text(
            rect(30.0, row - 6.0, CAPTION_W, 12.0),
            word(Text::RouteNoApp, lang),
            TextStyle::Label,
            Ink::Muted,
            Align::Start,
        ));
        return;
    }
    let cell = |i: usize| CELL_X0 + CELL_W * f64::from(u8::try_from(i).unwrap_or(0));
    let last = stations.items.len() - 1;
    nodes.push(line(
        vec![(BRANCH_FROM_X, y), (BRANCH_FROM_X + 16.0, row)],
        1.0,
        Ink::Track,
    ));
    nodes.push(line(
        vec![(cell(0) + 6.0, row), (cell(last) + 6.0, row)],
        1.0,
        Ink::Track,
    ));
    for (i, item) in stations.items.iter().enumerate() {
        let (mark, ink, text_ink) = if item.current {
            (StationMark::Filled, Ink::Flow, Ink::Ink)
        } else {
            (StationMark::Hollow, Ink::Faint, Ink::Faint)
        };
        nodes.push(station(cell(i) + 6.0, row, mark, ink));
        let label = match &item.target {
            Target::Default => word(Text::DefaultCaption, lang),
            Target::Output(output) => output.label.as_str(),
        };
        nodes.push(text(
            rect(cell(i), row + NAME_DY, CELL_W - 10.0, 12.0),
            label,
            TextStyle::Label,
            text_ink,
            Align::Start,
        ));
        let to = match &item.target {
            Target::Default => None,
            Target::Output(output) => Some(output.id.clone()),
        };
        targets.push(HitTarget {
            rect: rect(cell(i), row - 10.0, CELL_W, 30.0),
            action: Action::RouteTo(to),
        });
    }
    if stations.more {
        let i = stations.items.len();
        nodes.push(text(
            rect(cell(i), row + NAME_DY, MORE_W, 12.0),
            word(Text::RouteMore, lang),
            TextStyle::Label,
            Ink::Muted,
            Align::Start,
        ));
        targets.push(HitTarget {
            rect: rect(cell(i), row - 10.0, CELL_W, 30.0),
            action: Action::OpenMixerSettings,
        });
    }
    if pick == RoutePick::Failed {
        nodes.push(unchanged_caption(y + CAPTION_DY, lang));
    } else if route_gone(route) {
        nodes.push(text(
            rect(30.0, y + CAPTION_DY - 6.0, CAPTION_W, 12.0),
            word(Text::RouteGone, lang),
            TextStyle::Label,
            Ink::Muted,
            Align::Start,
        ));
    }
}

/// The caption `ÇIKIŞ DEĞİŞMEDİ` centred on the row at `row`.
fn unchanged_caption(row: f64, lang: Lang) -> Node {
    text(
        rect(30.0, row - 6.0, CAPTION_W, 12.0),
        word(Text::RouteUnchanged, lang),
        TextStyle::Label,
        Ink::Ink,
        Align::Start,
    )
}

#[cfg(test)]
mod tests;
