#![allow(clippy::float_cmp)]
use super::super::{MediaFacts, media_page_with};
use super::*;
use crate::app_route::stations::Output;
use crate::lang::{Lang, Text, text as word};
use crate::pages::{Action, hit};

fn out(n: usize) -> Output {
    Output {
        id: format!("id{n}"),
        label: format!("A{n} \u{b7} DEV"),
    }
}

fn facts(outputs: usize, current: Option<&str>) -> MediaFacts {
    MediaFacts {
        has_session: true,
        source_name: "Spotify".into(),
        title: "Song".into(),
        playing: true,
        output: Some("A1 \u{b7} DEV".into()),
        route: RouteFacts {
            available: true,
            found: true,
            current: current.map(str::to_string),
            outputs: (1..=outputs).map(out).collect(),
        },
        ..MediaFacts::default()
    }
}

fn texts(page: &crate::pages::PageBuild) -> Vec<String> {
    page.list
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn actions(page: &crate::pages::PageBuild) -> Vec<Action> {
    page.targets.iter().map(|t| t.action.clone()).collect()
}

#[test]
fn closed_picker_keeps_the_page_height_and_adds_one_trigger() {
    let page = media_page_with(&facts(2, None), RoutePick::Closed, "21:47", Lang::Tr);
    assert_eq!(page.list.size.1, 232.0);
    assert!(actions(&page).contains(&Action::RoutePicker));
    assert!(
        !actions(&page)
            .iter()
            .any(|a| matches!(a, Action::RouteTo(_)))
    );
}

#[test]
fn unavailable_routing_has_no_trigger() {
    let mut f = facts(2, None);
    f.route.available = false;
    let page = media_page_with(&f, RoutePick::Closed, "21:47", Lang::Tr);
    assert!(!actions(&page).contains(&Action::RoutePicker));
}

#[test]
fn the_empty_page_has_no_trigger() {
    let mut f = facts(2, None);
    f.has_session = false;
    let page = media_page_with(&f, RoutePick::Closed, "21:47", Lang::Tr);
    assert!(!actions(&page).contains(&Action::RoutePicker));
}

#[test]
fn open_picker_grows_the_page_and_lists_the_stations() {
    let page = media_page_with(&facts(2, None), RoutePick::Open, "21:47", Lang::Tr);
    assert_eq!(page.list.size.1, 232.0 + PICK_EXTRA);
    assert_eq!(page.shape.height, 232.0 + PICK_EXTRA);
    let routes: Vec<_> = actions(&page)
        .into_iter()
        .filter(|a| matches!(a, Action::RouteTo(_)))
        .collect();
    assert_eq!(
        routes,
        vec![
            Action::RouteTo(None),
            Action::RouteTo(Some("id1".into())),
            Action::RouteTo(Some("id2".into())),
        ]
    );
    let words = texts(&page);
    assert!(words.contains(&word(Text::DefaultCaption, Lang::Tr).to_string()));
    assert!(words.contains(&"A2 \u{b7} DEV".to_string()));
}

#[test]
fn the_current_station_is_filled_the_others_hollow() {
    let page = media_page_with(&facts(2, Some("id2")), RoutePick::Open, "21:47", Lang::Tr);
    let marks: Vec<StationMark> = page
        .list
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Station { y, mark, .. } if *y > 200.0 => Some(*mark),
            _ => None,
        })
        .collect();
    assert_eq!(
        marks,
        vec![
            StationMark::Hollow,
            StationMark::Hollow,
            StationMark::Filled
        ]
    );
}

#[test]
fn many_outputs_add_the_more_word_that_opens_the_mixer() {
    let page = media_page_with(&facts(5, None), RoutePick::Open, "21:47", Lang::Tr);
    assert!(texts(&page).contains(&word(Text::RouteMore, Lang::Tr).to_string()));
    assert!(actions(&page).contains(&Action::OpenMixerSettings));
    let stations = actions(&page)
        .iter()
        .filter(|a| matches!(a, Action::RouteTo(_)))
        .count();
    assert_eq!(stations, 4);
}

#[test]
fn a_failed_route_shows_the_caption_and_keeps_the_stations() {
    let page = media_page_with(&facts(2, None), RoutePick::Failed, "21:47", Lang::Tr);
    assert!(texts(&page).contains(&word(Text::RouteUnchanged, Lang::Tr).to_string()));
    assert!(actions(&page).contains(&Action::RouteTo(None)));
}

#[test]
fn a_refused_route_shows_only_the_failure_caption() {
    let mut f = facts(2, None);
    f.route.available = false;
    let page = media_page_with(&f, RoutePick::Failed, "21:47", Lang::Tr);
    assert!(texts(&page).contains(&word(Text::RouteUnchanged, Lang::Tr).to_string()));
    assert!(
        !actions(&page)
            .iter()
            .any(|a| matches!(a, Action::RouteTo(_) | Action::RoutePicker))
    );
    assert_eq!(page.list.size.1, 232.0 + PICK_EXTRA);
    let open = media_page_with(&f, RoutePick::Open, "21:47", Lang::Tr);
    assert_eq!(open.list.size.1, 232.0);
    assert!(!texts(&open).contains(&word(Text::RouteUnchanged, Lang::Tr).to_string()));
}

fn top_of(page: &crate::pages::PageBuild, wanted: &str) -> Option<f64> {
    page.list.nodes.iter().find_map(|n| match n {
        Node::Text { rect, text, .. } if &**text == wanted => Some(rect.y),
        _ => None,
    })
}

#[test]
fn a_refused_route_puts_its_caption_on_the_first_row() {
    let mut refused = facts(2, None);
    refused.route.available = false;
    let failed = media_page_with(&refused, RoutePick::Failed, "21:47", Lang::Tr);
    let mut no_app = facts(2, None);
    no_app.route.found = false;
    let empty = media_page_with(&no_app, RoutePick::Open, "21:47", Lang::Tr);
    let unchanged = top_of(&failed, word(Text::RouteUnchanged, Lang::Tr));
    assert!(unchanged.is_some());
    assert_eq!(unchanged, top_of(&empty, word(Text::RouteNoApp, Lang::Tr)));
}

#[test]
fn station_names_sit_under_the_branch_line() {
    let page = media_page_with(&facts(2, None), RoutePick::Failed, "21:47", Lang::Tr);
    let row = page
        .list
        .nodes
        .iter()
        .find_map(|n| match n {
            Node::Station { y, .. } if *y > 200.0 => Some(*y),
            _ => None,
        })
        .expect("a station on the branch");
    let name = top_of(&page, "A2 \u{b7} DEV").expect("a station name");
    assert!(name >= row + 4.0, "name top {name} on the line at {row}");
    let caption = top_of(&page, word(Text::RouteUnchanged, Lang::Tr)).expect("caption");
    assert!(
        caption >= name + 12.0,
        "caption {caption} over the names at {name}"
    );
    assert!(caption + 12.0 <= page.list.size.1, "caption below the page");
}

#[test]
fn no_audio_session_shows_only_the_no_app_caption() {
    let mut f = facts(2, None);
    f.route.found = false;
    let page = media_page_with(&f, RoutePick::Open, "21:47", Lang::Tr);
    assert!(texts(&page).contains(&word(Text::RouteNoApp, Lang::Tr).to_string()));
    assert!(
        !actions(&page)
            .iter()
            .any(|a| matches!(a, Action::RouteTo(_)))
    );
}

#[test]
fn captions_exist_in_every_language() {
    for lang in Lang::ALL {
        let mut f = facts(2, None);
        f.route.found = false;
        let page = media_page_with(&f, RoutePick::Open, "21:47", lang);
        assert!(texts(&page).contains(&word(Text::RouteNoApp, lang).to_string()));
        let page = media_page_with(&facts(2, None), RoutePick::Failed, "21:47", lang);
        assert!(texts(&page).contains(&word(Text::RouteUnchanged, lang).to_string()));
    }
}

#[test]
fn a_click_on_the_output_text_opens_the_picker() {
    let page = media_page_with(&facts(2, None), RoutePick::Closed, "21:47", Lang::Tr);
    assert_eq!(hit(&page.targets, 430.0, 196.0), Some(Action::RoutePicker));
}

#[test]
fn a_click_on_a_station_cell_routes_there() {
    let page = media_page_with(&facts(2, None), RoutePick::Open, "21:47", Lang::Tr);
    // Cell 1 spans x 142..254 at the branch row y 222.
    assert_eq!(
        hit(&page.targets, 190.0, 222.0),
        Some(Action::RouteTo(Some("id1".into())))
    );
}

#[test]
fn a_reading_for_another_source_says_nothing() {
    let route = route_facts(
        true,
        ("Old.exe", true, Some("id1")),
        "Spotify.exe",
        vec![out(1)],
    );
    assert!(route.available);
    assert!(!route.found);
    assert_eq!(route.current, None);
}

#[test]
fn a_fresh_reading_keeps_found_and_current() {
    let route = route_facts(
        true,
        ("Spotify.exe", true, Some("id1")),
        "Spotify.exe",
        vec![out(1)],
    );
    assert!(route.found);
    assert_eq!(route.current.as_deref(), Some("id1"));
}

#[test]
fn no_media_source_is_never_fresh() {
    let route = route_facts(true, ("", true, None), "", vec![]);
    assert!(!route.found);
}

#[test]
fn the_route_text_names_the_apps_own_output_else_the_default() {
    let mut f = facts(2, Some("id2"));
    assert_eq!(
        route_output_text(&f.route, Some("DEFAULT".into())).as_deref(),
        Some("A2 \u{b7} DEV")
    );
    f.route.current = None;
    assert_eq!(
        route_output_text(&f.route, Some("DEFAULT".into())).as_deref(),
        Some("DEFAULT")
    );
    f.route.current = Some("gone".into());
    assert_eq!(route_output_text(&f.route, None), None);
}

fn filled_stations(page: &crate::pages::PageBuild) -> usize {
    page.list
        .nodes
        .iter()
        .filter(|n| {
            // Only the branch row (below the route row); the route itself has its own stations.
            matches!(
                n,
                Node::Station {
                    y,
                    mark: StationMark::Filled,
                    ..
                } if *y > 200.0
            )
        })
        .count()
}

#[test]
fn route_gone_means_a_routed_output_that_is_not_active() {
    assert!(route_gone(&facts(2, Some("id9")).route));
    assert!(!route_gone(&facts(2, None).route));
    assert!(!route_gone(&facts(2, Some("ID2")).route));
    let mut f = facts(2, Some("id9"));
    f.route.found = false;
    assert!(!route_gone(&f.route));
}

#[test]
fn a_gone_route_says_so_and_offers_the_default() {
    let f = facts(2, Some("id9"));
    let page = media_page_with(&f, RoutePick::Open, "21:47", Lang::Tr);
    assert!(texts(&page).contains(&word(Text::RouteGone, Lang::Tr).to_string()));
    assert_eq!(filled_stations(&page), 0);
    assert!(actions(&page).contains(&Action::RouteTo(None)));
    let failed = media_page_with(&f, RoutePick::Failed, "21:47", Lang::Tr);
    assert!(texts(&failed).contains(&word(Text::RouteUnchanged, Lang::Tr).to_string()));
    assert!(!texts(&failed).contains(&word(Text::RouteGone, Lang::Tr).to_string()));
}

#[test]
fn a_gone_route_names_the_default_output() {
    let f = facts(2, Some("id9"));
    assert_eq!(
        route_output_text(&f.route, Some("A1 \u{b7} DEF".into())).as_deref(),
        Some("A1 \u{b7} DEF")
    );
}
