//! Serit's `feed`: the floor slides in from the left between progress 0.10 and 0.80, ease out
//! cubic. There are no overlays; `floor_dx` is a fraction of the island's width.

use super::staged::{at, check_collapse_mid_expand, check_page_switch, expanded};
use super::staged::{check_reopen, check_rest};
use super::*;

const SIG: Signature = Signature::Feed;

#[test]
fn at_rest_open_and_collapsed() {
    check_rest(SIG);
    assert_eq!(MaterialLayers::open(SIG).floor_dx, 0.0);
    assert_eq!(MaterialLayers::collapsed(SIG).floor_dx, -1.0);
    assert!(
        MaterialLayers::open(SIG)
            .overlays
            .iter()
            .all(|o| *o == Overlay::NONE)
    );
}

#[test]
fn in_order_at_listed_progress() {
    let mut m = expanded(SIG);
    assert_eq!(
        at(&mut m, 1.0, 0.09).floor_dx,
        -1.0,
        "still out before 0.10"
    );
    assert!(!m.content_gate());
    let l = at(&mut m, 2.0, 0.45);
    assert!(l.floor_dx > -1.0 && l.floor_dx < 0.0, "sliding in");
    assert!(!m.content_gate(), "the gate waits for the slide");
    assert_eq!(at(&mut m, 3.0, 0.80).floor_dx, 0.0);
    assert!(m.content_gate());
}

#[test]
fn feed_floor_dx_eases_in() {
    let m = MaterialMotion::new(SIG);
    let dx = |p: f64| m.layers(0.0, p).floor_dx;
    assert_eq!(dx(0.10), -1.0, "a full width out at 0.10");
    assert_eq!(dx(0.80), 0.0, "in place at 0.80");
    assert_eq!(dx(1.0), 0.0);
    // Ease out cubic: 87.5 % of the way in at the middle of the span.
    assert!((dx(0.45) + 0.125).abs() < 1e-12);
    let mut last = dx(0.10);
    for k in 1..=70 {
        let now = dx(0.10 + f64::from(k) * 0.01);
        assert!(now >= last, "never slides back while opening");
        last = now;
    }
}

#[test]
fn collapse_mid_expand_starts_from_current() {
    check_collapse_mid_expand(SIG, 0.45);
}

#[test]
fn reopen_replays_only_below_ten_percent() {
    check_reopen(SIG);
}

#[test]
fn page_switch_does_not_replay() {
    check_page_switch(SIG);
}

#[test]
fn set_signature_resets_to_rest() {
    let mut m = MaterialMotion::new(Signature::Rings);
    m.expand(0.0, 0.0);
    at(&mut m, 50.0, 0.4);
    m.set_signature(SIG);
    assert_eq!(m.signature(), SIG);
    assert_eq!(
        m.layers(60.0, 1.0),
        MaterialLayers::open(SIG),
        "open rest, no timeline"
    );
    assert!(m.content_gate() && m.is_settled(60.0, 1.0));
    m.collapse(60.0);
    m.set_signature(Signature::Layers);
    assert_eq!(
        m.layers(70.0, 0.0),
        MaterialLayers::collapsed(Signature::Layers)
    );
    assert!(m.is_settled(70.0, 0.0), "collapsed rest, nothing running");
}

#[test]
fn a_switch_mid_motion_holds_the_new_rest_until_the_next_timeline() {
    for from in [Signature::Layers, Signature::Tension, Signature::Rings] {
        let mut m = MaterialMotion::new(from);
        m.expand(0.0, 0.0);
        m.advance(100.0, 0.3);
        m.set_signature(SIG);
        for p in [0.0, 0.3, 0.5, 0.8, 1.0] {
            assert_eq!(
                m.layers(120.0, p),
                MaterialLayers::open(SIG),
                "{from:?} at {p}"
            );
        }
        // A page switch while open starts no timeline.
        m.expand(200.0, 0.5);
        assert_eq!(m.layers(220.0, 0.5), MaterialLayers::open(SIG));
        // A collapse does: the slide and the reveal follow the progress again.
        m.collapse(300.0);
        assert!(m.layers(310.0, 0.5).floor_dx < 0.0);
    }
    let mut closed = MaterialMotion::new(Signature::Rings);
    closed.set_signature(SIG);
    assert_eq!(closed.layers(0.0, 0.4), MaterialLayers::collapsed(SIG));
    closed.expand(10.0, 0.0);
    assert!(
        closed.layers(20.0, 0.4).floor_dx < 0.0,
        "a new open runs its timeline"
    );
}
