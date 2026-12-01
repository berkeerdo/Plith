//! Which monitor a stored device path means, and the names the settings window shows.
//!
//! A monitor is known by its device path (`DISPLAYCONFIG_TARGET_DEVICE_NAME.monitorDevicePath`),
//! which survives a reconnect and a reboot; the `\\.\DISPLAYn` name does not.

/// One connected monitor as Windows lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorEntry {
    /// The device path.
    pub path: String,
    /// The friendly name; empty when Windows has none.
    pub name: String,
    /// Whether it is the primary monitor.
    pub primary: bool,
}

/// What a stored choice means against the connected monitors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolved {
    /// Nothing chosen: the primary monitor.
    Primary,
    /// The chosen monitor, by its index in the list.
    Chosen(usize),
    /// The chosen monitor is not connected: the primary stands in, the choice is kept.
    Gone,
}

/// Resolves `stored` (a device path, empty for the primary) against `entries`. Paths compare
/// ignoring ASCII case.
#[must_use]
pub fn resolve(stored: &str, entries: &[MonitorEntry]) -> Resolved {
    if stored.is_empty() {
        return Resolved::Primary;
    }
    entries
        .iter()
        .position(|e| e.path.eq_ignore_ascii_case(stored))
        .map_or(Resolved::Gone, Resolved::Chosen)
}

/// The log line for a resolve: `display: <name> (chosen|primary|gone, on primary)`. `name` is
/// the stored name of the choice (`?` when none was stored).
#[must_use]
pub fn resolved_line(name: &str, resolved: Resolved) -> String {
    let name = if name.is_empty() { "?" } else { name };
    match resolved {
        Resolved::Primary => "display: primary (primary)".to_owned(),
        Resolved::Chosen(_) => format!("display: {name} (chosen)"),
        Resolved::Gone => format!("display: {name} (gone, on primary)"),
    }
}

/// The name shown for each entry: Windows' own name, `<fallback> n` when it has none (n counts
/// from 1 in list order), and ` 2`, ` 3` after a name an earlier entry already shows.
#[must_use]
pub fn shown_names(entries: &[MonitorEntry], fallback: &str) -> Vec<String> {
    let mut shown: Vec<String> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let base = if entry.name.is_empty() {
            format!("{fallback} {}", index + 1)
        } else {
            entry.name.clone()
        };
        let mut name = base.clone();
        let mut n = 1;
        while shown.contains(&name) {
            n += 1;
            name = format!("{base} {n}");
        }
        shown.push(name);
    }
    shown
}

#[cfg(test)]
mod tests;
