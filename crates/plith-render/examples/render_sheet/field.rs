//! The Look section with the custom colour field open under the Vurgu row: on Gece and on Halka,
//! where the grey part of the square shows.

use super::{art_for, write_png};
use plith_core::lang::Lang;
use plith_core::settings::change::{SettingChange, apply_change};
use plith_core::sheet::{
    ColourKind, Section, SheetFacts, SheetView, field_art_spec, open_field, sheet_build,
    square_art, strip_art,
};
use plith_core::theme::colour::Rgb;
use plith_core::theme::field::hsl_of;
use plith_core::theme::registry::{AccentPick, Registry, ThemeId};
use plith_render::render_sheet_offscreen;
use std::path::Path;

/// Writes `1f-look-field-gece` and `1g-look-field-halka` for `lang` at scale 1 and 2.
pub fn render(
    dir: &Path,
    base: &SheetFacts,
    lang: Lang,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    for (name, theme) in [
        ("1f-look-field-gece", "gece"),
        ("1g-look-field-halka", "halka"),
    ] {
        let mut facts = base.clone();
        facts.settings.theme = ThemeId::parse(theme).ok_or("theme id")?;
        // The pick a drag leaves behind, so the row rings it and ÖZEL is filled as in the app.
        let pick = Rgb([0x47, 0xA1, 0xE1]);
        let id = facts.settings.theme.clone();
        apply_change(
            &mut facts.settings,
            SettingChange::Accent(id, Some(AccentPick::Colour(pick))),
        );
        facts.set_colour(&Registry::builtin(), None);
        let mut view = SheetView {
            section: Section::Look,
            ..SheetView::default()
        };
        open_field(&facts, &mut view, ColourKind::Accent);
        if let Some(state) = view.colour_field.as_mut() {
            // A blue with some knob travel on both axes, so the knobs are not at a corner.
            let (hue, s, l) = hsl_of(pick);
            (state.hue, state.s, state.l) = (hue, s, l);
            state.hex.load(&pick.to_hex());
        }
        let spec = field_art_spec(&facts, &view).ok_or("field art")?;
        let (list, _) = sheet_build(&facts, &view);
        for scale in [1.0, 2.0] {
            let mut art = art_for(56, scale)?;
            art.push(strip_art(scale));
            art.push(square_art(&spec, scale));
            let rows = render_sheet_offscreen(&list, scale, facts.resolved.sheet, &art)?;
            let file = format!("{name}-{}-{scale}x.png", lang.code());
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let px = |dip: f64| (dip * scale).ceil() as u32;
            write_png(&dir.join(file), &rows, px(760.0), px(560.0))?;
        }
    }
    Ok(())
}
