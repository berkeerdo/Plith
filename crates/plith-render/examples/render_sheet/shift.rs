//! The Look section in two states that need the solve or the settings parser: Halka with a pale
//! accent the solve darkens (the Vurgu row's shift line), and a `theme=york` file read through
//! the real parser, so the migration leaves Gece with the York floor.

use super::{art_for, write_png};
use plith_core::lang::Lang;
use plith_core::settings::change::{SettingChange, apply_change};
use plith_core::settings::parse;
use plith_core::sheet::{Section, SheetFacts, SheetView, sheet_build};
use plith_core::theme::colour::Rgb;
use plith_core::theme::registry::{AccentPick, Registry, ThemeId};
use plith_core::theme::solve::Shift;
use plith_render::render_sheet_offscreen;
use std::path::Path;

/// A pale yellow that Halka's light floor cannot hold, so the solve moves it.
const PALE_ACCENT: Rgb = Rgb([0xFF, 0xE9, 0xA8]);

/// Writes `1h-look-halka-shift` and `1i-look-york` for `lang` at scale 1 and 2.
pub fn render(
    dir: &Path,
    base: &SheetFacts,
    lang: Lang,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut halka = base.clone();
    halka.settings.theme = ThemeId::parse("halka").ok_or("theme id")?;
    let id = halka.settings.theme.clone();
    apply_change(
        &mut halka.settings,
        SettingChange::Accent(id, Some(AccentPick::Colour(PALE_ACCENT))),
    );
    halka.set_colour(&Registry::builtin(), None);
    let shift = halka.resolved.accent_shift;
    if !matches!(shift, Shift::Lighter | Shift::Darker) {
        return Err(format!("the halka pick was not shifted: {shift:?}").into());
    }

    let mut york = base.clone();
    let (settings, _) = parse("theme=york\n");
    york.settings = settings;
    york.set_colour(&Registry::builtin(), None);
    if york.settings.theme != ThemeId::gece() {
        return Err("york did not migrate to gece".into());
    }

    write(dir, &halka, "1h-look-halka-shift", lang)?;
    write(dir, &york, "1i-look-york", lang)
}

fn write(
    dir: &Path,
    facts: &SheetFacts,
    name: &str,
    lang: Lang,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let view = SheetView {
        section: Section::Look,
        ..SheetView::default()
    };
    let (list, _) = sheet_build(facts, &view);
    for scale in [1.0, 2.0] {
        let rows =
            render_sheet_offscreen(&list, scale, facts.resolved.sheet, &art_for(56, scale)?)?;
        let file = format!("{name}-{}-{scale}x.png", lang.code());
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let px = |dip: f64| (dip * scale).ceil() as u32;
        write_png(&dir.join(file), &rows, px(760.0), px(560.0))?;
    }
    Ok(())
}
