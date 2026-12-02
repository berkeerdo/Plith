//! The OSD section: the on-screen display and the Windows flyout.

use super::controls::{Page, TOGGLE_W, Word, choice_w, word};
use super::games_rows;
use super::layout::FIRST_ROW;
use super::pin_row;
use super::{SheetFacts, SheetView};
use crate::lang::sheet::{SheetText as S, seconds_label};
use crate::settings::FlyoutPref;
use crate::settings::change::SettingChange;
use crate::settings::display::OsdHold;

pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView) {
    let s = &facts.settings;
    let mut t = FIRST_ROW;
    p.rule(t);

    let h = p.head_beside(
        t,
        p.word(S::RowOsd),
        Some(p.word(S::SubOsd)),
        true,
        TOGGLE_W,
    );
    p.toggle(0, t, s.osd, SettingChange::Osd(!s.osd), true);
    t += h;
    p.rule(t);

    let flyout_on = s.osd && !facts.flyout_locked;
    let hide = s.flyout == FlyoutPref::Hide;
    let to = if hide {
        FlyoutPref::Off
    } else {
        FlyoutPref::Hide
    };
    let h = p.head_beside(
        t,
        p.word(S::RowHideWindows),
        Some(p.word(S::SubHideWindows)),
        flyout_on,
        TOGGLE_W,
    );
    p.toggle(1, t, hide, SettingChange::Flyout(to), flyout_on);
    t += h;
    p.rule(t);

    t += pin_row::build(p, facts, view, t);
    p.rule(t);

    let words: Vec<Word> = OsdHold::ALL
        .into_iter()
        .map(|d| {
            word(
                seconds_label(u32::from(d.ms()), facts.lang),
                s.display.osd_hold == d,
                SettingChange::OsdHold(d),
            )
        })
        .collect();
    let ctl = choice_w(&words);
    let h = p.head_beside(
        t,
        p.word(S::RowOsdHold),
        Some(p.word(S::SubOsdHold)),
        s.osd,
        ctl,
    );
    t += h + p.choice(HOLD_ROW, t, words, s.osd);
    p.rule(t);

    games_rows::build(p, facts, t);
}

/// The row index of the Ekranda kalma choice.
const HOLD_ROW: u8 = 3;
