//! The theme paint the render thread is sent: the resolved palettes and, for a material theme,
//! its decoded art.

use super::App;
use plith_core::material::art::ThemePaint;
use plith_core::theme::Palette;
use plith_core::theme::registry::ResolvedTheme;

impl App {
    /// The paint for `resolved`. A material theme decodes its art here (once per scale, kept
    /// across palette-only switches); a plain theme costs nothing. A decode error is logged and
    /// the island falls back to the plain default paint.
    pub(super) fn theme_paint(&mut self, resolved: &ResolvedTheme) -> ThemePaint {
        let mut reserve = 0.0;
        let paint = self.material_paint(resolved, &mut reserve);
        self.set_reserve(reserve);
        self.send_osd_look(&paint);
        paint
    }

    /// Hands the OSD slot the look of the collapsed pill in `paint`; the slot keeps it for every
    /// side and sends it when it changed (spec `2026-12-26-one-volume-look-design.md`).
    fn send_osd_look(&mut self, paint: &ThemePaint) {
        if let Some(osd) = &mut self.osd {
            osd.slot.set_look(crate::osd::look_of(paint));
        }
    }

    /// Tells the feed the strip height of the drawn pack, and keeps it for a feed attached later.
    fn set_reserve(&mut self, reserve: f64) {
        self.reserve_bottom = reserve;
        if let Some(feed) = &mut self.feed {
            feed.set_reserve_bottom(reserve, &self.mailbox);
        }
    }

    /// The paint itself; `reserve` receives the pack's `floor.reserve_bottom`.
    fn material_paint(&mut self, resolved: &ResolvedTheme, reserve: &mut f64) -> ThemePaint {
        if !resolved.material {
            let drawn = resolved.drawn.clone();
            return ThemePaint::colour(drawn, resolved.open, resolved.collapsed);
        }
        match self.art.get(&resolved.drawn, self.scale) {
            Ok(art) => match self.art.pack() {
                Some(pack) => {
                    *reserve = pack.placement.reserve_bottom;
                    let drawn = resolved.drawn.clone();
                    ThemePaint::material(drawn, resolved.open, resolved.collapsed, art, pack)
                        .unwrap_or_else(|error| {
                            self.log.line(&error);
                            ThemePaint::plain(Palette::default())
                        })
                }
                None => ThemePaint::plain(Palette::default()),
            },
            Err(error) => {
                self.log.line(&error);
                ThemePaint::plain(Palette::default())
            }
        }
    }

    /// Sends the current theme to the render thread again, when it is a material theme: the
    /// art depends on the display scale, and the render thread starts on a plain palette.
    pub fn resend_material(&mut self) {
        let resolved = self.resolved();
        if !resolved.material || self.relayout.is_none() {
            return;
        }
        let paint = self.theme_paint(&resolved);
        if let Some(relayout) = &self.relayout {
            relayout.set_theme(paint);
        }
    }

    /// The palette the render thread starts on: the collapsed one, as the island starts
    /// collapsed (a material theme's open palette is its lime floor, never shown at rest).
    #[must_use]
    pub fn start_palette(&self) -> Palette {
        self.resolved().collapsed
    }

    /// Records the scale of the display the art is decoded for.
    pub fn set_display_scale(&mut self, scale: f64) {
        self.scale = scale;
    }
}
