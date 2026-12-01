//! The user's game list: process names that count as a game even when windowed.

use std::collections::BTreeSet;

/// Process image names, lower case, sorted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Games {
    names: BTreeSet<String>,
}

/// The stored form of `exe`, or `None` when it cannot be a list entry.
fn normal(exe: &str) -> Option<String> {
    let name = exe.trim();
    if name.is_empty() || name.contains(['=', '|', '\n', '\r']) {
        return None;
    }
    Some(name.to_ascii_lowercase())
}

impl Games {
    /// Whether `exe` is listed; the comparison ignores ASCII case.
    #[must_use]
    pub fn contains(&self, exe: &str) -> bool {
        normal(exe).is_some_and(|n| self.names.contains(&n))
    }

    /// Adds `exe` when absent and removes it when present. Returns whether it is now listed.
    /// A name that cannot be stored is ignored and gives `false`.
    pub fn toggle(&mut self, exe: &str) -> bool {
        let Some(name) = normal(exe) else {
            return false;
        };
        if self.names.remove(&name) {
            return false;
        }
        self.names.insert(name);
        true
    }

    /// Removes `exe` when listed.
    pub fn remove(&mut self, exe: &str) {
        if let Some(name) = normal(exe) {
            self.names.remove(&name);
        }
    }

    /// The names in sorted order.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(String::as_str)
    }
}

/// Applies the `games` line. `None` for a key it does not own. Entries that cannot be stored are
/// dropped; the line itself is always good.
pub(super) fn apply(g: &mut Games, key: &str, value: &str) -> Option<bool> {
    if key != "games" {
        return None;
    }
    g.names = value.split('|').filter_map(normal).collect();
    Some(true)
}

/// The `games` line, ending with a newline.
pub(super) fn lines(g: &Games) -> String {
    format!("games={}\n", g.iter().collect::<Vec<_>>().join("|"))
}

#[cfg(test)]
mod tests;
