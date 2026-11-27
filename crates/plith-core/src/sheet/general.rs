//! The General section: language and the page the island opens on.

use super::controls::{Page, TOGGLE_W, choice_w, word};
use super::layout::FIRST_ROW;
use super::{SheetAction, SheetFacts};
use crate::lang::Lang;
use crate::lang::sheet::{SheetText as S, lang_name};
use crate::settings::change::SettingChange;
use crate::settings::{LangChoice, OpenOn};

pub(super) fn build(p: &mut Page, facts: &SheetFacts) {
    let s = &facts.settings;
    let mut t = FIRST_ROW;
    p.rule(t);

    let mut words = vec![word(
        p.word(S::WordAuto),
        s.lang == LangChoice::Auto,
        SettingChange::Lang(LangChoice::Auto),
    )];
    for lang in Lang::ALL {
        let choice = LangChoice::Code(lang.code().to_owned());
        words.push(word(
            lang_name(lang),
            s.lang == choice,
            SettingChange::Lang(choice),
        ));
    }
    let ctl = choice_w(&words);
    let h = p.head_beside(
        t,
        p.word(S::RowLanguage),
        Some(p.word(S::SubLanguage)),
        true,
        ctl,
    );
    t += h + p.choice(0, t, words, true);
    p.rule(t);

    let words = vec![
        word(
            p.word(S::WordWelcome),
            s.open_on == OpenOn::Welcome,
            SettingChange::OpenOn(OpenOn::Welcome),
        ),
        word(
            p.word(S::WordLastPage),
            s.open_on == OpenOn::LastPage,
            SettingChange::OpenOn(OpenOn::LastPage),
        ),
    ];
    let ctl = choice_w(&words);
    let h = p.head_beside(t, p.word(S::RowOpens), Some(p.word(S::SubOpens)), true, ctl);
    t += h + p.choice(1, t, words, true);
    p.rule(t);

    let h = p.head_beside(
        t,
        p.word(S::RowAutostart),
        Some(p.word(S::SubAutostart)),
        true,
        TOGGLE_W,
    );
    let to = SheetAction::Autostart(!facts.autostart);
    p.toggle_to(2, t, facts.autostart, to, true);
    t += h;
    p.rule(t);

    let h = p.head_beside(
        t,
        p.word(S::RowUpdateCheck),
        Some(p.word(S::SubUpdateCheck)),
        true,
        TOGGLE_W,
    );
    p.toggle(
        3,
        t,
        s.update_check,
        SettingChange::UpdateCheck(!s.update_check),
        true,
    );
    t += h;
    p.rule(t);
}
