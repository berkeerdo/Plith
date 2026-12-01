//! The copy of the Vurgu and Zemin rows in the eight languages, in one place so that the
//! per-language files stay short. Each entry lists the languages in `Lang::ALL` order: English,
//! Turkish, German, Spanish, French, Portuguese, Italian, Polish.

use super::SheetText;
use crate::lang::Lang;

/// The string among `by` (in `Lang::ALL` order) for `lang`.
fn pick(lang: Lang, by: [&'static str; 8]) -> &'static str {
    let at = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    by[at]
}

/// The string of a colour row for `t` in `lang`; empty for any other string, which the every
/// string test catches.
pub(super) fn text(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::WordCustom | SheetText::WordReset => words(t, lang),
        SheetText::RowAccent | SheetText::SubAccent | SheetText::RowFloor | SheetText::SubFloor => {
            rows(t, lang)
        }
        SheetText::FieldHint | SheetText::FieldKeys => super::field::text(t, lang),
        t if super::keys::is_keys(t) => super::keys::text(t, lang),
        t if super::display::is_display(t) => super::display::text(t, lang),
        t if super::games::is_games(t) => super::games::text(t, lang),
        _ => notes(t, lang),
    }
}

fn words(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::WordCustom => pick(
            lang,
            [
                "CUSTOM", "ÖZEL", "EIGENE", "PROPIO", "PERSO", "OUTRA", "PROPRIO", "WŁASNY",
            ],
        ),
        SheetText::WordReset => pick(
            lang,
            [
                "RESET",
                "SIFIRLA",
                "ZURÜCK",
                "RESTAURAR",
                "RÉTABLIR",
                "REDEFINIR",
                "RIPRISTINA",
                "RESET",
            ],
        ),
        _ => "",
    }
}

fn rows(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::RowAccent => pick(
            lang,
            [
                "Accent", "Vurgu", "Akzent", "Acento", "Accent", "Destaque", "Accento", "Akcent",
            ],
        ),
        SheetText::SubAccent => pick(
            lang,
            [
                "Colour of the flow and the marks",
                "Akışın ve işaretlerin rengi",
                "Farbe von Fluss und Markierungen",
                "Color del flujo y de las marcas",
                "Couleur du flux et des repères",
                "Cor do fluxo e das marcas",
                "Colore del flusso e dei segni",
                "Kolor przepływu i znaczników",
            ],
        ),
        SheetText::RowFloor => pick(
            lang,
            [
                "Floor", "Zemin", "Grund", "Fondo", "Fond", "Fundo", "Sfondo", "Tło",
            ],
        ),
        SheetText::SubFloor => pick(
            lang,
            [
                "Background colour of the island",
                "Adanın arka rengi",
                "Hintergrundfarbe der Insel",
                "Color de fondo de la isla",
                "Couleur de fond de l'île",
                "Cor de fundo da ilha",
                "Colore di sfondo dell'isola",
                "Kolor tła wyspy",
            ],
        ),
        _ => "",
    }
}

fn notes(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::ShiftLighter => pick(
            lang,
            [
                "Lightened a little to stay readable",
                "Okunsun diye biraz açıldı",
                "Zur Lesbarkeit etwas aufgehellt",
                "Aclarado un poco para que se lea",
                "Éclairci un peu pour rester lisible",
                "Clareada um pouco para ficar legível",
                "Schiarito un po' per restare leggibile",
                "Lekko rozjaśniony, by dało się czytać",
            ],
        ),
        SheetText::ShiftDarker => pick(
            lang,
            [
                "Darkened a little to stay readable",
                "Okunsun diye biraz koyulaştı",
                "Zur Lesbarkeit etwas abgedunkelt",
                "Oscurecido un poco para que se lea",
                "Assombri un peu pour rester lisible",
                "Escurecida um pouco para ficar legível",
                "Scurito un po' per restare leggibile",
                "Lekko przyciemniony, by dało się czytać",
            ],
        ),
        SheetText::ShiftFallback => pick(
            lang,
            [
                "This colour is unreadable, the theme colour is used",
                "Bu renk okunmuyor, tema rengi kullanılıyor",
                "Farbe nicht lesbar, Themenfarbe wird genutzt",
                "Este color no se lee, se usa el del tema",
                "Couleur illisible, celle du thème est utilisée",
                "Cor ilegível, usando a cor do tema",
                "Colore illeggibile, uso quello del tema",
                "Kolor nieczytelny, użyto koloru motywu",
            ],
        ),
        _ => fixed(t, lang),
    }
}

fn fixed(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::FloorRefused => pick(
            lang,
            [
                "Text is unreadable on this floor",
                "Bu zeminde yazı okunmuyor",
                "Auf diesem Grund ist Text nicht lesbar",
                "Con este fondo el texto no se lee",
                "Le texte est illisible sur ce fond",
                "O texto não é legível neste fundo",
                "Su questo sfondo il testo non si legge",
                "Na tym tle tekst jest nieczytelny",
            ],
        ),
        SheetText::FloorFixed => pick(
            lang,
            [
                "This theme's floor is the material itself, it cannot change",
                "Bu temanın zemini malzemenin kendisi, değişmez",
                "Der Grund ist hier das Material selbst, fest",
                "El fondo de este tema es el material, no cambia",
                "Le fond de ce thème est la matière, fixe",
                "O fundo deste tema é o próprio material, fixo",
                "Lo sfondo di questo tema è il materiale, fisso",
                "Tło tego motywu to sam materiał, stałe",
            ],
        ),
        SheetText::AccentFixed => pick(
            lang,
            [
                "In this theme the mark colour is the material itself",
                "Bu temada işaretin rengi malzemenin kendisi",
                "Die Markierungsfarbe ist hier das Material selbst",
                "En este tema el color de la marca es el material",
                "Ici la couleur du repère est la matière",
                "Neste tema a cor da marca é o próprio material",
                "In questo tema il colore del segno è il materiale",
                "W tym motywie kolor znacznika to sam materiał",
            ],
        ),
        _ => "",
    }
}
