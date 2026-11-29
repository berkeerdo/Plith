//! Geometry shared by every section and the chrome: sidebar, vertical rule and heading.

use super::controls::{Page, rect};
use super::{FocusId, ICON_ART, SHEET_H, Section, SheetAction, SheetFacts, SheetTarget, SheetView};
use crate::draw::{Align, Ink, Node, TextStyle};
use crate::lang::sheet::{SheetText as S, sheet_text};

/// Left edge of the content column.
pub(super) const X: f64 = 204.0;
/// Right edge of the content column.
pub(super) const R: f64 = 732.0;
/// Width of the sidebar; its rule is drawn here.
pub(super) const SIDE_W: f64 = 176.0;
/// Height of every row, with or without a sub line.
pub(super) const ROW: f64 = 56.0;
/// Where the first row of a section with no header block starts.
pub(super) const FIRST_ROW: f64 = 92.0;
/// Side of the brand icon in the sidebar.
const BRAND_DIP: f64 = 28.0;
/// Top of the first sidebar entry.
pub(super) const NAV_Y: f64 = 68.0;
/// Distance between sidebar entries.
pub(super) const NAV_STEP: f64 = 36.0;
/// Height of a sidebar entry.
const NAV_H: f64 = 34.0;

fn section_text(s: Section) -> S {
    match s {
        Section::General => S::SectionGeneral,
        Section::Look => S::SectionLook,
        Section::Idle => S::SectionIdle,
        Section::Osd => S::SectionOsd,
        Section::Keys => S::SectionKeys,
        Section::About => S::SectionAbout,
    }
}

fn line_text(s: Section) -> S {
    match s {
        Section::General => S::LineGeneral,
        Section::Look => S::LineLook,
        Section::Idle => S::LineIdle,
        Section::Osd => S::LineOsd,
        Section::Keys => S::LineKeys,
        Section::About => S::LineAbout,
    }
}

/// The sidebar, its rule and the heading with the line (or the save error) under it.
pub(super) fn chrome(p: &mut Page, facts: &SheetFacts, view: &SheetView) {
    let lang = facts.lang;
    p.nodes.push(Node::Image {
        rect: rect(20.0, 20.0, BRAND_DIP, BRAND_DIP),
        art: ICON_ART,
    });
    p.text(
        rect(58.0, 24.0, 100.0, 20.0),
        "Plith",
        TextStyle::Strong,
        Ink::Ink,
        Align::Start,
    );
    for (i, s) in Section::ALL.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // six sections
        let y = NAV_Y + i as f64 * NAV_STEP;
        let entry = rect(12.0, y, SIDE_W - 24.0, NAV_H);
        let active = s == view.section;
        if active {
            p.nodes.push(Node::Fill {
                rect: entry,
                radius: 6.0,
                ink: Ink::FloorHigh,
            });
            p.nodes.push(Node::Fill {
                rect: rect(24.0, y + (NAV_H - 6.0) / 2.0, 6.0, 6.0),
                radius: 0.0,
                ink: Ink::Flow,
            });
        }
        p.text(
            rect(40.0, y + 8.0, SIDE_W - 56.0, 18.0),
            sheet_text(section_text(s), lang),
            TextStyle::Name,
            if active { Ink::Ink } else { Ink::Muted },
            Align::Start,
        );
        p.targets.push(SheetTarget {
            rect: entry,
            id: FocusId::Section(s),
            action: SheetAction::Section(s),
        });
    }
    p.stroke(vec![(SIDE_W, 0.0), (SIDE_W, SHEET_H)], Ink::Border);
    p.text(
        rect(X, 32.0, 500.0, 26.0),
        sheet_text(section_text(view.section), lang),
        TextStyle::Heading,
        Ink::Ink,
        Align::Start,
    );
    let (line, ink) = if facts.save_failed {
        (sheet_text(S::SaveError, lang), Ink::Muted)
    } else {
        (sheet_text(line_text(view.section), lang), Ink::Faint)
    };
    p.text(
        rect(X, 58.0, R - X, 16.0),
        line,
        TextStyle::Body,
        ink,
        Align::Start,
    );
}
