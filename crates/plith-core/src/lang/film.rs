//! The words of the pause brief: how much of the film is left.

use super::{Lang, fill};
use crate::pages::media::format_time;

/// The time left of a paused film, for example `42:10 LEFT` or `42:10 KALDI`.
#[must_use]
pub fn time_left(left_s: u64, lang: Lang) -> String {
    let copy = match lang {
        Lang::En => "{time} LEFT",
        Lang::Tr => "{time} KALDI",
        Lang::De => "NOCH {time}",
        Lang::Es => "QUEDAN {time}",
        Lang::Fr => "RESTE {time}",
        Lang::Pt => "FALTAM {time}",
        Lang::It => "MANCANO {time}",
        Lang::Pl => "ZOSTAŁO {time}",
    };
    fill(copy, "time", &format_time(left_s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_name_the_time_left() {
        assert_eq!(time_left(2530, Lang::Tr), "42:10 KALDI");
        assert_eq!(time_left(2530, Lang::En), "42:10 LEFT");
        assert_eq!(time_left(9 * 3600 + 59 * 60 + 59, Lang::De), "NOCH 9:59:59");
    }
}
