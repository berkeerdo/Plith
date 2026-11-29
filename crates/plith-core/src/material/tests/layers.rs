//! Firn's `layers`: three bands drop 10 DIP into place from progress 0.40, 0.55 and 0.70, each
//! over 0.20 of progress.

use super::staged::{EPS, at, check_collapse_mid_expand, check_page_switch, expanded};
use super::staged::{check_reopen, check_rest};
use super::*;

const SIG: Signature = Signature::Layers;

#[test]
fn at_rest_open_and_collapsed() {
    check_rest(SIG);
    let open = MaterialLayers::open(SIG);
    assert!(
        open.overlays[..3]
            .iter()
            .all(|o| o.alpha == 1.0 && o.dy == 0.0)
    );
    let shut = MaterialLayers::collapsed(SIG);
    assert!(
        shut.overlays[..3]
            .iter()
            .all(|o| o.alpha == 0.0 && o.dy == -10.0)
    );
}

#[test]
fn in_order_at_listed_progress() {
    let mut m = expanded(SIG);
    let l = at(&mut m, 1.0, 0.39);
    assert!(
        l.overlays.iter().all(|o| o.alpha == 0.0),
        "nothing before 0.40"
    );
    let l = at(&mut m, 2.0, 0.50);
    assert!((l.overlays[0].alpha - 0.5).abs() < EPS);
    assert!((l.overlays[0].dy + 5.0).abs() < 1e-6, "half way down");
    assert_eq!(l.overlays[1].alpha, 0.0, "band 2 waits for 0.55");
    let l = at(&mut m, 3.0, 0.65);
    assert_eq!(
        l.overlays[0],
        Overlay {
            alpha: 1.0,
            dy: 0.0
        }
    );
    assert!((l.overlays[1].alpha - 0.5).abs() < EPS);
    assert_eq!(l.overlays[2].alpha, 0.0, "band 3 waits for 0.70");
    assert!(!m.content_gate(), "the gate waits for the last band");
    let l = at(&mut m, 4.0, 0.90);
    assert!(
        l.overlays[..3]
            .iter()
            .all(|o| o.alpha == 1.0 && o.dy == 0.0)
    );
    assert!(m.content_gate());
}

#[test]
fn collapse_mid_expand_starts_from_current() {
    check_collapse_mid_expand(SIG, 0.65);
    // The collapse runs in reverse: band 3 leaves first.
    let mut m = expanded(SIG);
    at(&mut m, 10.0, 1.0);
    m.collapse(100.0);
    let l = m.layers(100.0 + RISE_STEP_MS, 0.5);
    assert!(l.overlays[2].alpha < l.overlays[1].alpha);
    assert_eq!(l.overlays[0].alpha, 1.0, "band 1 has not started to leave");
}

#[test]
fn reopen_replays_only_below_ten_percent() {
    check_reopen(SIG);
}

#[test]
fn page_switch_does_not_replay() {
    check_page_switch(SIG);
}
