//! The words of a hint: the copy table filled with the key label or the game name.

use super::{Hint, hint_max_chars};
use crate::lang::{Lang, Text, fill, text, upper};

/// The hint line in `lang`. `keys` is the summon key label as Windows names it (`Ctrl+Alt+B`).
/// A game name too long for the line is cut with an ellipsis: the hint itself is never skipped.
#[must_use]
pub fn hint_line(hint: &Hint, keys: &str, lang: Lang) -> String {
    match hint {
        Hint::Open => fill(text(Text::OpenWith, lang), "keys", &upper(keys, lang)),
        Hint::Added(exe) => named(Text::GameOn, exe, lang),
        Hint::Removed(exe) => named(Text::GameOff, exe, lang),
    }
}

/// The copy `t` with the exe name in it, cut so that the whole line fits.
fn named(t: Text, exe: &str, lang: Lang) -> String {
    let copy = text(t, lang);
    let fixed = copy.replace("{name}", "").chars().count();
    let name = cut(
        &upper(without_exe(exe), lang),
        hint_max_chars().saturating_sub(fixed),
    );
    fill(copy, "name", &name)
}

/// `exe` without a trailing `.exe`, in any case.
fn without_exe(exe: &str) -> &str {
    let split = exe.len().saturating_sub(".exe".len());
    match exe.get(split..) {
        Some(tail) if tail.eq_ignore_ascii_case(".exe") => &exe[..split],
        _ => exe,
    }
}

/// `name` itself when it has at most `room` characters, else its head and an ellipsis.
fn cut(name: &str, room: usize) -> String {
    if name.chars().count() <= room {
        return name.to_owned();
    }
    let mut out: String = name.chars().take(room.saturating_sub(1)).collect();
    out.push('\u{2026}');
    out
}

#[cfg(test)]
mod tests;
