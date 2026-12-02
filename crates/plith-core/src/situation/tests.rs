use super::*;

#[test]
fn desktop_by_default() {
    assert_eq!(classify(&Signals::default()), Situation::Desktop);
}

#[test]
fn exclusive_d3d_is_game_exclusive() {
    let s = Signals {
        quns: Quns::D3dFullscreen,
        exe: Some("cs2.exe".to_owned()),
        same_monitor: true,
        ..Signals::default()
    };
    assert_eq!(
        classify(&s),
        Situation::Game {
            exe: "cs2.exe".into(),
            exclusive: true
        }
    );
}

#[test]
fn known_game_fullscreen_is_game() {
    let s = Signals {
        fullscreen: true,
        known_game: true,
        same_monitor: true,
        exe: Some("game.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(
        classify(&s),
        Situation::Game {
            exe: "game.exe".into(),
            exclusive: false
        }
    );
}

#[test]
fn known_game_windowed_is_desktop() {
    let s = Signals {
        known_game: true,
        same_monitor: true,
        exe: Some("game.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::Desktop);
}

#[test]
fn listed_windowed_is_game() {
    let s = Signals {
        listed: true,
        same_monitor: true,
        exe: Some("indie.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(
        classify(&s),
        Situation::Game {
            exe: "indie.exe".into(),
            exclusive: false
        }
    );
}

#[test]
fn browser_f11_is_other() {
    let s = Signals {
        fullscreen: true,
        quns: Quns::Busy,
        same_monitor: true,
        exe: Some("chrome.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::OtherFullscreen);
}

#[test]
fn failed_query_is_never_game() {
    let s = Signals {
        fullscreen: true,
        quns: Quns::Failed,
        same_monitor: true,
        exe: Some("chrome.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::OtherFullscreen);
}

#[test]
fn game_on_other_monitor_is_desktop() {
    let s = Signals {
        listed: true,
        same_monitor: false,
        fullscreen: false,
        exe: Some("game.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::Desktop);
}

#[test]
fn fullscreen_game_on_another_monitor_is_desktop() {
    let s = Signals {
        listed: true,
        known_game: true,
        same_monitor: false,
        fullscreen: true,
        exe: Some("game.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::Desktop);
}

#[test]
fn exclusive_game_on_another_monitor_is_desktop() {
    let s = Signals {
        quns: Quns::D3dFullscreen,
        same_monitor: false,
        fullscreen: true,
        exe: Some("game.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::Desktop);
}

#[test]
fn unknown_fullscreen_app_on_another_monitor_is_desktop() {
    let s = Signals {
        quns: Quns::Busy,
        same_monitor: false,
        fullscreen: true,
        exe: Some("player.exe".to_owned()),
        ..Signals::default()
    };
    assert_eq!(classify(&s), Situation::Desktop);
}

#[test]
fn no_exe_is_never_game() {
    let s = Signals {
        quns: Quns::D3dFullscreen,
        listed: true,
        known_game: true,
        fullscreen: true,
        same_monitor: true,
        exe: None,
    };
    assert_eq!(classify(&s), Situation::OtherFullscreen);
}
