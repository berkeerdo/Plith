//! Theme card copy against the bundled fonts: every pack name and every wrapped blurb line fits
//! the card's thumbnail width in every language, and a blurb takes at most three lines.
//! DirectWrite only, no GPU, CI-safe.

use plith_core::draw::{TextStyle, Trim};
use plith_core::lang::{Lang, upper};
use plith_core::sheet::{CARD_THUMB_W, card_blurb_lines};
use plith_core::theme::registry::Registry;
use plith_render::TextSystem;

/// Wider than any line, so `measure` never trims.
const UNBOUNDED: f32 = 100_000.0;
/// Sub-pixel slack for the layout's rounding.
const EPSILON: f64 = 0.01;

fn width(text: &mut TextSystem, s: &str, style: TextStyle) -> f64 {
    f64::from(
        text.measure(s, style, UNBOUNDED, Trim::End)
            .expect("measure"),
    )
}

#[test]
fn every_pack_name_and_blurb_fits_the_card_in_every_language() {
    let mut text = TextSystem::new().expect("text system");
    assert!(text.uses_bundled_fonts(), "notes: {:?}", text.take_notes());
    let mut failures = Vec::new();
    let registry = Registry::builtin();
    let ids: Vec<&str> = registry.packs().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["gece", "halka", "firn", "kablo", "serit"]);
    for pack in registry.packs() {
        let name = upper(&pack.name, Lang::Tr);
        let w = width(&mut text, &name, TextStyle::CardName);
        if w > CARD_THUMB_W + EPSILON {
            failures.push(format!("{} name {name:?}: {w:.1} DIP", pack.id));
        }
        for lang in Lang::ALL {
            let lines = card_blurb_lines(pack.blurb(lang.code()));
            if lines.len() > 3 {
                failures.push(format!("{} {lang:?}: {} lines", pack.id, lines.len()));
            }
            for line in &lines {
                let w = width(&mut text, line, TextStyle::CardBlurb);
                if w > CARD_THUMB_W + EPSILON {
                    failures.push(format!("{} {lang:?} {line:?}: {w:.1} DIP", pack.id));
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
