//! The games list of the Osd section: a heading row, then one compact row per listed process
//! with a remove button, at most four, then a `+N` line for the rest. An empty list says how to
//! fill it.

use super::controls::{Page, rect};
use super::layout::{R, X};
use super::{SHEET_H, SheetAction, SheetFacts};
use crate::draw::{Align, Ink, TextStyle};
use crate::lang::sheet::SheetText as S;
use crate::settings::change::SettingChange;

/// The row index of the first game; rows 0 to 3 are the Osd rows above.
const FIRST_GAME_ROW: u8 = 4;
/// Height of one game row.
const GAME_ROW: f64 = 34.0;
/// Height of the `+N` line.
const MORE_LINE: f64 = 28.0;
/// Most games shown; the rest is counted in the `+N` line.
const MAX_SHOWN: usize = 4;
/// Space kept free under the last line.
const BOTTOM: f64 = 24.0;
/// Room of the process name, left of the remove button.
const NAME_W: f64 = 360.0;

/// How many of `listed` games show when the list starts at `top`: at most `MAX_SHOWN`, and no
/// more than leave room for the games and the `+N` line inside the window.
fn shown_count(listed: usize, top: f64) -> usize {
    let room = SHEET_H - BOTTOM - top;
    (0..=listed.min(MAX_SHOWN))
        .rev()
        .find(|&k| {
            #[allow(clippy::cast_precision_loss)] // at most four
            let used = k as f64 * GAME_ROW + if listed > k { MORE_LINE } else { 0.0 };
            used <= room
        })
        .unwrap_or(0)
}

/// The heading and the games, starting at `t`.
pub(super) fn build(p: &mut Page, facts: &SheetFacts, t: f64) {
    let mut t = t;
    t += p.head(t, p.word(S::RowGames), Some(p.word(S::SubGames)), true);
    p.rule(t);
    let games: Vec<&str> = facts.settings.games.iter().collect();
    if games.is_empty() {
        p.text(
            rect(X, t + 10.0, R - X, 16.0),
            p.word(S::LineNoGames),
            TextStyle::Body,
            Ink::Faint,
            Align::Start,
        );
        return;
    }
    let shown = shown_count(games.len(), t);
    let remove = p.word(S::WordRemove);
    for (n, exe) in (0u8..).zip(games.iter().take(shown)) {
        p.text(
            rect(X, t + 8.0, NAME_W, 18.0),
            exe,
            TextStyle::Name,
            Ink::Ink,
            Align::Start,
        );
        // The button sits 13 below the row top it is given; the game rows are shorter.
        let action = SheetAction::Change(SettingChange::GameRemove((*exe).to_owned()));
        p.button(FIRST_GAME_ROW + n, 0, t - 9.0, remove, action);
        t += GAME_ROW;
    }
    if games.len() > shown {
        p.text(
            rect(X, t + 6.0, R - X, 16.0),
            &format!("+{}", games.len() - shown),
            TextStyle::Body,
            Ink::Faint,
            Align::Start,
        );
    }
}
