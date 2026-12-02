use super::*;
use crate::presence::hint_fits;

#[test]
fn the_open_hint_names_the_keys() {
    assert_eq!(
        hint_line(&Hint::Open, "Ctrl+Alt+B", Lang::En),
        "OPEN WITH CTRL+ALT+B"
    );
    assert_eq!(
        hint_line(&Hint::Open, "Ctrl+Alt+B", Lang::Tr),
        "AÇMAK İÇİN CTRL+ALT+B"
    );
}

#[test]
fn the_name_drops_the_extension_and_is_upper_case() {
    assert_eq!(
        hint_line(&Hint::Added("doom.exe".into()), "", Lang::En),
        "DOOM IS A GAME"
    );
    assert_eq!(
        hint_line(&Hint::Removed("Doom.EXE".into()), "", Lang::Fr),
        "DOOM N'EST PAS UN JEU"
    );
    assert_eq!(
        hint_line(&Hint::Added("istanbul.exe".into()), "", Lang::Tr),
        "İSTANBUL OYUN"
    );
}

#[test]
fn a_long_name_is_cut_with_an_ellipsis_and_the_line_still_fits() {
    for lang in Lang::ALL {
        for hint in [
            Hint::Added("averyveryverylonggamenameindeed.exe".into()),
            Hint::Removed("averyveryverylonggamenameindeed.exe".into()),
        ] {
            let line = hint_line(&hint, "", lang);
            assert!(line.contains('\u{2026}'), "{lang:?}: {line}");
            assert!(hint_fits(&line), "{lang:?}: {line}");
            assert!(!line.contains('{'), "{lang:?}: {line}");
        }
    }
}

#[test]
fn a_short_name_is_left_alone() {
    for lang in Lang::ALL {
        let line = hint_line(&Hint::Added("a.exe".into()), "", lang);
        assert!(!line.contains('\u{2026}'), "{lang:?}: {line}");
    }
}
