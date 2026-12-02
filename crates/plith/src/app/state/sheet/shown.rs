//! What a published settings list was built from, besides the previews, so a change in any of
//! it marks the window for a rebuild.

use plith_core::hotkey::HotkeyId;
use plith_core::lang::Lang;
use plith_core::monitor_choice::MonitorEntry;
use plith_core::settings::Settings;
use plith_core::sheet::{BoundRow, OutputRow, SheetFacts};
use plith_core::theme::solve::Shift;
use plith_core::update::UpdateRow;

/// The facts a list was last built with: the settings, the language, a failed save, the start
/// with Windows switch, the update row and what the solve made of the accent and the floor (the
/// Windows accent moves these without touching the settings).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Shown {
    settings: Settings,
    lang: Lang,
    save_failed: bool,
    autostart: bool,
    update: UpdateRow,
    accent_shift: Shift,
    floor_refused: bool,
    flow: [f32; 4],
    outputs: Vec<OutputRow>,
    monitors: Vec<MonitorEntry>,
    bound: [(HotkeyId, BoundRow); HotkeyId::COUNT],
    labels: [String; HotkeyId::COUNT],
}

pub(super) fn shown(facts: &SheetFacts) -> Shown {
    Shown {
        settings: facts.settings.clone(),
        lang: facts.lang,
        save_failed: facts.save_failed,
        autostart: facts.autostart,
        update: facts.update,
        accent_shift: facts.resolved.accent_shift,
        floor_refused: facts.resolved.floor_refused,
        flow: facts.resolved.open.flow,
        outputs: facts.outputs.clone(),
        monitors: facts.monitors.clone(),
        bound: facts.bound,
        labels: facts.labels.clone(),
    }
}
