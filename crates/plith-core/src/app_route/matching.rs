//! Which processes play a media source. SMTC names the source by an app user model id, never
//! by a process id, so the match is by identity: the packaged id first, then the exe name.

/// What the Windows side learned about one process that has a render audio session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// Process id.
    pub pid: u32,
    /// The packaged app user model id of the process, when it has one.
    pub aumid: Option<String>,
    /// File name of the process image without a path or `.exe`; empty when unreadable.
    pub exe_stem: String,
}

/// Exe names a short SMTC source id stands for (browsers report `Chrome`, `msedge`, ...).
const ALIASES: &[(&str, &[&str])] = &[
    ("chrome", &["chrome"]),
    ("googlechrome", &["chrome"]),
    ("edge", &["msedge"]),
    ("microsoftedge", &["msedge"]),
    ("msedge", &["msedge"]),
    ("firefox", &["firefox"]),
    ("mozillafirefox", &["firefox"]),
    ("brave", &["brave"]),
    ("opera", &["opera"]),
    ("vivaldi", &["vivaldi"]),
];

/// The part of the source id after `!`, as a lower case exe stem (`Spotify.exe` and
/// `SpotifyAB.SpotifyMusic_x!Spotify` both give `spotify`).
fn source_stem(source_id: &str) -> String {
    let app = source_id.rsplit('!').next().unwrap_or_default();
    let file = app.rsplit(['\\', '/']).next().unwrap_or_default();
    let lower = file.to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

/// The family name of a packaged id (`Family_hash!App` gives `Family_hash`).
fn family(aumid: &str) -> &str {
    aumid.split('!').next().unwrap_or_default()
}

fn stem_matches(source_stem: &str, exe_stem: &str) -> bool {
    if source_stem.is_empty() || exe_stem.is_empty() {
        return false;
    }
    let exe = exe_stem.to_lowercase();
    if exe == source_stem {
        return true;
    }
    ALIASES
        .iter()
        .any(|(alias, exes)| *alias == source_stem && exes.contains(&exe.as_str()))
}

/// Whether `candidate` is the app `source_id` names. A packaged id match wins over a name
/// match; a window title or display name never counts.
#[must_use]
pub fn is_source(source_id: &str, candidate: &Candidate) -> bool {
    if source_id.is_empty() {
        return false;
    }
    if let Some(aumid) = candidate.aumid.as_deref().filter(|a| !a.is_empty()) {
        if aumid.eq_ignore_ascii_case(source_id) {
            return true;
        }
        if source_id.contains('!') && family(aumid).eq_ignore_ascii_case(family(source_id)) {
            return true;
        }
    }
    stem_matches(&source_stem(source_id), &candidate.exe_stem)
}

/// The distinct process ids that play `source_id`, in the order given. Empty when the app has
/// no audio session (closed, or never played): the caller does nothing and says so.
#[must_use]
pub fn matching_pids(source_id: &str, candidates: &[Candidate]) -> Vec<u32> {
    let mut pids = Vec::new();
    for candidate in candidates {
        if candidate.pid != 0 && is_source(source_id, candidate) && !pids.contains(&candidate.pid) {
            pids.push(candidate.pid);
        }
    }
    pids
}

#[cfg(test)]
mod tests;
