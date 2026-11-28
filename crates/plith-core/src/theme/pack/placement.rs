//! Where a pack's rasters land: the floor's anchor, the bottom edge strip's height and each
//! overlay's position (spec `2026-11-26-theme-worlds-design.md`, section 4.2). All values are
//! DIP; a file's pixel size is its DIP size times its scale class.

use super::parse::Fields;
use super::{Floor, Pack, PackError, Signature};
use crate::material::MAX_OVERLAYS;

/// The largest `floor.reserve_bottom`, exclusive.
const MAX_RESERVE: f64 = 120.0;

/// What an overlay's position is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// From the source centre, down from the island's top edge.
    Top,
    /// From the island's bottom edge.
    Bottom,
}

/// One overlay's top-left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlayAt {
    /// The overlay's raster name (`ring-1`).
    pub name: String,
    /// What `x` and `y` are measured from.
    pub from: Edge,
    /// The horizontal offset in DIP.
    pub x: f64,
    /// The vertical offset in DIP.
    pub y: f64,
}

/// Where a pack's pictures land.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Placement {
    /// The source centre inside the floor raster, in DIP.
    pub anchor: (f64, f64),
    /// The height of the bottom edge strip in DIP; present exactly when the pack ships `edge-*`
    /// files.
    pub edge_height: Option<f64>,
    /// The height in DIP of the bottom strip no text, mark or control may reach into
    /// (`floor.reserve_bottom`); 0 when the pack draws none.
    pub reserve_bottom: f64,
    /// The overlays, in `motion.overlays` order.
    pub overlays: Vec<OverlayAt>,
}

impl Pack {
    /// Checks the placement against the files the pack ships (names without extension): the
    /// edge strip's height is present exactly when `edge-*` files are.
    ///
    /// # Errors
    /// `edge.height` when it is missing for an edge strip or given without one.
    pub fn check_files(&self, files: &[&str]) -> Result<(), PackError> {
        let has_edge = files.iter().any(|name| name.starts_with("edge-"));
        match (has_edge, self.placement.edge_height) {
            (true, None) => Err(PackError::new("edge.height", "missing required key")),
            (false, Some(_)) => Err(PackError::new("edge.height", "no edge files")),
            _ => Ok(()),
        }
    }
}

/// The overlays each signature drives, by name where the timeline reads them by index.
fn expected(signature: Signature) -> &'static [&'static str] {
    match signature {
        Signature::Rings => &["ring-1", "ring-2", "ring-3", "disc"],
        Signature::Tension => &["wire-slack", "wire-taut"],
        Signature::Layers => &["band-1", "band-2", "band-3"],
        Signature::Feed | Signature::Still => &[],
    }
}

/// Checks `motion.overlays` against the signature: at most `MAX_OVERLAYS`, the count the
/// signature's timeline drives, and for `rings` and `tension` the names it reads by index
/// (`layers` takes any three names).
///
/// # Errors
/// `motion.overlays` when there are too many, the count is wrong or a name is out of order.
pub(super) fn check_overlays(signature: Signature, overlays: &[String]) -> Result<(), PackError> {
    if overlays.len() > MAX_OVERLAYS {
        return Err(PackError::new("motion.overlays", "too many overlays"));
    }
    let want = expected(signature);
    if overlays.len() != want.len() {
        return Err(PackError::new(
            "motion.overlays",
            "wrong overlay count for the signature",
        ));
    }
    let named = matches!(signature, Signature::Rings | Signature::Tension);
    if named && overlays.iter().zip(want).any(|(a, b)| a != b) {
        return Err(PackError::new(
            "motion.overlays",
            "wrong overlay names for the signature",
        ));
    }
    Ok(())
}

/// Reads `floor.anchor`, `edge.height` and the `overlay.<name>` line of every name in
/// `overlays`.
pub(super) fn read(
    fields: &Fields,
    open_floor: &Floor,
    overlays: &[String],
) -> Result<Placement, PackError> {
    let anchor = match (anchor(fields)?, open_floor) {
        (Some(anchor), _) => anchor,
        (None, Floor::Material { .. }) => {
            return Err(PackError::new("floor.anchor", "missing required key"));
        }
        (None, Floor::Colour { .. }) => (0.0, 0.0),
    };
    let edge_height = match fields.number("edge.height")? {
        Some(n) if n > 0.0 => Some(n),
        Some(_) => return Err(PackError::new("edge.height", "bad number")),
        None => None,
    };
    let reserve_bottom = match fields.number("floor.reserve_bottom")? {
        Some(n) if (0.0..MAX_RESERVE).contains(&n) => n,
        Some(_) => return Err(PackError::new("floor.reserve_bottom", "bad number")),
        None => 0.0,
    };
    if let Some((name, _)) = fields
        .with_prefix("overlay.")
        .find(|(name, _)| !overlays.iter().any(|o| o == name))
    {
        return Err(PackError::new(
            format!("overlay.{name}"),
            "not in motion.overlays",
        ));
    }
    let overlays = overlays
        .iter()
        .map(|name| overlay(fields, name))
        .collect::<Result<_, _>>()?;
    Ok(Placement {
        anchor,
        edge_height,
        reserve_bottom,
        overlays,
    })
}

fn anchor(fields: &Fields) -> Result<Option<(f64, f64)>, PackError> {
    let Some(items) = fields.list("floor.anchor")? else {
        return Ok(None);
    };
    match items.as_slice() {
        [x, y] => Ok(Some((
            parse_number("floor.anchor", x)?,
            parse_number("floor.anchor", y)?,
        ))),
        _ => Err(PackError::new("floor.anchor", "bad list")),
    }
}

fn overlay(fields: &Fields, name: &str) -> Result<OverlayAt, PackError> {
    let key = format!("overlay.{name}");
    let items = fields
        .list(&key)?
        .ok_or_else(|| PackError::new(key.clone(), "missing required key"))?;
    let [from, x, y] = items.as_slice() else {
        return Err(PackError::new(key, "bad list"));
    };
    let from = match *from {
        "top" => Edge::Top,
        "bottom" => Edge::Bottom,
        _ => return Err(PackError::new(key, "bad value")),
    };
    Ok(OverlayAt {
        name: name.to_owned(),
        from,
        x: parse_number(&key, x)?,
        y: parse_number(&key, y)?,
    })
}

fn parse_number(key: &str, text: &str) -> Result<f64, PackError> {
    text.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| PackError::new(key, "bad number"))
}

#[cfg(test)]
mod tests;
