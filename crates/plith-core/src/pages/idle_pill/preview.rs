//! The resting pills as the settings window previews them.

use super::{IdleFacts, idle_pill};
use crate::draw::DisplayList;
use crate::settings::IdleLook;

/// The `look` preview of `facts` while the weather setting is `weather`. A Karot preview shows
/// the weather beside the clock; with the weather off it shows the clock only, whatever happens
/// to play or sound at the moment, so the tile reads the same every time the window opens.
#[must_use]
pub fn preview_pill(look: IdleLook, facts: &IdleFacts, weather: bool) -> DisplayList {
    if weather || look != IdleLook::Karot {
        return idle_pill(look, facts);
    }
    let bare = IdleFacts {
        turn: None,
        now_sky: None,
        playing: None,
        sound: None,
        ..facts.clone()
    };
    idle_pill(look, &bare)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Node;
    use crate::lang::Lang;
    use crate::pages::pill::{PillFacts, PillState};

    fn facts() -> IdleFacts {
        IdleFacts {
            time: "14:05".into(),
            turn: Some("YAĞMUR 15:30".into()),
            now_sky: Some("9° BULUTLU".into()),
            playing: Some(("Song".into(), "Artist".into())),
            seal: PillFacts {
                output: "G733".into(),
                value: Some(62),
                state: PillState::Live,
            },
            sound: None,
            lang: Lang::Tr,
            scroll_start: None,
        }
    }

    fn words(list: &DisplayList) -> Vec<String> {
        list.nodes
            .iter()
            .filter_map(|n| match n {
                Node::Text { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn karot_shows_the_weather_only_while_it_is_on() {
        let on = words(&preview_pill(IdleLook::Karot, &facts(), true));
        assert!(on.contains(&"9° BULUTLU".to_owned()), "{on:?}");
        assert!(on.contains(&"14:05".to_owned()));
        let off = words(&preview_pill(IdleLook::Karot, &facts(), false));
        assert_eq!(off, vec!["14:05".to_owned()], "the clock only");
    }

    #[test]
    fn the_other_looks_ignore_the_weather_setting() {
        for look in IdleLook::ALL {
            if look == IdleLook::Karot {
                continue;
            }
            assert_eq!(
                preview_pill(look, &facts(), false),
                idle_pill(look, &facts()),
                "{look:?}"
            );
        }
    }
}
