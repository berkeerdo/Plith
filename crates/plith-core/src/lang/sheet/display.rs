//! The copy of the display and timing rows (Ekran, Tıklama, Kapanma, Ekranda kalma, Parça ve
//! çıkış) in the eight languages. Each entry lists the languages in `Lang::ALL` order: English,
//! Turkish, German, Spanish, French, Portuguese, Italian, Polish.

use super::SheetText;
use crate::lang::Lang;

/// The string among `by` (in `Lang::ALL` order) for `lang`.
fn pick(lang: Lang, by: [&'static str; 8]) -> &'static str {
    let at = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    by[at]
}

/// Whether `t` is one of this module's strings.
pub(super) fn is_display(t: SheetText) -> bool {
    matches!(
        t,
        SheetText::RowDisplay
            | SheetText::SubDisplay
            | SheetText::WordPrimaryDisplay
            | SheetText::WordDisplayN
            | SheetText::RowCollapse
            | SheetText::SubCollapse
            | SheetText::RowRest
            | SheetText::SubRest
            | SheetText::RowOsdHold
            | SheetText::SubOsdHold
            | SheetText::RowBriefMedia
            | SheetText::SubBriefMedia
            | SheetText::UnitSeconds
    )
}

/// The string of a display or timing row for `t` in `lang`; empty for any other string, which
/// the every string test catches.
pub(super) fn text(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::RowDisplay | SheetText::WordDisplayN => pick(
            lang,
            [
                "Display",
                "Ekran",
                "Bildschirm",
                "Pantalla",
                "\u{c9}cran",
                "Tela",
                "Schermo",
                "Ekran",
            ],
        ),
        SheetText::SubDisplay => pick(
            lang,
            [
                "The island and the OSD show here",
                "Ada ve OSD bu ekranda",
                "Insel und OSD erscheinen hier",
                "La isla y el OSD aparecen aqu\u{ed}",
                "L'\u{ee}le et l'OSD s'affichent ici",
                "A ilha e o OSD aparecem aqui",
                "L'isola e l'OSD compaiono qui",
                "Wyspa i OSD pojawiaj\u{105} si\u{119} tutaj",
            ],
        ),
        SheetText::WordPrimaryDisplay => pick(
            lang,
            [
                "Primary display",
                "Birincil ekran",
                "Hauptbildschirm",
                "Pantalla principal",
                "\u{c9}cran principal",
                "Tela principal",
                "Schermo principale",
                "Ekran g\u{142}\u{f3}wny",
            ],
        ),
        _ => timing(t, lang),
    }
}

fn timing(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::RowCollapse => pick(
            lang,
            [
                "Collapse",
                "Kapanma",
                "Schlie\u{df}en",
                "Cierre",
                "Fermeture",
                "Fechamento",
                "Chiusura",
                "Zwijanie",
            ],
        ),
        SheetText::SubCollapse => pick(
            lang,
            [
                "Wait after the pointer leaves",
                "\u{130}mle\u{e7} ayr\u{131}l\u{131}nca bekleme",
                "Wartezeit, wenn der Zeiger geht",
                "Espera al salir el puntero",
                "D\u{e9}lai apr\u{e8}s le d\u{e9}part du pointeur",
                "Espera ap\u{f3}s o ponteiro sair",
                "Attesa quando il puntatore esce",
                "Czekanie po odej\u{15b}ciu kursora",
            ],
        ),
        SheetText::RowRest | SheetText::SubRest => rest(t, lang),
        SheetText::RowOsdHold => pick(
            lang,
            [
                "Time on screen",
                "Ekranda kalma",
                "Anzeigedauer",
                "Tiempo en pantalla",
                "Dur\u{e9}e d'affichage",
                "Tempo na tela",
                "Tempo a schermo",
                "Czas na ekranie",
            ],
        ),
        SheetText::SubOsdHold => pick(
            lang,
            [
                "After the last change",
                "De\u{11f}i\u{15f}iklikten sonra",
                "Nach der letzten \u{c4}nderung",
                "Tras el \u{fa}ltimo cambio",
                "Apr\u{e8}s le dernier changement",
                "Ap\u{f3}s a \u{fa}ltima mudan\u{e7}a",
                "Dopo l'ultima modifica",
                "Po ostatniej zmianie",
            ],
        ),
        SheetText::UnitSeconds => pick(lang, ["S", "SN", "S", "S", "S", "S", "S", "S"]),
        _ => brief_media(t, lang),
    }
}

/// The Tıklama row: the rest before the collapsed pill takes clicks.
fn rest(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::RowRest => pick(
            lang,
            [
                "Click",
                "T\u{131}klama",
                "Klicken",
                "Clic",
                "Clic",
                "Clique",
                "Clic",
                "Klikni\u{119}cie",
            ],
        ),
        _ => pick(
            lang,
            [
                "Clickable once the pointer rests",
                "\u{130}mle\u{e7} durunca t\u{131}klan\u{131}r",
                "Klickbar, wenn der Zeiger ruht",
                "Clicable al detenerse el puntero",
                "Cliquable une fois le pointeur immobile",
                "Clic\u{e1}vel com o ponteiro parado",
                "Cliccabile a puntatore fermo",
                "Klikalna, gdy kursor stoi",
            ],
        ),
    }
}

/// The Parça ve çıkış switch row.
fn brief_media(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::RowBriefMedia => pick(
            lang,
            [
                "Track and output",
                "Par\u{e7}a ve \u{e7}\u{131}k\u{131}\u{15f}",
                "Titel und Ausgabe",
                "Pista y salida",
                "Piste et sortie",
                "Faixa e sa\u{ed}da",
                "Brano e uscita",
                "Utw\u{f3}r i wyj\u{15b}cie",
            ],
        ),
        SheetText::SubBriefMedia => pick(
            lang,
            [
                "Show changes on the island",
                "De\u{11f}i\u{15f}ince adada g\u{f6}ster",
                "\u{c4}nderungen auf der Insel zeigen",
                "Mostrar cambios en la isla",
                "Afficher les changements sur l'\u{ee}le",
                "Mostrar mudan\u{e7}as na ilha",
                "Mostra le modifiche sull'isola",
                "Pokazuj zmiany na wyspie",
            ],
        ),
        _ => "",
    }
}

/// A delay in milliseconds as a choice word: seconds with at most one decimal, in the
/// language's decimal separator (a point only in English), then the unit: `0,4 SN`, `1 SN`.
#[must_use]
pub fn seconds_label(ms: u32, lang: Lang) -> String {
    let rounded = (ms + 50) / 100;
    let (whole, tenths) = (rounded / 10, rounded % 10);
    let unit = text(SheetText::UnitSeconds, lang);
    if tenths == 0 {
        return format!("{whole} {unit}");
    }
    let point = if lang == Lang::En { '.' } else { ',' };
    format!("{whole}{point}{tenths} {unit}")
}
