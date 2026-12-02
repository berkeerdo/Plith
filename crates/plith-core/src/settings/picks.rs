//! The per-theme accent and floor lines: parsing `accent.<id>` and `floor.<id>` and writing them.

use std::fmt::Write as _;

use super::Settings;
use crate::theme::colour::Rgb;
use crate::theme::registry::{AccentPick, ThemeId};

/// Applies an `accent.<id>` or `floor.<id>` line. `None` when `key` is neither family; otherwise
/// whether the id and the value were good.
pub(super) fn apply(s: &mut Settings, key: &str, value: &str) -> Option<bool> {
    if let Some(id) = key.strip_prefix("accent.") {
        let pick = if value == "windows" {
            Some(AccentPick::Windows)
        } else {
            Rgb::parse(value).map(AccentPick::Colour)
        };
        return Some(match (ThemeId::parse(id), pick) {
            (Some(id), Some(pick)) => {
                s.accents.insert(id, pick);
                true
            }
            _ => false,
        });
    }
    let id = key.strip_prefix("floor.")?;
    Some(match (ThemeId::parse(id), Rgb::parse(value)) {
        (Some(id), Some(rgb)) => {
            s.floors.insert(id, rgb);
            true
        }
        _ => false,
    })
}

/// The `accent.*` then `floor.*` lines, in id order, each ending with a newline.
pub(super) fn lines(s: &Settings) -> String {
    let mut out = String::new();
    for (id, pick) in &s.accents {
        let value = match pick {
            AccentPick::Colour(rgb) => rgb.to_hex(),
            AccentPick::Windows => "windows".to_owned(),
        };
        let _ = writeln!(out, "accent.{}={value}", id.as_str());
    }
    for (id, rgb) in &s.floors {
        let _ = writeln!(out, "floor.{}={}", id.as_str(), rgb.to_hex());
    }
    out
}
