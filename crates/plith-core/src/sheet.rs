//! The settings window content as a display list with click targets, 760 x 560 DIP.
//!
//! The layout follows the drawn Idle section in `docs/design/r7/karot.html`. Everything is pure:
//! the window feeds facts and view state in and gets nodes and targets back.

use crate::draw::{ArtId, DisplayList, Ink, Node, Rect};
use crate::hotkey::HotkeyId;
use crate::lang::Lang;
use crate::monitor_choice::MonitorEntry;
use crate::settings::Settings;
use crate::settings::change::SettingChange;
use crate::theme::registry::{ResolvedTheme, ThemeId};
use crate::update::UpdateRow;
use std::sync::Arc;

mod about;
mod colour_field;
mod colour_row;
mod controls;
mod display_row;
mod field;
mod games_rows;
mod general;
mod idle;
mod keys;
mod keys_section;
mod layout;
mod list;
mod look;
mod osd;
mod pin_row;
pub(crate) mod preview;
mod recorder;

pub use colour_field::art::{FieldArt, field_art_spec, square_art, strip_art};
pub use colour_field::{
    FieldPart, FieldState, close_field, dragging, focus_hex, open_field, pointer_down,
    pointer_move, pointer_up, sync_field,
};
pub use colour_row::ColourKind;
pub use colour_row::facts::{ColourPicks, PackFacts, colour_facts};
pub use field::{FIELD_MAX, FieldOutcome, TextField};
pub use keys::{KeyOutcome, SheetKey, commit_field, focus_field, on_key};
pub use list::{close_list, open_list};
pub use look::cards::art::{CardPixels, card_art_id, card_gradient, card_px, cut_bottom_corners};
pub use look::cards::{CARD_CORNER, CARD_THUMB_H, CARD_THUMB_W, blurb_lines as card_blurb_lines};
pub use pin_row::OutputRow;
pub use recorder::{BoundRow, arm, disarm};

#[cfg(test)]
mod games_tests;
#[cfg(test)]
mod idle_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod update_tests;

/// Width of the sheet in DIP.
pub const SHEET_W: f64 = 760.0;
/// Height of the sheet in DIP.
pub const SHEET_H: f64 = 560.0;

/// The artwork id of the app icon tile drawn at the top of the About section.
pub const ICON_ART: ArtId = ArtId(0x504C_4954);
/// Side of the About icon in DIP.
pub const ICON_DIP: f64 = 56.0;

/// A section of the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Section {
    /// Language and the opening page.
    General,
    /// The colour theme.
    Look,
    /// The resting island and the welcome view.
    #[default]
    Idle,
    /// The volume and brightness display.
    Osd,
    /// The global hotkeys and the brightness step.
    Keys,
    /// Version and files.
    About,
}

impl Section {
    /// Every section in sidebar order.
    pub const ALL: [Section; 6] = [
        Section::General,
        Section::Look,
        Section::Idle,
        Section::Osd,
        Section::Keys,
        Section::About,
    ];
}

/// One theme pack as the Look row lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeCard {
    /// The pack id.
    pub id: ThemeId,
    /// The pack name, already upper case under Turkish rules in every UI language.
    pub name: String,
    /// The pack's blurb in the UI language, or in English when the pack has none in it.
    pub blurb: String,
    /// The thumbnail: the pack's whole open floor in miniature, delivered with the window.
    pub art: ArtId,
}

/// What the sheet needs to know, besides the view state.
#[derive(Debug, Clone)]
pub struct SheetFacts {
    /// The current settings.
    pub settings: Settings,
    /// The interface language in use.
    pub lang: Lang,
    /// The six resting pills in `IdleLook` order (Karot, Clock, Playing, Seal, Plain, Hidden).
    pub previews: [Arc<DisplayList>; 6],
    /// The version shown in the About section.
    pub version: &'static str,
    /// The UTC build date (`YYYY-MM-DD`), shown next to the version.
    pub build_date: &'static str,
    /// The path of the settings file.
    pub settings_path: String,
    /// Whether `--flyout` is on the command line, so the flyout row has no effect.
    pub flyout_locked: bool,
    /// Whether the last save failed.
    pub save_failed: bool,
    /// Whether the HKCU Run value starts Plith at sign in: read when the window opened and
    /// after each switch. It is not a setting of the file.
    pub autostart: bool,
    /// What the About update row shows.
    pub update: UpdateRow,
    /// The theme packs the Look row offers, in listing order.
    pub themes: Vec<ThemeCard>,
    /// The palettes of the active theme under the user's picks: the shift and refusal lines.
    pub resolved: ResolvedTheme,
    /// The user's accent and floor picks for the active theme.
    pub picks: ColourPicks,
    /// What the active pack fixes and offers.
    pub pack: PackFacts,
    /// The render outputs the pin row lists, in the audio page's order.
    pub outputs: Vec<OutputRow>,
    /// The connected monitors the display row lists, in Windows' order.
    pub monitors: Vec<MonitorEntry>,
    /// How the last registration of each hotkey went.
    pub bound: [(HotkeyId, BoundRow); HotkeyId::COUNT],
    /// The label of each hotkey's combination, in `HotkeyId::ALL` order.
    pub labels: [String; HotkeyId::COUNT],
}

/// Where keyboard focus or the pointer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusId {
    /// A sidebar entry.
    Section(Section),
    /// A control: the row, then the control index inside the row.
    Row(u8, u8),
}

/// What the window keeps between builds.
#[derive(Debug, Clone, Default)]
pub struct SheetView {
    /// The section shown.
    pub section: Section,
    /// The control with keyboard focus.
    pub focus: Option<FocusId>,
    /// The control under the pointer.
    pub hover: Option<FocusId>,
    /// The row whose dropdown list is open. Only one overlay is open at a time: opening one
    /// clears the others.
    pub open_list: Option<u8>,
    /// The custom colour field under the Vurgu or Zemin row. Only one overlay is open at a
    /// time: opening it closes the list, and opening the list closes it.
    pub colour_field: Option<FieldState>,
    /// The city field being edited.
    pub field: TextField,
    /// Whether the caret is shown now. Core has no clock: the window flips it (about every half
    /// second while the field has focus) and resets it on a key.
    pub caret_on: bool,
    /// Width in DIP of the field text before the caret, measured by the window with the field's
    /// font (core has no text measurement).
    pub caret_x: f64,
    /// Width in DIP of the whole field text, for the selection fill; measured like `caret_x`.
    pub text_w: f64,
    /// The hotkey whose recorder row is armed: keys go to the recorder first.
    pub recording: Option<HotkeyId>,
}

/// What a click does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetAction {
    /// Show a section.
    Section(Section),
    /// Change a setting.
    Change(SettingChange),
    /// Open the dropdown list of a row.
    OpenList(u8),
    /// Close the open dropdown list without a change.
    CloseList,
    /// Focus the city field.
    FocusField,
    /// Open the settings folder.
    OpenFolder,
    /// Turn start with Windows on or off (the Run value, not a setting of the file).
    Autostart(bool),
    /// Check for an update now.
    UpdateCheck,
    /// Download and start the installer of the ready update.
    UpdateInstall,
    /// Open (or close) the custom colour field of a colour row.
    OpenField(ColourKind),
    /// A press on the field's square or strip starts a drag; the click itself does nothing.
    Drag(FieldPart),
    /// Focus the hex box of the colour field.
    FocusHex,
    /// Arm the recorder row of a hotkey.
    Record(HotkeyId),
}

/// A clickable rectangle.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetTarget {
    /// Where it is.
    pub rect: Rect,
    /// Its identity for focus and hover.
    pub id: FocusId,
    /// What a click does.
    pub action: SheetAction,
}

/// The first target containing the point, no slack.
#[must_use]
pub fn sheet_hit(targets: &[SheetTarget], x: f64, y: f64) -> Option<&SheetTarget> {
    targets.iter().find(|t| {
        x >= t.rect.x && x < t.rect.x + t.rect.w && y >= t.rect.y && y < t.rect.y + t.rect.h
    })
}

fn outline(r: Rect, ink: Ink) -> Node {
    let (x0, y0, x1, y1) = (r.x + 0.5, r.y + 0.5, r.x + r.w - 0.5, r.y + r.h - 0.5);
    Node::Stroke {
        points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)],
        width: 1.0,
        ink,
        dashed: false,
    }
}

/// Builds the sheet for the view's section and the click targets over it.
#[must_use]
pub fn sheet_build(facts: &SheetFacts, view: &SheetView) -> (DisplayList, Vec<SheetTarget>) {
    let mut p = controls::Page::new(facts.lang);
    layout::chrome(&mut p, facts, view);
    match view.section {
        Section::General => general::build(&mut p, facts, view),
        Section::Look => look::build(&mut p, facts, view),
        Section::Idle => idle::build(&mut p, facts, view),
        Section::Osd => osd::build(&mut p, facts, view),
        Section::Keys => keys_section::build(&mut p, facts, view),
        Section::About => about::build(&mut p, facts),
    }
    let (mut nodes, mut targets) = (p.nodes, p.targets);
    if !p.over.is_empty() {
        nodes.extend(p.over);
        targets = list::modal(p.over_targets);
    }
    for t in targets
        .iter()
        .filter(|t| !matches!(t.action, SheetAction::CloseList | SheetAction::Drag(_)))
    {
        if view.focus == Some(t.id) {
            nodes.push(outline(t.rect, Ink::Ink));
        } else if view.hover == Some(t.id) {
            nodes.push(outline(t.rect, Ink::Border));
        }
    }
    let list = DisplayList {
        nodes,
        size: (SHEET_W, SHEET_H),
    };
    (list, targets)
}
