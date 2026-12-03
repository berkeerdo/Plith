use super::*;

fn out(n: usize) -> Output {
    Output {
        id: format!("id{n}"),
        label: format!("A{n}"),
    }
}

fn many(count: usize) -> Vec<Output> {
    (1..=count).map(out).collect()
}

fn ids(stations: &Stations) -> Vec<String> {
    stations
        .items
        .iter()
        .map(|s| match &s.target {
            Target::Default => "default".to_string(),
            Target::Output(o) => o.id.clone(),
        })
        .collect()
}

#[test]
fn default_comes_first_and_is_current_without_an_own_route() {
    let s = choose(&many(2), None);
    assert_eq!(ids(&s), ["default", "id1", "id2"]);
    assert!(s.items[0].current);
    assert!(!s.items[1].current && !s.items[2].current);
    assert!(!s.more);
}

#[test]
fn the_routed_output_is_current_and_default_is_not() {
    let s = choose(&many(2), Some("id2"));
    assert!(!s.items[0].current);
    assert!(s.items[2].current);
}

#[test]
fn current_matches_ignoring_case() {
    let s = choose(&many(2), Some("ID1"));
    assert!(s.items[1].current);
}

#[test]
fn three_outputs_fit_with_no_more_word() {
    let s = choose(&many(3), None);
    assert_eq!(s.items.len(), 4);
    assert!(!s.more);
}

#[test]
fn a_fourth_output_is_cut_and_adds_the_more_word() {
    let s = choose(&many(5), None);
    assert_eq!(ids(&s), ["default", "id1", "id2", "id3"]);
    assert!(s.more);
}

#[test]
fn the_current_output_never_falls_off() {
    let s = choose(&many(5), Some("id5"));
    assert_eq!(ids(&s), ["default", "id1", "id2", "id5"]);
    assert!(s.items[3].current);
    assert!(s.more);
}

#[test]
fn no_outputs_leave_only_the_default_station() {
    let s = choose(&[], None);
    assert_eq!(ids(&s), ["default"]);
}

#[test]
fn a_route_to_an_output_that_is_gone_marks_nothing() {
    let s = choose(&many(2), Some("gone"));
    assert!(s.items.iter().all(|i| !i.current));
}

#[test]
fn readback_compares_ids_ignoring_case_and_defaults() {
    assert!(readback_matches(None, None));
    assert!(readback_matches(Some("{A}"), Some("{a}")));
    assert!(!readback_matches(Some("{a}"), None));
    assert!(!readback_matches(None, Some("{a}")));
    assert!(!readback_matches(Some("{a}"), Some("{b}")));
}
