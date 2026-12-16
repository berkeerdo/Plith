//! Sheet facts for renders and tests: the pill previews built from the R7 mock's data (14:32 on
//! a fixed day, rain at 15:30, Nightcall playing, the first pill fixture's output at 62).

use plith_core::hotkey::HotkeyId;
use plith_core::lang::{Lang, Text, device_kind, text, upper};
use plith_core::pages::audio::DeviceKind;
use plith_core::pages::fixtures;
use plith_core::pages::idle_pill::{IdleFacts, preview_pill, sound_words, weather_words};
use plith_core::settings::{IdleLook, Settings, TempUnit};
use plith_core::sheet::{BoundRow, SheetFacts, ThemeCard, card_art_id, colour_facts};
use plith_core::theme::registry::{Registry, ThemeId};
use plith_core::weather::{Day, Forecast, Hour, Sky, Stamp};
use std::sync::Arc;

/// The fixed day of every render.
const DAY: Day = (2026, 11, 17);
/// The fixed time of day: 14:32.
const NOW: (u8, u8) = (14, 32);
/// The looks in `SheetFacts::previews` order.
const LOOKS: [IdleLook; 6] = [
    IdleLook::Karot,
    IdleLook::Clock,
    IdleLook::Playing,
    IdleLook::Seal,
    IdleLook::Plain,
    IdleLook::Hidden,
];

fn sky_at(hour: u8) -> Sky {
    match hour {
        0..=9 => Sky::Clear,
        15..=18 => Sky::Rain,
        _ => Sky::Cloud,
    }
}

/// The mock's forecast for the fixed day, read at 14:00.
fn forecast() -> Forecast {
    let hours = (0..24u8)
        .map(|hour| Hour {
            day: DAY,
            hour,
            sky: sky_at(hour),
            temp_c: if hour == 17 { 7.0 } else { 9.0 },
            rain_pct: Some(if sky_at(hour) == Sky::Rain { 80 } else { 10 }),
        })
        .collect();
    Forecast {
        hours,
        read_at: Stamp {
            day: DAY,
            hour: NOW.0,
            minute: 0,
        },
    }
}

/// The resting pill facts at the fixed time in `lang`.
pub fn idle_facts(lang: Lang) -> IdleFacts {
    let now = Stamp {
        day: DAY,
        hour: NOW.0,
        minute: NOW.1,
    };
    let words = weather_words(&forecast(), now, TempUnit::C, lang);
    IdleFacts {
        time: format!("{:02}:{:02}", NOW.0, NOW.1),
        turn: words.turn,
        now_sky: words.now_sky,
        playing: Some(("Nightcall".into(), "Kavinsky".into())),
        seal: fixtures::pills()[0].clone(),
        sound: sound_words(
            Some(62),
            false,
            device_kind(DeviceKind::Headphones, lang),
            text(Text::Off, lang),
            lang,
        ),
        lang,
        scroll_start: None,
        hint: None,
        brief: None,
        film: None,
    }
}

/// The six previews of `idle` while the weather switch is `weather`.
pub fn previews(idle: &IdleFacts, weather: bool) -> [Arc<plith_core::draw::DisplayList>; 6] {
    LOOKS.map(|look| Arc::new(preview_pill(look, idle, weather)))
}

/// Default settings in `lang`, with the six previews built from [`idle_facts`].
pub fn sheet_facts(lang: Lang) -> SheetFacts {
    let idle = idle_facts(lang);
    let settings = Settings::default();
    let (resolved, picks, pack) = colour_facts(&Registry::builtin(), &settings, None);
    SheetFacts {
        settings,
        resolved,
        picks,
        pack,
        lang,
        previews: previews(&idle, false),
        version: env!("CARGO_PKG_VERSION"),
        build_date: "2026-11-20",
        flyout_locked: false,
        settings_path: "C:\\Users\\someone\\AppData\\Local\\Plith\\settings.ini".into(),
        save_failed: false,
        autostart: false,
        update: plith_core::update::UpdateRow::Current,
        themes: theme_cards(lang),
        outputs: Vec::new(),
        monitors: Vec::new(),
        bound: HotkeyId::ALL.map(|id| (id, BoundRow::Unbound)),
        labels: Default::default(),
    }
}

/// The theme cards of the built-in packs, named and blurbed as the app does.
fn theme_cards(lang: Lang) -> Vec<ThemeCard> {
    Registry::builtin()
        .packs()
        .iter()
        .filter_map(|pack| {
            Some(ThemeCard {
                id: ThemeId::parse(&pack.id)?,
                name: upper(&pack.name, Lang::Tr),
                blurb: pack.blurb(lang.code()).to_owned(),
                art: card_art_id(&pack.id),
            })
        })
        .collect()
}
