//! The display row of the General section: a dropdown of the primary display, each connected
//! monitor and, when the chosen monitor is gone, the saved one marked as not connected.

use super::controls::{Page, word};
use super::layout::ROW;
use super::list::{BOX_W, dropdown};
use super::{SheetFacts, SheetView};
use crate::lang::sheet::{SheetText as S, sheet_text};
use crate::monitor_choice::shown_names;
use crate::settings::change::SettingChange;

/// The row index of the dropdown in the General section.
pub(super) const ROW_INDEX: u8 = 4;

/// The list entries in order: the primary display, each monitor by name, then the saved choice
/// when it is set and not connected. Each carries the change that picking it makes.
pub(super) fn items(facts: &SheetFacts) -> Vec<(String, SettingChange)> {
    let lang = facts.lang;
    let display = &facts.settings.display;
    let mut out = vec![(
        sheet_text(S::WordPrimaryDisplay, lang).to_owned(),
        SettingChange::Monitor {
            path: String::new(),
            name: String::new(),
        },
    )];
    let names = shown_names(&facts.monitors, sheet_text(S::WordDisplayN, lang));
    for (m, name) in facts.monitors.iter().zip(names) {
        out.push((
            name.clone(),
            SettingChange::Monitor {
                path: m.path.clone(),
                name,
            },
        ));
    }
    let here = facts
        .monitors
        .iter()
        .any(|m| m.path.eq_ignore_ascii_case(&display.monitor_path));
    if !display.monitor_path.is_empty() && !here {
        let name = if display.monitor_name.is_empty() {
            sheet_text(S::WordDisplayN, lang)
        } else {
            display.monitor_name.as_str()
        };
        out.push((
            format!("{name} ({})", sheet_text(S::OutputAbsent, lang)),
            SettingChange::Monitor {
                path: display.monitor_path.clone(),
                name: display.monitor_name.clone(),
            },
        ));
    }
    out
}

/// Whether `change` is the entry that the current choice selects.
pub(super) fn selected(facts: &SheetFacts, change: &SettingChange) -> bool {
    let chosen = &facts.settings.display.monitor_path;
    matches!(change, SettingChange::Monitor { path, .. } if path.eq_ignore_ascii_case(chosen))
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
        p.word(S::RowDisplay),
        Some(p.word(S::SubDisplay)),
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
