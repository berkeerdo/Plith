//! The Look section with the colour rows in their other states: Halka active (the Zemin row
//! dimmed), Gece with a custom accent the solve moved, and Gece with a custom floor.

use super::{art_for, write_png};
use plith_core::lang::Lang;
use plith_core::settings::change::{SettingChange, apply_change};
use plith_core::sheet::{Section, SheetFacts, SheetView, sheet_build};
use plith_core::theme::colour::Rgb;
use plith_core::theme::registry::{AccentPick, Registry, ThemeId};
use plith_render::render_sheet_offscreen;
use std::path::Path;

/// A dark violet that Gece's black floor makes the solve lighten.
const DIM_ACCENT: Rgb = Rgb([0x40, 0x20, 0x80]);
/// The floor York had, as the migration keeps it.
const YORK_FLOOR: Rgb = Rgb([0x1C, 0x24, 0x20]);

/// Writes `1c-look-halka`, `1d-look-accent` and `1e-look-floor` for `lang` at scale 1 and 2.
pub fn render(
    dir: &Path,
    base: &SheetFacts,
    lang: Lang,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let gece = ThemeId::gece();
    let cases = [
        (
            "1c-look-halka",
            SettingChange::Theme(ThemeId::parse("halka").unwrap()),
        ),
        (
            "1d-look-accent",
            SettingChange::Accent(gece.clone(), Some(AccentPick::Colour(DIM_ACCENT))),
        ),
        (
            "1e-look-floor",
            SettingChange::Floor(gece, Some(YORK_FLOOR)),
        ),
    ];
    for (name, change) in cases {
        let mut facts = base.clone();
        facts.settings.theme = ThemeId::gece();
        apply_change(&mut facts.settings, change);
        facts.set_colour(&Registry::builtin(), None);
        let view = SheetView {
            section: Section::Look,
            ..SheetView::default()
        };
        let (list, _) = sheet_build(&facts, &view);
        for scale in [1.0, 2.0] {
            let rows =
                render_sheet_offscreen(&list, scale, facts.resolved.sheet, &art_for(56, scale)?)?;
            let file = format!("{name}-{}-{scale}x.png", lang.code());
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let px = |dip: f64| (dip * scale).ceil() as u32;
            write_png(&dir.join(file), &rows, px(760.0), px(560.0))?;
        }
    }
    Ok(())
}
