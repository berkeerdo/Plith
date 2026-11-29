//! The OSD section: the on-screen display and the Windows flyout.

use super::controls::{Page, TOGGLE_W};
use super::layout::FIRST_ROW;
use super::pin_row;
use super::{SheetFacts, SheetView};
use crate::lang::sheet::SheetText as S;
use crate::settings::FlyoutPref;
use crate::settings::change::SettingChange;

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
}
