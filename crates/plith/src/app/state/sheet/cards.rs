//! The theme cards of the settings window's Look section, as the app builds them from the
//! registry.

use super::App;
use plith_core::lang::{Lang, upper};
use plith_core::sheet::{ColourPicks, PackFacts, ThemeCard, card_art_id, colour_facts};
use plith_core::theme::registry::{ResolvedTheme, ThemeId};

impl App {
    /// The colour rows' facts for the active theme. The live Windows accent is not wired yet, so
    /// a `Windows` pick shows the pack's own colour.
    pub(super) fn colour_facts(&self) -> (ResolvedTheme, ColourPicks, PackFacts) {
        colour_facts(&self.registry, &self.settings, None)
    }

    /// One card per pack of the registry, in its order: the name upper-cased under Turkish rules
    /// in every language (a Plith word), the blurb in `lang` (English when the pack has none in
    /// it) and the thumbnail the window was opened with.
    pub(super) fn theme_cards(&self, lang: Lang) -> Vec<ThemeCard> {
        self.registry
            .packs()
            .iter()
            .filter_map(|pack| {
                Some(ThemeCard {
                    id: ThemeId::parse(&pack.id)?,
                    name: upper(&pack.name, Lang::Tr),
                    blurb: pack.blurb(lang.code()).to_owned(),
                    art: card_art_id(&pack.id),
                })
            })
            .collect()
    }
}
