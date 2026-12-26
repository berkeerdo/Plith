use super::*;

#[test]
fn ready_pills_are_pills_and_hidden_ones_are_not() {
    assert!(is_pill(REST) && is_pill(BRIEF));
    assert!(is_pill(REST_READY) && is_pill(BRIEF_READY));
    assert!(!is_pill(REST_HIDDEN) && !is_pill(REST_HIDDEN_READY));
    assert!(!is_pill(PAGES[0]));
}

#[test]
fn plain_gives_the_ready_shapes_their_twin() {
    assert_eq!(plain(REST_READY), REST);
    assert_eq!(plain(BRIEF_READY), BRIEF);
    assert_eq!(plain(REST_HIDDEN_READY), REST_HIDDEN);
    assert_eq!(plain(REST), REST);
    assert_eq!(plain(BRIEF), BRIEF);
    assert_eq!(plain(REST_HIDDEN), REST_HIDDEN);
    assert_eq!(plain(PAGES[0]), PAGES[0]);
}

#[test]
fn ready_shapes_are_larger_than_their_twins() {
    for (ready, base) in [
        (REST_READY, REST),
        (BRIEF_READY, BRIEF),
        (REST_HIDDEN_READY, REST_HIDDEN),
    ] {
        assert!(ready.width > base.width || ready.height > base.height);
    }
}

#[test]
fn seal_rest_is_the_hidden_sliver_without_height() {
    assert_eq!(
        SEAL_REST,
        IslandShape {
            width: REST_HIDDEN.width,
            height: 0.0,
            radius: 0.0,
        }
    );
}
