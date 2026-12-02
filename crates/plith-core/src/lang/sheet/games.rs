//! The copy of the games list and the game key in the eight languages. Each entry lists the
//! languages in `Lang::ALL` order: English, Turkish, German, Spanish, French, Portuguese,
//! Italian, Polish.

use super::SheetText;
use crate::lang::Lang;

/// The string among `by` (in `Lang::ALL` order) for `lang`.
fn pick(lang: Lang, by: [&'static str; 8]) -> &'static str {
    let at = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0);
    by[at]
}

/// Whether `t` is one of this module's strings.
pub(super) fn is_games(t: SheetText) -> bool {
    matches!(
        t,
        SheetText::RowGames
            | SheetText::SubGames
            | SheetText::WordRemove
            | SheetText::LineNoGames
            | SheetText::RowGameKey
            | SheetText::SubGameKey
    )
}

/// The string of the games rows for `t` in `lang`; empty for any other string, which the every
/// string test catches.
pub(super) fn text(t: SheetText, lang: Lang) -> &'static str {
    match t {
        SheetText::RowGames => pick(
            lang,
            [
                "Games", "Oyunlar", "Spiele", "Juegos", "Jeux", "Jogos", "Giochi", "Gry",
            ],
        ),
        SheetText::SubGames => pick(
            lang,
            [
                "The island stays away in these",
                "Ada bunlarda görünmez",
                "Die Insel bleibt hier weg",
                "La isla se aparta en estos",
                "L'île s'efface dans ceux-ci",
                "A ilha sai do caminho nestes",
                "L'isola si fa da parte in questi",
                "Wyspa znika w tych grach",
            ],
        ),
        SheetText::WordRemove => pick(
            lang,
            [
                "REMOVE",
                "KALDIR",
                "ENTFERNEN",
                "QUITAR",
                "RETIRER",
                "REMOVER",
                "RIMUOVI",
                "USUŃ",
            ],
        ),
        SheetText::LineNoGames => pick(
            lang,
            [
                "No games yet. Press the game key in a game.",
                "Henüz oyun yok. Oyundayken oyun tuşuna bas.",
                "Noch keine Spiele. Im Spiel die Spieltaste drücken.",
                "Aún no hay juegos. Pulsa la tecla de juego en uno.",
                "Aucun jeu. Appuie sur la touche jeu en jeu.",
                "Nenhum jogo ainda. Use a tecla de jogo num jogo.",
                "Nessun gioco. Premi il tasto gioco in un gioco.",
                "Brak gier. Naciśnij klawisz gry w grze.",
            ],
        ),
        SheetText::RowGameKey => pick(
            lang,
            [
                "Game key",
                "Oyun tuşu",
                "Spieltaste",
                "Tecla de juego",
                "Touche jeu",
                "Tecla de jogo",
                "Tasto gioco",
                "Klawisz gry",
            ],
        ),
        SheetText::SubGameKey => pick(
            lang,
            [
                "Marks the app in front as a game",
                "Öndeki uygulamayı oyun yapar",
                "Markiert die App im Vordergrund als Spiel",
                "Marca la app en primer plano como juego",
                "Marque l'app au premier plan comme jeu",
                "Marca o app em primeiro plano como jogo",
                "Segna l'app in primo piano come gioco",
                "Oznacza aplikację na wierzchu jako grę",
            ],
        ),
        _ => "",
    }
}
