use super::*;

fn exe(pid: u32, stem: &str) -> Candidate {
    Candidate {
        pid,
        aumid: None,
        exe_stem: stem.to_string(),
    }
}

fn packaged(pid: u32, aumid: &str, stem: &str) -> Candidate {
    Candidate {
        pid,
        aumid: Some(aumid.to_string()),
        exe_stem: stem.to_string(),
    }
}

#[test]
fn desktop_spotify_matches_by_exe_stem() {
    assert_eq!(
        matching_pids("Spotify.exe", &[exe(10, "Spotify"), exe(11, "chrome")]),
        vec![10]
    );
}

#[test]
fn store_spotify_matches_by_packaged_id() {
    let id = "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify";
    let candidates = [packaged(7, id, "Spotify"), exe(8, "notepad")];
    assert_eq!(matching_pids(id, &candidates), vec![7]);
}

#[test]
fn packaged_family_matches_a_child_process() {
    let source = "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify";
    let child = packaged(
        9,
        "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!SpotifyHelper",
        "helper",
    );
    assert_eq!(matching_pids(source, &[child]), vec![9]);
}

#[test]
fn a_browser_short_name_maps_to_its_exe() {
    assert_eq!(matching_pids("Chrome", &[exe(1, "chrome")]), vec![1]);
    assert_eq!(matching_pids("msedge", &[exe(2, "msedge")]), vec![2]);
    assert_eq!(
        matching_pids("Microsoft.Edge", &[exe(3, "msedge")]),
        Vec::<u32>::new()
    );
    assert_eq!(matching_pids("firefox", &[exe(4, "firefox")]), vec![4]);
}

#[test]
fn every_process_of_the_app_is_returned_once() {
    let candidates = [
        exe(5, "chrome"),
        exe(6, "chrome"),
        exe(5, "chrome"),
        exe(7, "slack"),
    ];
    assert_eq!(matching_pids("Chrome", &candidates), vec![5, 6]);
}

#[test]
fn matching_ignores_case() {
    assert_eq!(matching_pids("SPOTIFY.EXE", &[exe(3, "spotify")]), vec![3]);
}

#[test]
fn no_session_means_no_match() {
    assert!(matching_pids("Spotify.exe", &[]).is_empty());
    assert!(matching_pids("Spotify.exe", &[exe(1, "vlc")]).is_empty());
}

#[test]
fn an_empty_source_or_exe_never_matches() {
    assert!(matching_pids("", &[exe(1, "")]).is_empty());
    assert!(matching_pids("Spotify.exe", &[exe(1, "")]).is_empty());
}

#[test]
fn pid_zero_is_the_system_sounds_session_and_never_matches() {
    assert!(matching_pids("Spotify.exe", &[exe(0, "spotify")]).is_empty());
}

#[test]
fn a_similar_name_is_not_a_match() {
    assert!(matching_pids("Spotify.exe", &[exe(1, "spotifylauncher")]).is_empty());
}
