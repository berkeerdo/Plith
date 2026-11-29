//! Kablo's `tension`: `wire-slack` fades out while `wire-taut` fades in between progress 0.50
//! and 0.85.

use super::staged::{EPS, at, check_collapse_mid_expand, check_page_switch, expanded};
use super::staged::{check_reopen, check_rest};
use super::*;

const SIG: Signature = Signature::Tension;

#[test]
fn at_rest_open_and_collapsed() {
    check_rest(SIG);
    let open = MaterialLayers::open(SIG);
    assert_eq!((open.overlays[0].alpha, open.overlays[1].alpha), (0.0, 1.0));
    let shut = MaterialLayers::collapsed(SIG);
    assert_eq!((shut.overlays[0].alpha, shut.overlays[1].alpha), (1.0, 0.0));
}

#[test]
fn in_order_at_listed_progress() {
    let mut m = expanded(SIG);
    let l = at(&mut m, 1.0, 0.50);
    assert_eq!((l.overlays[0].alpha, l.overlays[1].alpha), (1.0, 0.0));
    let l = at(&mut m, 2.0, 0.675);
    assert!((l.overlays[0].alpha - 0.5).abs() < EPS);
    assert!((l.overlays[1].alpha - 0.5).abs() < EPS);
    assert!(!m.content_gate());
    let l = at(&mut m, 3.0, 0.85);
    assert_eq!((l.overlays[0].alpha, l.overlays[1].alpha), (0.0, 1.0));
    assert!(m.content_gate());
}

#[test]
fn collapse_mid_expand_starts_from_current() {
    check_collapse_mid_expand(SIG, 0.7);
}

#[test]
fn reopen_replays_only_below_ten_percent() {
    check_reopen(SIG);
}

#[test]
fn page_switch_does_not_replay() {
    check_page_switch(SIG);
}
