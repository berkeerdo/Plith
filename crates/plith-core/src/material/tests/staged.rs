//! Helpers and the shape checks the `layers`, `tension` and `feed` suites share; each suite
//! calls them with its own signature and adds its own numbers.

use super::*;

pub(super) const EPS: f32 = 1e-4;

pub(super) fn expanded(sig: Signature) -> MaterialMotion {
    let mut m = MaterialMotion::new(sig);
    m.expand(0.0, 0.0);
    m
}

pub(super) fn at(m: &mut MaterialMotion, now: f64, progress: f64) -> MaterialLayers {
    m.advance(now, progress);
    m.layers(now, progress)
}

/// Collapsed at rest, and open at rest after an expand to 1 (settled, content gate open).
pub(super) fn check_rest(sig: Signature) {
    let m = MaterialMotion::new(sig);
    assert_eq!(m.layers(0.0, 0.0), MaterialLayers::collapsed(sig));
    assert!(m.is_settled(0.0, 0.0) && m.content_gate());
    let mut m = expanded(sig);
    at(&mut m, 100.0, 1.0);
    assert_eq!(at(&mut m, 5000.0, 1.0), MaterialLayers::open(sig));
    assert!(m.is_settled(5000.0, 1.0) && m.content_gate());
    let mut jumped = MaterialMotion::open(sig);
    assert_eq!(at(&mut jumped, 0.0, 1.0), MaterialLayers::open(sig));
    assert!(jumped.is_settled(0.0, 1.0));
    jumped.expand(10.0, 1.0);
    assert!(
        jumped.is_settled(10.0, 1.0),
        "already open: nothing replays"
    );
}

/// A collapse in the middle of an expand starts from the layers it had, never jumps, and ends
/// at the collapsed rest.
pub(super) fn check_collapse_mid_expand(sig: Signature, progress: f64) {
    let mut m = expanded(sig);
    let before = at(&mut m, 50.0, progress);
    m.collapse(50.0);
    assert_eq!(m.layers(50.0, progress), before, "no jump at the collapse");
    let end = m.layers(50.0 + 1000.0, 0.0);
    assert_eq!(end, MaterialLayers::collapsed(sig));
    assert!(m.is_settled(50.0 + 1000.0, 0.0));
}

/// A reopen during a collapse: below 10 % of reveal the open replays (the content waits and the
/// overlays continue from where they were); above it nothing replays.
pub(super) fn check_reopen(sig: Signature) {
    let collapsing = || {
        let mut m = expanded(sig);
        at(&mut m, 100.0, 1.0);
        m.collapse(100.0);
        m
    };
    // Late in the collapse: reveal 0.03 / 0.55 is below 10 %.
    let mut m = collapsing();
    let before = at(&mut m, 200.0, 0.03);
    m.expand(200.0, 0.03);
    assert_eq!(
        m.layers(200.0, 0.03),
        before,
        "replay starts from the current layers"
    );
    assert!(!m.content_gate(), "the replay holds the content back");
    at(&mut m, 300.0, 1.0);
    assert!(m.content_gate());
    assert_eq!(at(&mut m, 5000.0, 1.0), MaterialLayers::open(sig));
    // Early in the collapse: reveal 0.5 / 0.55 is above it.
    let mut m = collapsing();
    let before = at(&mut m, 150.0, 0.5);
    m.expand(150.0, 0.5);
    assert_eq!(m.layers(150.0, 0.5), before, "no jump at the reopen");
    assert!(m.content_gate(), "no replay: the content is not held back");
    at(&mut m, 5000.0, 1.0);
    assert_eq!(m.layers(5000.0, 1.0), MaterialLayers::open(sig));
    assert!(m.is_settled(5000.0, 1.0));
}

/// An expand while open (a page switch) changes nothing and keeps the content gate open.
pub(super) fn check_page_switch(sig: Signature) {
    let mut m = expanded(sig);
    at(&mut m, 100.0, 1.0);
    assert!(m.content_gate());
    let open = at(&mut m, 2000.0, 1.0);
    m.expand(2000.0, 1.0);
    assert!(m.content_gate());
    let dip = at(&mut m, 2010.0, 0.6);
    assert_eq!(dip.overlays, open.overlays, "the open overlays are latched");
    assert_eq!(at(&mut m, 2020.0, 1.0), open);
    assert!(m.content_gate());
}
