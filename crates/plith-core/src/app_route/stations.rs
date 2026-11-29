//! The stations of the output picker: `VARSAYILAN` first, then the reachable outputs, the
//! current one marked. The list is read once when the picker opens.

/// One active render output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Core Audio endpoint id.
    pub id: String,
    /// The short name the page writes.
    pub label: String,
}

/// What a station routes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Follow the Windows default output (clears the app's own choice).
    Default,
    /// This output.
    Output(Output),
}

/// One station on the branch line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    /// Where a click sends the app.
    pub target: Target,
    /// Whether this is where the app plays now.
    pub current: bool,
}

/// The picker's stations and whether more outputs exist than fit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stations {
    /// `Default` first, then at most [`MAX_OUTPUTS`] outputs.
    pub items: Vec<Station>,
    /// More outputs exist: the last word `DAHA FAZLA` opens the Windows volume mixer.
    pub more: bool,
}

/// Outputs shown besides `VARSAYILAN` (four stations in all).
pub const MAX_OUTPUTS: usize = 3;

/// The stations for `outputs` when the app plays on `current` (`None` follows the default).
/// An output that is the current one never falls off the list: it takes the last slot.
#[must_use]
pub fn choose(outputs: &[Output], current: Option<&str>) -> Stations {
    let is_current = |o: &Output| current.is_some_and(|c| c.eq_ignore_ascii_case(&o.id));
    let mut shown: Vec<&Output> = outputs.iter().take(MAX_OUTPUTS).collect();
    let more = outputs.len() > MAX_OUTPUTS;
    if more
        && !shown.iter().any(|o| is_current(o))
        && let Some(anchor) = outputs.iter().find(|o| is_current(o))
    {
        shown.pop();
        shown.push(anchor);
    }
    let mut items = vec![Station {
        target: Target::Default,
        current: current.is_none(),
    }];
    items.extend(shown.into_iter().map(|o| Station {
        target: Target::Output(o.clone()),
        current: is_current(o),
    }));
    Stations { items, more }
}

/// Whether a route read back is the one that was written (`None` is the default on both
/// sides). Ids compare ignoring case, as Windows does.
#[must_use]
pub fn readback_matches(wanted: Option<&str>, read: Option<&str>) -> bool {
    match (wanted, read) {
        (None, None) => true,
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
