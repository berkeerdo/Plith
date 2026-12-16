//! The line of the pause pill: how much of the film is left.

use super::{Lang, fill};
use crate::pages::media::format_time;

/// The time left of a paused film, for example `42:10 LEFT` or `KALAN 42:10`.
#[must_use]
pub fn time_left(left_s: u64, lang: Lang) -> String {
    let copy = match lang {
        Lang::En => "{time} LEFT",
        Lang::Tr => "KALAN {time}",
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
    use crate::presence::hint_fits;

    #[test]
    fn the_line_names_the_time_left() {
        assert_eq!(time_left(2530, Lang::Tr), "KALAN 42:10");
        assert_eq!(time_left(2530, Lang::En), "42:10 LEFT");
    }

    #[test]
    fn every_language_fits_the_pill() {
        for lang in Lang::ALL {
            let line = time_left(9 * 3600 + 59 * 60 + 59, lang);
            assert!(line.contains("9:59:59") && hint_fits(&line), "{line}");
        }
    }
}
