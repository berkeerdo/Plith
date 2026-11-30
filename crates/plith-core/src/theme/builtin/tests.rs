use super::*;
use crate::theme::pack::parse_pack;

/// Each manifest is the one in the folder named by its own id, so a pack cannot be included
/// from a neighbour's folder.
#[test]
fn builtin_ids_match_folders() {
    for pack in &BUILTIN {
        let id = parse_pack(pack.manifest).unwrap().id;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("themes")
            .join(&id)
            .join("theme.ini");
        let on_disk = std::fs::read_to_string(path).unwrap();
        assert_eq!(pack.manifest, on_disk, "{id} is not its folder's manifest");
    }
}

/// Every built-in pack's placement agrees with the files it ships.
#[test]
fn builtin_placement_matches_files() {
    for pack in &BUILTIN {
        let names: Vec<&str> = pack.files.iter().map(|(n, _)| *n).collect();
        let parsed = parse_pack(pack.manifest).unwrap();
        assert!(parsed.check_files(&names).is_ok(), "{}", parsed.id);
    }
}

/// The raster files each built-in ships, in `BUILTIN` order.
const SHIPPED: [(&str, &[&str]); 5] = [
    ("gece", &[]),
    (
        "halka",
        &[
            "floor-1x",
            "floor-2x",
            "ring-1-1x",
            "ring-1-2x",
            "ring-2-1x",
            "ring-2-2x",
            "ring-3-1x",
            "ring-3-2x",
            "disc-1x",
            "disc-2x",
        ],
    ),
    (
        "firn",
        &[
            "floor-1x",
            "floor-2x",
            "band-1-1x",
            "band-1-2x",
            "band-2-1x",
            "band-2-2x",
            "band-3-1x",
            "band-3-2x",
        ],
    ),
    (
        "kablo",
        &[
            "floor-1x",
            "floor-2x",
            "wire-slack-1x",
            "wire-slack-2x",
            "wire-taut-1x",
            "wire-taut-2x",
        ],
    ),
    ("serit", &["floor-1x", "floor-2x", "edge-1x", "edge-2x"]),
];

#[test]
fn five_builtins_parse() {
    assert_eq!(BUILTIN.len(), 5);
    let ids: Vec<String> = BUILTIN
        .iter()
        .map(|b| parse_pack(b.manifest).unwrap().id)
        .collect();
    assert_eq!(ids, ["gece", "halka", "firn", "kablo", "serit"]);
}

#[test]
fn each_pack_files_present() {
    for (pack, (id, names)) in BUILTIN.iter().zip(SHIPPED) {
        assert_eq!(pack.files.len(), names.len(), "{id}");
        for name in names {
            let found = pack.files.iter().find(|(n, _)| n == name);
            assert!(
                found.is_some_and(|(_, bytes)| !bytes.is_empty()),
                "{id} {name}"
            );
        }
    }
}

#[test]
fn every_blurb_is_filled_in_every_language() {
    for pack in &BUILTIN {
        let parsed = parse_pack(pack.manifest).unwrap();
        // Raw keys: `Pack::blurb` falls back to English, which would hide a missing line.
        for lang in ["tr", "en", "de", "es", "fr", "it", "pl", "pt"] {
            let line = parsed.blurbs.iter().find(|(code, _)| code == lang);
            assert!(
                line.is_some_and(|(_, text)| !text.is_empty()),
                "{} has no blurb.{lang}",
                parsed.id
            );
        }
    }
}

/// Every swatch of every adjustable pack passes the flow bar on its own floor, unchanged.
#[test]
fn every_swatch_passes_unchanged() {
    use crate::theme::colour::{Backdrop, worst_contrast};
    use crate::theme::pack::{Floor, FlowStyle};
    let mut seen = 0;
    for pack in &BUILTIN {
        let parsed = parse_pack(pack.manifest).unwrap();
        if !parsed.flow_adjustable || parsed.flow_style == FlowStyle::Punch {
            continue;
        }
        let backdrop = parsed.backdrop(&parsed.open);
        // A material floor's backdrop is the worst case over its text zone: the range
        // `lum_bounds_are_honest` proves bounds every pixel of the zone, so a pass here is per pixel.
        if matches!(parsed.open.floor, Floor::Material { .. }) {
            assert!(matches!(backdrop, Backdrop::Range { .. }), "{}", parsed.id);
        }
        for &swatch in &parsed.swatches {
            seen += 1;
            assert!(
                worst_contrast(swatch, &backdrop) >= 3.0,
                "{} swatch {}",
                parsed.id,
                swatch.to_hex()
            );
        }
    }
    assert!(seen >= 15, "only {seen} swatches checked");
}
