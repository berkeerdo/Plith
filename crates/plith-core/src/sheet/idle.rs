//! The Idle section: the six look previews and the welcome view settings.

use super::controls::{FieldMark, Page, TOGGLE_W, Word, choice_w, rect, word};
use super::layout::{R, X};
use super::preview::pill_preview;
use super::{SheetAction, SheetFacts, SheetView};
use crate::draw::{Align, Ink, StationMark, TextStyle};
use crate::lang::Text;
use crate::lang::sheet::{SheetText as S, sheet_text};
use crate::lang::text;
use crate::settings::change::SettingChange;
use crate::settings::{HeadSlot, IdleLook, LocationMode, RunSpan, Settings, TempUnit};

/// Scale of a preview inset: 200 x 32 becomes 84 x 13.4.
const PREVIEW_SCALE: f64 = 0.42;
/// The looks in preview order, with their names.
const LOOKS: [(IdleLook, Text); 6] = [
    (IdleLook::Karot, Text::LookKarot),
    (IdleLook::Clock, Text::LookClock),
    (IdleLook::Playing, Text::LookPlaying),
    (IdleLook::Seal, Text::LookSeal),
    (IdleLook::Plain, Text::LookPlain),
    (IdleLook::Hidden, Text::LookHidden),
];
const CELL_W: f64 = 86.0;
const CELL_H: f64 = 44.0;
const CELL_Y: f64 = 100.0;
/// Where the first rule of the rows sits, under the preview note.
const ROWS_Y: f64 = 172.0;

fn previews(p: &mut Page, facts: &SheetFacts) {
    p.text(
        rect(X, 86.0, 300.0, 12.0),
        p.word(S::CaptionClosed),
        TextStyle::Label,
        Ink::Faint,
        Align::Start,
    );
    let gap = (R - X - 6.0 * CELL_W) / 5.0;
    for (i, (look, name)) in LOOKS.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // six cells
        let x = X + i as f64 * (CELL_W + gap);
        let on = facts.settings.look == look;
        let cell = rect(x, CELL_Y, CELL_W, CELL_H);
        p.nodes.push(super::outline(
            cell,
            if on { Ink::Ink } else { Ink::Border },
        ));
        p.nodes.extend(pill_preview(
            look,
            facts.previews[i].clone(),
            (x + 1.0, CELL_Y + 8.0),
            PREVIEW_SCALE,
        ));
        let mark = if on {
            StationMark::Filled
        } else {
            StationMark::Hollow
        };
        p.station(
            x + 10.0,
            CELL_Y + 34.0,
            mark,
            if on { Ink::Ink } else { Ink::Faint },
        );
        p.text(
            rect(x + 20.0, CELL_Y + 28.0, 64.0, 12.0),
            text(name, facts.lang),
            TextStyle::Label,
            if on { Ink::Ink } else { Ink::Faint },
            Align::Start,
        );
        #[allow(clippy::cast_possible_truncation)] // six cells
        let id = super::FocusId::Row(0, i as u8);
        p.targets.push(super::SheetTarget {
            rect: cell,
            id,
            action: SheetAction::Change(SettingChange::Look(look)),
        });
    }
    p.text(
        rect(X, 150.0, R - X, 16.0),
        p.word(S::PreviewNote),
        TextStyle::Body,
        Ink::Faint,
        Align::Start,
    );
}

/// The span, head and unit choice rows, which have no sub line of their own besides the text.
fn choice_row(p: &mut Page, t: f64, row: u8, label: S, sub: Option<S>, words: Vec<Word>) -> f64 {
    let ctl = choice_w(&words);
    let h = p.head_beside(t, p.word(label), sub.map(|s| p.word(s)), true, ctl);
    let t = t + h + p.choice(row, t, words, true);
    p.rule(t);
    t
}

pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView) {
    let s = &facts.settings;
    previews(p, facts);
    let mut t = ROWS_Y;
    p.rule(t);

    let lang = p.lang;
    let w = |id, on, c| word(sheet_text(id, lang), on, c);
    let words = vec![
        w(
            S::WordHours3,
            s.span == RunSpan::Three,
            SettingChange::Span(RunSpan::Three),
        ),
        w(
            S::WordHours6,
            s.span == RunSpan::Six,
            SettingChange::Span(RunSpan::Six),
        ),
        w(
            S::WordAllDay,
            s.span == RunSpan::Day,
            SettingChange::Span(RunSpan::Day),
        ),
    ];
    t = choice_row(p, t, 1, S::RowStrip, Some(S::SubStrip), words);

    let slots = [
        (S::WordAuto, HeadSlot::Auto),
        (S::WordWeather, HeadSlot::Weather),
        (S::WordSound, HeadSlot::Sound),
        (S::WordPlaying, HeadSlot::Playing),
        (S::WordEmpty, HeadSlot::Empty),
    ];
    let words = slots
        .into_iter()
        .map(|(id, slot)| w(id, s.head == slot, SettingChange::Head(slot)))
        .collect();
    t = choice_row(p, t, 2, S::RowTopRight, Some(S::SubTopRight), words);

    t = toggle_rows(p, s, t);
    t = location_row(p, facts, view, t);

    let words = vec![
        w(
            S::WordCelsius,
            s.unit == TempUnit::C,
            SettingChange::Unit(TempUnit::C),
        ),
        w(
            S::WordFahrenheit,
            s.unit == TempUnit::F,
            SettingChange::Unit(TempUnit::F),
        ),
    ];
    choice_row(p, t, 6, S::RowUnit, None, words);
}

/// The plays and weather toggle rows; returns the top of the next row.
fn toggle_rows(p: &mut Page, cfg: &Settings, mut t: f64) -> f64 {
    let rows = [
        (
            3,
            S::RowPlayed,
            S::SubPlayed,
            cfg.plays,
            SettingChange::Plays(!cfg.plays),
        ),
        (
            4,
            S::RowWeather,
            S::SubWeather,
            cfg.weather,
            SettingChange::Weather(!cfg.weather),
        ),
    ];
    for (row, label, sub, on, to) in rows {
        let height = p.head_beside(t, p.word(label), Some(p.word(sub)), true, TOGGLE_W);
        p.toggle(row, t, on, to, true);
        t += height;
        p.rule(t);
    }
    t
}

/// The location row; the city field gets its own line under it while the city mode is picked.
fn location_row(p: &mut Page, facts: &SheetFacts, view: &SheetView, mut t: f64) -> f64 {
    let s = &facts.settings;
    let modes = [
        (S::WordWindows, LocationMode::Windows),
        (S::WordIp, LocationMode::Ip),
        (S::WordCity, LocationMode::City),
    ];
    let words: Vec<_> = modes
        .into_iter()
        .map(|(id, m)| word(p.word(id), s.location == m, SettingChange::Location(m)))
        .collect();
    let ctl = choice_w(&words);
    let h = p.head_beside(
        t,
        p.word(S::RowLocation),
        Some(p.word(S::SubLocation)),
        true,
        ctl,
    );
    let extra = p.choice(5, t, words, true);
    t += h + extra;
    if s.location == LocationMode::City {
        let editing = view.focus == Some(super::FocusId::Row(5, 3));
        let shown = if editing { &view.field.text } else { &s.city };
        let mark = FieldMark {
            select_w: (editing && view.field.all).then_some(view.text_w),
            caret_x: (editing && view.caret_on).then_some(view.caret_x),
        };
        p.field((5, 3), (X, t - 6.0), shown, mark);
        t += 34.0;
    }
    p.rule(t);
    t
}
