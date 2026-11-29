//! The output pin row of the Osd section: a dropdown of the Windows default, each render output
//! and, when the pinned device is gone, the saved one marked as not connected.

use super::controls::{Page, word};
use super::layout::ROW;
use super::list::{BOX_W, dropdown};
use super::{SheetFacts, SheetView};
use crate::lang::sheet::{SheetText as S, sheet_text};
use crate::settings::change::SettingChange;

/// The row index of the dropdown in the Osd section (rows 0 and 1 are toggles).
pub(super) const ROW_INDEX: u8 = 2;

/// One render output the list offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputRow {
    /// The endpoint id.
    pub id: String,
    /// The short name the audio page shows.
    pub name: String,
}

/// The list entries in order: the Windows default, each output by name, then the saved pin when
/// it is set and not among the outputs. Each carries the change that picking it makes.
pub(super) fn items(facts: &SheetFacts) -> Vec<(String, SettingChange)> {
    let lang = facts.lang;
    let pin = &facts.settings.parity;
    let mut out = vec![(
        sheet_text(S::OutputDefault, lang).to_owned(),
        SettingChange::Pin {
            id: String::new(),
            name: String::new(),
        },
    )];
    for o in &facts.outputs {
        out.push((
            o.name.clone(),
            SettingChange::Pin {
                id: o.id.clone(),
                name: o.name.clone(),
            },
        ));
    }
    if !pin.pin_id.is_empty()
        && !facts
            .outputs
            .iter()
            .any(|o| o.id.eq_ignore_ascii_case(&pin.pin_id))
    {
        let name = if pin.pin_name.is_empty() {
            sheet_text(S::OutputSaved, lang)
        } else {
            pin.pin_name.as_str()
        };
        out.push((
            format!("{name} ({})", sheet_text(S::OutputAbsent, lang)),
            SettingChange::Pin {
                id: pin.pin_id.clone(),
                name: pin.pin_name.clone(),
            },
        ));
    }
    out
}

/// Whether `change` is the entry that the current pin selects.
pub(super) fn selected(facts: &SheetFacts, change: &SettingChange) -> bool {
    matches!(change, SettingChange::Pin { id, .. } if id.eq_ignore_ascii_case(&facts.settings.parity.pin_id))
}

/// The row at `t`; returns its height.
pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView, t: f64) -> f64 {
    let entries = items(facts);
    let shown = entries
        .iter()
        .find(|(_, c)| selected(facts, c))
        .map_or_else(String::new, |(n, _)| n.clone());
    p.head_beside(
        t,
        p.word(S::RowOutputPin),
        Some(p.word(S::SubOutputPin)),
        true,
        BOX_W,
    );
    let words = entries
        .into_iter()
        .map(|(n, c)| {
            let on = selected(facts, &c);
            word(n, on, c)
        })
        .collect();
    let open = view.open_list == Some(ROW_INDEX);
    dropdown(p, ROW_INDEX, t, (&shown, ""), open, words);
    ROW
}

#[cfg(test)]
mod tests;
