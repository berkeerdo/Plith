//! The copy of the custom colour field in the eight languages: the hint and the keys line. Each
//! entry lists the languages in `Lang::ALL` order: English, Turkish, German, Spanish, French,
//! Portuguese, Italian, Polish.

use super::SheetText;
use crate::lang::Lang;

/// The string among `by` (in `Lang::ALL` order) for `lang`.
fn pick(lang: Lang, by: [&'static str; 8]) -> &'static str {
    let at = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    by[at]
}

/// The string of the field for `t` in `lang`; empty for any other string, which the every
/// string test catches.
pub(super) fn text(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::FieldHint => pick(
            lang,
            [
                "The grey part is unreadable on this floor, a colour picked there is made \
                 readable. The island changes as you drag.",
                "Gri kalan kısım bu zeminde okunmaz, oradan seçilen renk okunur hale \
                 getirilir. Sürükledikçe ada hemen değişir.",
                "Der graue Teil ist auf diesem Grund nicht lesbar, eine dort gewählte Farbe \
                 wird lesbar gemacht. Die Insel ändert sich beim Ziehen.",
                "La parte gris no se lee con este fondo, un color elegido ahí se hace legible. \
                 La isla cambia al arrastrar.",
                "La partie grise est illisible sur ce fond, une couleur choisie là est rendue \
                 lisible. L'île change pendant le glissement.",
                "A parte cinzenta não é legível neste fundo, uma cor escolhida ali é tornada \
                 legível. A ilha muda ao arrastar.",
                "La parte grigia non si legge su questo sfondo, un colore scelto lì viene reso \
                 leggibile. L'isola cambia mentre trascini.",
                "Szara część jest nieczytelna na tym tle, wybrany tam kolor zostanie \
                 poprawiony. Wyspa zmienia się podczas przeciągania.",
            ],
        ),
        SheetText::FieldKeys => pick(
            lang,
            [
                "ENTER APPLY · ESC REVERT",
                "ENTER UYGULA · ESC GERİ AL",
                "ENTER ÜBERNEHMEN · ESC ZURÜCK",
                "ENTER APLICAR · ESC DESHACER",
                "ENTRÉE APPLIQUER · ÉCHAP ANNULER",
                "ENTER APLICAR · ESC DESFAZER",
                "INVIO APPLICA · ESC ANNULLA",
                "ENTER ZASTOSUJ · ESC COFNIJ",
            ],
        ),
        _ => "",
    }
}
