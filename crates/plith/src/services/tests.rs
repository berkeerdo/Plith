use super::*;

fn playing_spotify() -> Readings {
    let mut r = Readings::default();
    r.media.source_id = "Spotify.exe".into();
    r.media.playing = true;
    r
}

#[test]
fn the_route_key_changes_when_play_starts_or_stops() {
    let playing = playing_spotify();
    let mut paused = playing_spotify();
    paused.media.playing = false;
    assert_ne!(route_key(&playing), route_key(&paused));
}

#[test]
fn the_route_key_holds_while_nothing_it_follows_changes() {
    let mut later = playing_spotify();
    later.media.title = "Another song".into();
    later.brightness = Vec::new();
    assert_eq!(route_key(&playing_spotify()), route_key(&later));
}
