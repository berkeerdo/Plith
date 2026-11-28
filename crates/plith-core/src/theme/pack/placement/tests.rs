use super::*;
use crate::theme::builtin::BUILTIN;
use crate::theme::fixtures::HALKA;
use crate::theme::pack::parse_pack;

fn without(text: &str, key: &str) -> String {
    let prefix = format!("{key}=");
    text.lines()
        .filter(|l| !l.starts_with(&prefix))
        .collect::<Vec<_>>()
        .join("\n")
}

fn at(name: &str, from: Edge, x: f64, y: f64) -> OverlayAt {
    OverlayAt {
        name: name.to_owned(),
        from,
        x,
        y,
    }
}

fn refused(text: &str) -> (String, &'static str) {
    let err = parse_pack(text).unwrap_err();
    (err.key, err.reason)
}

#[test]
fn placement_parses() {
    let pack = parse_pack(HALKA).unwrap();
    assert_eq!(pack.placement.anchor, (320.0, 33.23));
    assert_eq!(pack.placement.edge_height, None);
    assert_eq!(
        pack.placement.overlays,
        vec![
            at("ring-1", Edge::Top, -109.0, -8.23),
            at("ring-2", Edge::Top, -149.0, 21.77),
            at("ring-3", Edge::Top, -177.0, 61.77),
        ]
    );
    let bottom = HALKA.replace("ring-3=top,", "ring-3=bottom,");
    let pack = parse_pack(&bottom).unwrap();
    assert_eq!(pack.placement.overlays[2].from, Edge::Bottom);
}

#[test]
fn overlay_without_place_refused() {
    assert_eq!(
        refused(&without(HALKA, "overlay.ring-2")),
        ("overlay.ring-2".to_owned(), "missing required key")
    );
    assert_eq!(
        refused(&HALKA.replace("top,-149,21.77", "side,-149,21.77")),
        ("overlay.ring-2".to_owned(), "bad value")
    );
    assert_eq!(
        refused(&HALKA.replace("top,-149,21.77", "top,-149")),
        ("overlay.ring-2".to_owned(), "bad list")
    );
}

#[test]
fn a_material_floor_needs_its_anchor() {
    assert_eq!(
        refused(&without(HALKA, "floor.anchor")),
        ("floor.anchor".to_owned(), "missing required key")
    );
}

#[test]
fn edge_files_need_height() {
    let pack = parse_pack(HALKA).unwrap();
    let with_edge = ["floor-1x", "floor-2x", "edge-1x", "edge-2x"];
    let err = pack.check_files(&with_edge).unwrap_err();
    assert_eq!(
        (err.key.as_str(), err.reason),
        ("edge.height", "missing required key")
    );
    assert!(pack.check_files(&["floor-1x", "floor-2x"]).is_ok());

    let tall = parse_pack(&format!("{HALKA}\nedge.height=24")).unwrap();
    assert_eq!(tall.placement.edge_height, Some(24.0));
    assert!(tall.check_files(&with_edge).is_ok());
    let err = tall.check_files(&["floor-1x"]).unwrap_err();
    assert_eq!(
        (err.key.as_str(), err.reason),
        ("edge.height", "no edge files")
    );
    assert_eq!(
        refused(&format!("{HALKA}\nedge.height=0")),
        ("edge.height".to_owned(), "bad number")
    );
}

#[test]
fn halka_places_match_old_constants() {
    let pack = parse_pack(BUILTIN[1].manifest).unwrap();
    assert_eq!(pack.placement.anchor, (320.0, 33.23));
    assert_eq!(pack.placement.edge_height, None);
    assert_eq!(
        pack.placement.overlays,
        vec![
            at("ring-1", Edge::Top, -109.0, -8.23),
            at("ring-2", Edge::Top, -149.0, 21.77),
            at("ring-3", Edge::Top, -177.0, 61.77),
            at("disc", Edge::Top, -69.0, -33.23),
        ]
    );
    let names: Vec<&str> = BUILTIN[1].files.iter().map(|(n, _)| *n).collect();
    assert!(pack.check_files(&names).is_ok());
}

#[test]
fn a_stray_overlay_line_is_refused() {
    // A place for a name that motion.overlays does not list would be silently ignored.
    let stray = format!("{HALKA}{}overlay.ghost=top,0,0", '\n');
    assert_eq!(
        refused(&stray),
        ("overlay.ghost".to_owned(), "not in motion.overlays")
    );
}
