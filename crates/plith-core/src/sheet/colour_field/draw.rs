//! The knobs and the hex box of the colour field.

use super::HEX_FOCUS;
use super::{FieldState, HEX_BOX};
use crate::draw::{Align, Ink, Node, Rect, TextStyle};
use crate::sheet::SheetView;
use crate::sheet::controls::{Page, rect};

/// Diameter of the square's knob, its white ring included.
const KNOB: f64 = 10.0;
/// Thickness of the knob's white ring.
const KNOB_RING: f64 = 2.0;
/// Thickness of the black outline around knobs.
const OUTLINE: f64 = 1.0;
/// Width and height of the strip's knob.
const BAR: (f64, f64) = (4.0, 16.0);
/// Side of the colour chip in the hex box.
const CHIP: f64 = 14.0;
/// Space between the box edge and the chip, and between the chip and the text.
const HEX_PAD: f64 = 8.0;
/// Estimated advance of one mono 12 character with its tracking, for the caret.
const MONO_ADVANCE: f64 = 7.92;
const WHITE: Ink = Ink::Fixed([255, 255, 255]);
const BLACK: Ink = Ink::Fixed([0, 0, 0]);

fn circle(p: &mut Page, centre: (f64, f64), d: f64, ink: Ink) {
    p.nodes.push(Node::Fill {
        rect: rect(centre.0 - d / 2.0, centre.1 - d / 2.0, d, d),
        radius: d / 2.0,
        ink,
    });
}

/// The knob on the square and the bar on the strip, at the state's pick.
pub(super) fn knobs(p: &mut Page, state: &FieldState, (square, strip): (Rect, Rect)) {
    let at = (
        square.x + state.s * square.w,
        square.y + (1.0 - state.l) * square.h,
    );
    circle(p, at, KNOB + 2.0 * OUTLINE, BLACK);
    circle(p, at, KNOB, WHITE);
    circle(p, at, KNOB - 2.0 * KNOB_RING, Ink::Fixed(state.colour().0));
    let x = strip.x + state.hue / 360.0 * strip.w;
    let y = strip.y + strip.h / 2.0;
    let bar = |grow: f64, ink: Ink| Node::Fill {
        rect: rect(
            x - BAR.0 / 2.0 - grow,
            y - BAR.1 / 2.0 - grow,
            BAR.0 + 2.0 * grow,
            BAR.1 + 2.0 * grow,
        ),
        radius: 1.5 + grow,
        ink,
    };
    p.nodes.push(bar(OUTLINE, BLACK));
    p.nodes.push(bar(0.0, WHITE));
}

/// The hex box: an `Ink` border, a chip of the colour shown, the text and, while it has focus,
/// the selection or the caret.
pub(super) fn hex_box(p: &mut Page, view: &SheetView, state: &FieldState, at: Rect) {
    debug_assert!((at.w - HEX_BOX.0).abs() < f64::EPSILON);
    p.nodes.push(Node::Fill {
        rect: at,
        radius: 6.0,
        ink: Ink::Ink,
    });
    p.nodes.push(Node::Fill {
        rect: rect(at.x + 1.0, at.y + 1.0, at.w - 2.0, at.h - 2.0),
        radius: 5.0,
        ink: Ink::Floor,
    });
    p.nodes.push(Node::Fill {
        rect: rect(at.x + HEX_PAD, at.y + (at.h - CHIP) / 2.0, CHIP, CHIP),
        radius: 3.0,
        ink: Ink::Fixed(state.colour().0),
    });
    let text_x = at.x + HEX_PAD + CHIP + HEX_PAD;
    let text_w = at.x + at.w - HEX_PAD - text_x;
    let typed = &state.hex.text;
    #[allow(clippy::cast_precision_loss)] // seven characters
    let width = |n: usize| n as f64 * MONO_ADVANCE;
    let focused = view.focus == Some(HEX_FOCUS);
    if focused && state.hex.all && !typed.is_empty() {
        p.nodes.push(Node::Fill {
            rect: rect(
                text_x,
                at.y + 6.0,
                width(typed.chars().count()).min(text_w),
                16.0,
            ),
            radius: 0.0,
            ink: Ink::Track,
        });
    }
    p.text(
        rect(text_x, at.y + 6.0, text_w, 16.0),
        typed,
        TextStyle::Step,
        Ink::Ink,
        Align::Start,
    );
    if focused && view.caret_on {
        p.nodes.push(Node::Fill {
            rect: rect(
                text_x + width(state.hex.caret).min(text_w),
                at.y + 6.0,
                1.0,
                16.0,
            ),
            radius: 0.0,
            ink: Ink::Ink,
        });
    }
}
