//! The copy of the shortcuts section in the eight languages, in one place so that the
//! per-language files stay short. Each entry lists the languages in `Lang::ALL` order: English,
//! Turkish, German, Spanish, French, Portuguese, Italian, Polish.

use super::SheetText;
use crate::lang::Lang;

/// The string among `by` (in `Lang::ALL` order) for `lang`.
fn pick(lang: Lang, by: [&'static str; 8]) -> &'static str {
    let at = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    by[at]
}

/// Every string of the shortcuts section.
pub(super) fn is_keys(t: SheetText) -> bool {
    matches!(
        t,
        SheetText::SectionKeys
            | SheetText::LineKeys
            | SheetText::RowSummon
            | SheetText::RowBrighter
            | SheetText::RowDimmer
            | SheetText::RowStep
            | SheetText::KeyUnbound
            | SheetText::KeyPress
            | SheetText::KeyTaken
            | SheetText::KeyFailed
    )
}

/// The string of the shortcuts section for `t` in `lang`; empty for any other string, which the
/// every string test catches.
pub(super) fn text(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::SectionKeys | SheetText::LineKeys | SheetText::RowStep => head(t, lang),
        SheetText::RowSummon | SheetText::RowBrighter | SheetText::RowDimmer => rows(t, lang),
        _ => status(t, lang),
    }
}

fn head(t: SheetText, lang: Lang) -> &'static str {
    let by = match t {
        SheetText::SectionKeys => [
            "Shortcuts",
            "Kısayollar",
            "Tastenkürzel",
            "Atajos",
            "Raccourcis",
            "Atalhos",
            "Scorciatoie",
            "Skróty",
        ],
        SheetText::LineKeys => [
            "Global keys, they work in games too.",
            "Oyunların içinde de çalışan genel tuşlar.",
            "Globale Tasten, sie wirken auch in Spielen.",
            "Teclas globales, también dentro de los juegos.",
            "Touches globales, actives aussi dans les jeux.",
            "Teclas globais, também dentro dos jogos.",
            "Tasti globali, attivi anche nei giochi.",
            "Globalne skróty, działają też w grach.",
        ],
        _ => [
            "Brightness step",
            "Parlaklık adımı",
            "Helligkeitsschritt",
            "Paso de brillo",
            "Pas de luminosité",
            "Passo do brilho",
            "Passo luminosità",
            "Krok jasności",
        ],
    };
    pick(lang, by)
}

fn rows(t: SheetText, lang: Lang) -> &'static str {
    let by = match t {
        SheetText::RowSummon => [
            "Open the island",
            "Adayı aç",
            "Insel öffnen",
            "Abrir la isla",
            "Ouvrir l'île",
            "Abrir a ilha",
            "Apri l'isola",
            "Otwórz wyspę",
        ],
        SheetText::RowBrighter => [
            "Brightness up",
            "Parlaklığı artır",
            "Heller",
            "Subir brillo",
            "Luminosité plus haut",
            "Aumentar brilho",
            "Aumenta luminosità",
            "Jaśniej",
        ],
        _ => [
            "Brightness down",
            "Parlaklığı azalt",
            "Dunkler",
            "Bajar brillo",
            "Luminosité plus bas",
            "Diminuir brilho",
            "Riduci luminosità",
            "Ciemniej",
        ],
    };
    pick(lang, by)
}

fn status(t: SheetText, lang: Lang) -> &'static str {
    let by = match t {
        SheetText::KeyUnbound => [
            "Not set",
            "Atanmadı",
            "Nicht belegt",
            "Sin asignar",
            "Non assigné",
            "Não atribuído",
            "Non assegnato",
            "Nie przypisano",
        ],
        SheetText::KeyPress => [
            "Press a key combination",
            "Tuş kombinasyonuna bas",
            "Tastenkombination drücken",
            "Pulsa una combinación",
            "Appuyez sur une combinaison",
            "Pressione uma combinação",
            "Premi una combinazione",
            "Naciśnij kombinację klawiszy",
        ],
        SheetText::KeyTaken => [
            "Another app is using it",
            "Başka bir uygulama kullanıyor",
            "Von einer anderen App belegt",
            "Otra aplicación la está usando",
            "Utilisé par une autre application",
            "Em uso por outro aplicativo",
            "Usata da un'altra app",
            "Używa jej inna aplikacja",
        ],
        _ => [
            "Could not be registered",
            "Kaydedilemedi",
            "Registrierung fehlgeschlagen",
            "No se pudo registrar",
            "Enregistrement impossible",
            "Não foi possível registrar",
            "Registrazione non riuscita",
            "Nie udało się zarejestrować",
        ],
    };
    pick(lang, by)
}
