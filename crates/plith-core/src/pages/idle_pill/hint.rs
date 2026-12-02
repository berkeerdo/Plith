//! The game hint line: one centred line that replaces the resting look for a few seconds.

use super::{TEXT_H, rect, text};
use crate::draw::{Align, DisplayList, Ink, TextStyle};
use crate::shapes;

/// The display list of the hint `line`, at the resting size whatever the look.
pub(super) fn hint_pill(line: &str) -> DisplayList {
    let (w, h) = (shapes::REST.width, shapes::REST.height);
    DisplayList {
        nodes: vec![text(
            rect(0.0, h / 2.0 - TEXT_H / 2.0, w, TEXT_H),
            line,
            TextStyle::Value,
            Ink::Ink,
            Align::Center,
        )],
        size: (w, h),
    }
}
