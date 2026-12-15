//! The General section: language, the page the island opens on, start and update switches,
//! the display the island is on, how long the pill waits before it takes clicks, how long it
//! waits before closing and whether it shows track and output changes.

use super::controls::{Page, TOGGLE_W, Word, choice_w, word};
use super::layout::{FIRST_ROW, ROW};
use super::list::{BOX_W, dropdown};
use super::{SheetAction, SheetFacts, SheetView, display_row};
use crate::lang::Lang;
use crate::lang::sheet::{SheetText as S, lang_name, seconds_label};
use crate::settings::change::SettingChange;
use crate::settings::display::{CollapseDelay, RestDelay};
use crate::settings::{LangChoice, OpenOn};

pub(super) fn build(p: &mut Page, facts: &SheetFacts, view: &SheetView) {
    let s = &facts.settings;
    let mut t = FIRST_ROW;
    p.rule(t);

    let (shown, note) = picked_language(p, facts);
    p.head_beside(
        t,
        p.word(S::RowLanguage),
        Some(p.word(S::SubLanguage)),
        true,
        BOX_W,
    );
    let open = view.open_list == Some(0);
    dropdown(p, 0, t, (shown, note), open, language_items(p, facts));
    t += ROW;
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

    t += display_row::build(p, facts, view, t);
    p.rule(t);

    t += rest_row(p, facts, t);
    p.rule(t);

    t += collapse_row(p, facts, t);
    p.rule(t);

    t += media_row(p, facts, t);
    p.rule(t);
}

/// The row index of the Kapanma choice.
const COLLAPSE_ROW: u8 = 5;
/// The row index of the Parça ve çıkış switch.
const MEDIA_ROW: u8 = 6;
/// The row index of the Tıklama choice: a new number, so no older row moves.
const REST_ROW: u8 = 7;

/// The Tıklama row at `t`: one choice per rest delay; returns its height.
fn rest_row(p: &mut Page, facts: &SheetFacts, t: f64) -> f64 {
    let rest = facts.settings.display.rest;
    let words: Vec<Word> = RestDelay::ALL
        .into_iter()
        .map(|d| {
            word(
                seconds_label(d.ms(), facts.lang),
                rest == d,
                SettingChange::Rest(d),
            )
        })
        .collect();
    let ctl = choice_w(&words);
    let h = p.head_beside(t, p.word(S::RowRest), Some(p.word(S::SubRest)), true, ctl);
    h + p.choice(REST_ROW, t, words, true)
}

/// The Parça ve çıkış row at `t`: one switch for track and output briefs; returns its height.
fn media_row(p: &mut Page, facts: &SheetFacts, t: f64) -> f64 {
    let media = facts.settings.display.brief_media;
    let h = p.head_beside(
        t,
        p.word(S::RowBriefMedia),
        Some(p.word(S::SubBriefMedia)),
        true,
        TOGGLE_W,
    );
    let to = SettingChange::BriefMedia(!media);
    p.toggle(MEDIA_ROW, t, media, to, true);
    h
}

/// The Kapanma row at `t`: one choice per delay; returns its height.
fn collapse_row(p: &mut Page, facts: &SheetFacts, t: f64) -> f64 {
    let collapse = facts.settings.display.collapse;
    let words: Vec<Word> = CollapseDelay::ALL
        .into_iter()
        .map(|d| {
            word(
                seconds_label(d.ms(), facts.lang),
                collapse == d,
                SettingChange::Collapse(d),
            )
        })
        .collect();
    let ctl = choice_w(&words);
    let h = p.head_beside(
        t,
        p.word(S::RowCollapse),
        Some(p.word(S::SubCollapse)),
        true,
        ctl,
    );
    h + p.choice(COLLAPSE_ROW, t, words, true)
}

/// The name the box shows and the muted note beside it: Auto with the resolved language, or the
/// picked language's own name.
fn picked_language<'a>(p: &Page, facts: &'a SheetFacts) -> (&'static str, &'a str) {
    let own = match &facts.settings.lang {
        LangChoice::Code(code) => Lang::ALL.into_iter().find(|l| l.code() == code),
        LangChoice::Auto => None,
    };
    match own {
        Some(lang) => (lang_name(lang), ""),
        None => (p.word(S::NameAuto), lang_name(facts.lang)),
    }
}

/// The list items: Auto first, then each language in its own name.
fn language_items(p: &Page, facts: &SheetFacts) -> Vec<Word> {
    let s = &facts.settings;
    let mut items = vec![word(
        p.word(S::NameAuto),
        s.lang == LangChoice::Auto,
        SettingChange::Lang(LangChoice::Auto),
    )];
    for lang in Lang::ALL {
        let choice = LangChoice::Code(lang.code().to_owned());
        items.push(word(
            lang_name(lang),
            s.lang == choice,
            SettingChange::Lang(choice),
        ));
    }
    items
}
