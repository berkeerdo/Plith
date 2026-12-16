//! The resting pills as the settings window previews them.

use super::{IdleFacts, idle_pill};
use crate::draw::DisplayList;
use crate::settings::IdleLook;

/// The `look` preview of `facts` while the weather setting is `weather`: the real resting pill
/// with the weather words cleared when it is off, so the preview shows what the island shows
/// (the Karot falls back to the playing title or the sound).
#[must_use]
pub fn preview_pill(look: IdleLook, facts: &IdleFacts, weather: bool) -> DisplayList {
    // A preview shows the look itself, never the hint line that may cover the island.
    let facts = IdleFacts {
        hint: None,
        brief: None,
        film: None,
        ..facts.clone()
    };
    if weather {
        return idle_pill(look, &facts);
    }
    let dry = IdleFacts {
        turn: None,
        now_sky: None,
        ..facts
    };
    idle_pill(look, &dry)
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
            hint: None,
            brief: None,
            film: None,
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
        // Off: exactly the pill the island draws for the same facts with no weather.
        let mut dry = facts();
        dry.turn = None;
        dry.now_sky = None;
        let off = preview_pill(IdleLook::Karot, &facts(), false);
        assert_eq!(off, idle_pill(IdleLook::Karot, &dry));
        let off = words(&off);
        assert!(!off.contains(&"9° BULUTLU".to_owned()), "{off:?}");
        assert!(
            off.contains(&"Song".to_owned()),
            "the title fallback: {off:?}"
        );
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
