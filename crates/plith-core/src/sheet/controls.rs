//! The page builder and the four controls: choice group, toggle, text field and button.
//!
//! A row starts at its top rule and is 56 high: the label sits 10 below it (19 without a sub line),
//! the sub line 29 below, the control centred on the row.

use super::layout::{R, ROW, X};
use super::{FocusId, SheetAction, SheetTarget};
use crate::draw::{Align, Ink, Node, Rect, TextStyle, Trim};
use crate::lang::Lang;
use crate::lang::sheet::{SheetText as S, sheet_text};
use crate::settings::change::SettingChange;
use std::sync::Arc;

/// Room of a choice group's box before it wraps.
const CHOICE_W: f64 = 420.0;
/// Advance of one mono caption character, with its tracking.
const ADVANCE: f64 = 7.4;
/// Side padding inside a choice word's cell.
const CELL_PAD: f64 = 9.0;
/// Gap between the cells of a segment box.
const CELL_GAP: f64 = 2.0;
/// Border plus padding between a segment box and its cells.
const BOX_INSET: f64 = 3.0;
/// Height of a choice cell.
const CELL_H: f64 = 24.0;
/// Distance between wrapped boxes of a choice group.
const LINE_STEP: f64 = 40.0;
/// Corner radius of a segment box and of a button.
const BOX_RADIUS: f64 = 6.0;
/// Corner radius of a selected cell.
const CELL_RADIUS: f64 = 4.0;
/// Side padding of a button's caption.
const BUTTON_PAD: f64 = 12.0;
/// Height of a button box.
const BUTTON_H: f64 = 30.0;
/// Width and height of a switch.
const SWITCH: (f64, f64) = (36.0, 20.0);
/// Side of a switch knob.
const KNOB: f64 = 12.0;
/// Room of a row label at most.
const LABEL_ROOM: f64 = 300.0;
/// Distance between a row's text and its control.
pub(super) const HEAD_GAP: f64 = 8.0;
/// Distance between wrapped lines of a sub line.
const SUB_STEP: f64 = 15.0;
/// Width a toggle takes at the right edge, with its hit slack.
pub(super) const TOGGLE_W: f64 = 40.0;
/// Travel of the knob from off to on.
const KNOB_TRAVEL: f64 = 16.0;

/// A rectangle from its parts.
pub(super) fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

/// One word of a choice group.
pub(super) struct Word {
    /// The caption.
    pub text: String,
    /// Whether it is the picked one.
    pub on: bool,
    /// What a click does.
    pub action: SheetAction,
}

/// What is drawn inside a focused text field besides its text, as offsets from the text start.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct FieldMark {
    /// Width of the selection fill behind the text.
    pub select_w: Option<f64>,
    /// Where the caret is.
    pub caret_x: Option<f64>,
}

/// The nodes and targets built so far.
pub(super) struct Page {
    pub nodes: Vec<Node>,
    pub targets: Vec<SheetTarget>,
    /// Nodes of an open overlay, drawn after everything else.
    pub over: Vec<Node>,
    /// Targets of the open overlay; they replace `targets` while it is open.
    pub over_targets: Vec<SheetTarget>,
    pub lang: Lang,
}

impl Page {
    pub fn new(lang: Lang) -> Self {
        Self {
            nodes: Vec::new(),
            targets: Vec::new(),
            over: Vec::new(),
            over_targets: Vec::new(),
            lang,
        }
    }

    pub fn text(&mut self, r: Rect, s: &str, style: TextStyle, ink: Ink, align: Align) {
        self.push_text(r, s, (style, ink), (align, Trim::End));
    }

    fn push_text(&mut self, r: Rect, s: &str, look: (TextStyle, Ink), place: (Align, Trim)) {
        self.nodes.push(Node::Text {
            rect: r,
            text: Arc::from(s),
            style: look.0,
            ink: look.1,
            align: place.0,
            trim: place.1,
        });
    }

    pub fn stroke(&mut self, points: Vec<(f64, f64)>, ink: Ink) {
        self.nodes.push(Node::Stroke {
            points,
            width: 1.0,
            ink,
            dashed: false,
        });
    }

    pub fn word(&self, id: S) -> &'static str {
        sheet_text(id, self.lang)
    }

    /// A rule across the content column.
    pub fn rule(&mut self, y: f64) {
        self.stroke(vec![(X, y), (R, y)], Ink::Border);
    }

    /// The label and optional sub line of a row that has no control; returns the row height.
    pub fn head(&mut self, t: f64, label: &str, sub: Option<&str>, live: bool) -> f64 {
        self.head_beside(t, label, sub, live, 0.0)
    }

    /// The label and optional sub line of the row at `t` whose control takes the right `ctl` DIP
    /// of the content column. The label and sub line stay `HEAD_GAP` clear of it: a sub line
    /// that would reach it wraps by words, and the row grows by the lines it needs. Returns the
    /// row height.
    pub fn head_beside(
        &mut self,
        t: f64,
        label: &str,
        sub: Option<&str>,
        live: bool,
        ctl: f64,
    ) -> f64 {
        let room = if ctl > 0.0 {
            R - ctl - HEAD_GAP - X
        } else {
            R - X
        };
        let ink = if live { Ink::Ink } else { Ink::Faint };
        let label_y = if sub.is_some() { t + 10.0 } else { t + 19.0 };
        self.text(
            rect(X, label_y, LABEL_ROOM.min(room), 18.0),
            label,
            TextStyle::Name,
            ink,
            Align::Start,
        );
        let Some(sub) = sub else { return ROW };
        let lines = wrap_words(sub, room);
        for (n, line) in lines.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // a few lines
            let dy = n as f64 * SUB_STEP;
            self.push_text(
                rect(X, t + 29.0 + dy, room, 16.0),
                line,
                (TextStyle::Body, Ink::Faint),
                (Align::Start, Trim::Middle),
            );
        }
        #[allow(clippy::cast_precision_loss)] // a few lines
        let need = 49.0 + (lines.len() - 1) as f64 * SUB_STEP;
        ROW.max(need)
    }

    pub(super) fn target(&mut self, r: Rect, id: FocusId, action: SheetAction) {
        self.targets.push(SheetTarget {
            rect: r,
            id,
            action,
        });
    }

    /// A choice group of segment boxes right-aligned at the content edge, wrapped onto more
    /// boxes when it does not fit. Returns the extra height of the wrapped boxes.
    #[allow(clippy::cast_precision_loss)] // a handful of lines
    pub fn choice(&mut self, row: u8, t: f64, words: Vec<Word>, live: bool) -> f64 {
        let widths: Vec<f64> = words.iter().map(|w| cell_w(&w.text)).collect();
        let lines = wrap(&widths);
        let mut index = 0u8;
        let mut words = words.into_iter();
        for (n, line) in lines.iter().enumerate() {
            let dy = n as f64 * LINE_STEP;
            let inner = line.iter().sum::<f64>() + CELL_GAP * line.len().saturating_sub(1) as f64;
            let outer = inner + 2.0 * BOX_INSET;
            let frame = rect(R - outer, t + dy + 13.0, outer, CELL_H + 2.0 * BOX_INSET);
            self.bordered(frame, BOX_RADIUS, live);
            let mut x = frame.x + BOX_INSET;
            for &w in line {
                let word = words.next().expect("one width per word");
                self.choice_word(row, index, (x, t + dy, w), &word, live);
                index += 1;
                x += w + CELL_GAP;
            }
        }
        (lines.len() - 1) as f64 * LINE_STEP
    }

    /// A rounded box with a 1 DIP border over the floor.
    pub(super) fn bordered(&mut self, r: Rect, radius: f64, live: bool) {
        let border = if live { Ink::Track } else { Ink::FaintTrack };
        self.nodes.push(Node::Fill {
            rect: r,
            radius,
            ink: border,
        });
        self.nodes.push(Node::Fill {
            rect: rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0),
            radius: radius - 1.0,
            ink: Ink::Floor,
        });
    }

    fn choice_word(&mut self, row: u8, ctl: u8, at: (f64, f64, f64), word: &Word, live: bool) {
        let (x, t, w) = at;
        let cell = rect(x, t + 16.0, w, CELL_H);
        let on = word.on && live;
        if on {
            self.nodes.push(Node::Fill {
                rect: cell,
                radius: CELL_RADIUS,
                ink: Ink::Ink,
            });
        }
        let ink = match (on, live) {
            (true, _) => Ink::Floor,
            (false, true) => Ink::Muted,
            (false, false) => Ink::Faint,
        };
        self.text(
            rect(x, t + 21.0, w, 14.0),
            &word.text,
            TextStyle::Label,
            ink,
            Align::Center,
        );
        if live {
            self.target(cell, FocusId::Row(row, ctl), word.action.clone());
        }
    }

    /// A toggle: a 36 by 20 switch, a `Floor` knob on the right over an `Ink` fill when on, a
    /// `Muted` knob on the left inside a `Track` border when off.
    pub fn toggle(&mut self, row: u8, t: f64, on: bool, to: SettingChange, live: bool) {
        self.toggle_to(row, t, on, SheetAction::Change(to), live);
    }

    /// A toggle whose click is any action, for a switch that is not a setting of the file.
    pub fn toggle_to(&mut self, row: u8, t: f64, on: bool, to: SheetAction, live: bool) {
        let sw = rect(R - SWITCH.0, t + 18.0, SWITCH.0, SWITCH.1);
        let radius = SWITCH.1 / 2.0;
        let knob = if on {
            let fill = if live { Ink::Ink } else { Ink::Faint };
            self.nodes.push(Node::Fill {
                rect: sw,
                radius,
                ink: fill,
            });
            Ink::Floor
        } else {
            self.bordered(sw, radius, live);
            if live { Ink::Muted } else { Ink::Faint }
        };
        let left = if on { 3.0 + KNOB_TRAVEL } else { 3.0 };
        self.nodes.push(Node::Fill {
            rect: rect(sw.x + left, sw.y + (SWITCH.1 - KNOB) / 2.0, KNOB, KNOB),
            radius: KNOB / 2.0,
            ink: knob,
        });
        if live {
            let hit = rect(R - TOGGLE_W, t + 16.0, TOGGLE_W, CELL_H);
            self.target(hit, FocusId::Row(row, 0), to);
        }
    }

    /// A button box at the right edge, at least 60 wide and wider for a long word. Returns its
    /// width, so a caption can sit to its left.
    pub fn button(&mut self, row: u8, ctl: u8, t: f64, word: &str, action: SheetAction) -> f64 {
        let w = button_w(word);
        let r = rect(R - w, t + 13.0, w, BUTTON_H);
        self.bordered(r, BOX_RADIUS, true);
        self.text(
            rect(r.x + 1.0, t + 21.0, w - 2.0, 14.0),
            word,
            TextStyle::Label,
            Ink::Ink,
            Align::Center,
        );
        self.target(r, FocusId::Row(row, ctl), action);
        w
    }

    /// A one line text field box at `(x, y)`, 240 wide, showing `shown`, with the selection
    /// behind the text and the caret over it when `mark` has them.
    pub fn field(&mut self, id: (u8, u8), at: (f64, f64), shown: &str, mark: FieldMark) {
        let (x, y) = at;
        let r = rect(x, y, 240.0, 26.0);
        self.nodes.push(Node::Fill {
            rect: r,
            radius: 0.0,
            ink: Ink::Floor,
        });
        self.nodes.push(super::outline(r, Ink::Border));
        if let Some(w) = mark.select_w {
            self.nodes.push(Node::Fill {
                rect: rect(x + 10.0, y + 4.0, w.clamp(0.0, 220.0), 18.0),
                radius: 0.0,
                ink: Ink::Track,
            });
        }
        self.text(
            rect(x + 10.0, y + 5.0, 220.0, 16.0),
            shown,
            TextStyle::Body,
            Ink::Ink,
            Align::Start,
        );
        if let Some(cx) = mark.caret_x {
            self.nodes.push(Node::Fill {
                rect: rect(x + 10.0 + cx.clamp(0.0, 220.0), y + 5.0, 1.0, 16.0),
                radius: 0.0,
                ink: Ink::Ink,
            });
        }
        self.target(r, FocusId::Row(id.0, id.1), SheetAction::FocusField);
    }
}

/// Estimated advance of one `Body` character (sans 12), above the real average so that an
/// estimated line is never shorter than the drawn one.
pub(super) const BODY_ADVANCE: f64 = 6.6;

/// Estimated width of a `Body` line.
#[cfg(test)]
#[allow(clippy::cast_precision_loss)] // a few characters
pub(super) fn body_w(text: &str) -> f64 {
    text.chars().count() as f64 * BODY_ADVANCE
}

/// Breaks `text` at spaces into lines of at most `room` estimated DIP; a word wider than the
/// room keeps a line of its own.
fn wrap_words(text: &str, room: f64) -> Vec<String> {
    wrap_with(text, room, BODY_ADVANCE)
}

/// Like [`wrap_words`] for text whose characters advance `advance` DIP each.
#[allow(clippy::cast_precision_loss)] // a few characters
pub(super) fn wrap_with(text: &str, room: f64, advance: f64) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("never empty");
        if line.is_empty() {
            word.clone_into(line);
        } else if format!("{line} {word}").chars().count() as f64 * advance > room {
            lines.push(word.to_owned());
        } else {
            line.push(' ');
            line.push_str(word);
        }
    }
    lines
}

/// Width of the widest segment box of a choice group, wrapped as `choice` wraps it.
pub(super) fn choice_w(words: &[Word]) -> f64 {
    let widths: Vec<f64> = words.iter().map(|w| cell_w(&w.text)).collect();
    wrap(&widths).iter().map(|l| box_w(l)).fold(0.0, f64::max)
}

/// Width of a segment box around cells of the given widths.
#[allow(clippy::cast_precision_loss)] // a handful of cells
fn box_w(cells: &[f64]) -> f64 {
    cells.iter().sum::<f64>() + CELL_GAP * cells.len().saturating_sub(1) as f64 + 2.0 * BOX_INSET
}

/// Width of a button box around a caption.
pub(super) fn button_w(word: &str) -> f64 {
    (chars(word) * ADVANCE + 2.0 * BUTTON_PAD + 2.0).max(60.0)
}

/// Number of characters of a caption.
#[allow(clippy::cast_precision_loss)] // a few characters
fn chars(text: &str) -> f64 {
    text.chars().count() as f64
}

/// Width of one choice word's cell.
fn cell_w(text: &str) -> f64 {
    chars(text) * ADVANCE + 2.0 * CELL_PAD
}

/// Groups cell widths into boxes of at most `CHOICE_W` (a lone wide cell still gets a box).
fn wrap(widths: &[f64]) -> Vec<Vec<f64>> {
    let room = CHOICE_W - 2.0 * BOX_INSET;
    let mut lines: Vec<Vec<f64>> = vec![Vec::new()];
    let mut used = 0.0;
    for &w in widths {
        let line = lines.last_mut().expect("never empty");
        let need = if line.is_empty() {
            w
        } else {
            used + CELL_GAP + w
        };
        if !line.is_empty() && need > room {
            lines.push(vec![w]);
            used = w;
        } else {
            line.push(w);
            used = need;
        }
    }
    lines
}

/// A choice word that changes a setting.
pub(super) fn word(text: impl Into<String>, on: bool, change: SettingChange) -> Word {
    Word {
        text: text.into(),
        on,
        action: SheetAction::Change(change),
    }
}

#[cfg(test)]
mod tests;
