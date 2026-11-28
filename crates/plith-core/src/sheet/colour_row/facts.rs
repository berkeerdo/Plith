//! What the Vurgu and Zemin rows need to know about the active pack and the user's picks.

use crate::settings::Settings;
use crate::sheet::SheetFacts;
use crate::theme::colour::{Backdrop, Rgb};
use crate::theme::pack::{Floor, Pack};
use crate::theme::registry::{AccentPick, Picks, Registry, ResolvedTheme, ThemeId};
use crate::theme::solve::derive_plain;

/// The active pack as the colour rows see it.
#[derive(Debug, Clone, PartialEq)]
pub struct PackFacts {
    /// The pack's own accent: the default square of the Vurgu row.
    pub flow_default: Rgb,
    /// The pack's suggested accents, at most six.
    pub swatches: Vec<Rgb>,
    /// Whether the user may pick the accent.
    pub flow_adjustable: bool,
    /// Whether the user may pick the floor.
    pub floor_adjustable: bool,
    /// The pack's own floor colour: the default square of the Zemin row (the mean colour of a
    /// material floor).
    pub floor_default: Rgb,
    /// What the open face of the pack is read against: the backdrop the custom colour field
    /// greys its square by.
    pub backdrop: Backdrop,
}

impl PackFacts {
    /// A pack that fixes both colours, drawn black: what the rows show when the registry has no
    /// pack at all.
    #[must_use]
    pub fn fixed() -> Self {
        Self {
            flow_default: Rgb([0, 0, 0]),
            swatches: Vec::new(),
            flow_adjustable: false,
            floor_adjustable: false,
            floor_default: Rgb([0, 0, 0]),
            backdrop: Backdrop::Flat { lums: Vec::new() },
        }
    }

    /// The facts of `pack`.
    #[must_use]
    pub fn of(pack: &Pack) -> Self {
        let floor_default = match pack.open.floor {
            Floor::Colour { top, .. } => top,
            Floor::Material { mean, .. } => mean,
        };
        Self {
            flow_default: pack.flow,
            swatches: pack.swatches.clone(),
            flow_adjustable: pack.flow_adjustable,
            floor_adjustable: pack.floor_adjustable,
            floor_default,
            backdrop: pack.backdrop(&pack.open),
        }
    }

    /// These facts with the backdrop of the floor the user picked: the accent solve reads the
    /// derived plain face of a floor pick, so the colour field greys against the same one. A
    /// pack that fixes its floor, no pick, or a refused pick keeps the pack's own backdrop.
    #[must_use]
    pub fn with_floor_pick(mut self, pick: Option<Rgb>) -> Self {
        if let Some(plain) = pick
            .filter(|_| self.floor_adjustable)
            .and_then(derive_plain)
        {
            self.backdrop = Backdrop::Flat {
                lums: vec![plain.floor.luminance(), plain.floor_high.luminance()],
            };
        }
        self
    }
}

/// The user's picks for one theme: the accent, then the floor.
pub type ColourPicks = (Option<AccentPick>, Option<Rgb>);

/// The colour facts of the active theme in `settings`: the resolved palettes, the picks and the
/// pack. An unknown theme draws and offers Gece, as the resolve does.
#[must_use]
pub fn colour_facts(
    registry: &Registry,
    settings: &Settings,
    windows_accent: Option<Rgb>,
) -> (ResolvedTheme, ColourPicks, PackFacts) {
    let id = &settings.theme;
    let picks = (
        settings.accents.get(id).copied(),
        settings.floors.get(id).copied(),
    );
    let resolved = registry.resolve(
        id,
        Picks {
            accent: picks.0.as_ref(),
            floor: picks.1,
            windows_accent,
        },
    );
    let pack = registry
        .get(id)
        .or_else(|| registry.get(&ThemeId::gece()))
        .map_or_else(PackFacts::fixed, PackFacts::of)
        .with_floor_pick(picks.1);
    (resolved, picks, pack)
}

impl SheetFacts {
    /// Recomputes the colour facts from `self.settings`, for tests and renders that change the
    /// theme or a pick after building the facts.
    pub fn set_colour(&mut self, registry: &Registry, windows_accent: Option<Rgb>) {
        (self.resolved, self.picks, self.pack) =
            colour_facts(registry, &self.settings, windows_accent);
    }
}
