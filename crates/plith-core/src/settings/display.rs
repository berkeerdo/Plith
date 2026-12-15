//! The monitor choice, the collapse delay, the rest delay and the OSD hold: their model, keys
//! and lines.
//!
//! The file stores milliseconds. A number off the list snaps to the nearest choice (a tie goes
//! up), so a hand-edited value never leaves the window without a selected box.

/// How long the open island waits after the pointer leaves before it collapses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CollapseDelay {
    /// 0.4 s, the delay before this was a setting.
    #[default]
    Ms400,
    /// One second.
    S1,
    /// Two seconds.
    S2,
    /// Five seconds.
    S5,
}

impl CollapseDelay {
    /// Every choice in the window's order.
    pub const ALL: [Self; 4] = [Self::Ms400, Self::S1, Self::S2, Self::S5];

    /// The delay in milliseconds.
    #[must_use]
    pub fn ms(self) -> u32 {
        match self {
            Self::Ms400 => 400,
            Self::S1 => 1000,
            Self::S2 => 2000,
            Self::S5 => 5000,
        }
    }

    /// The delay in seconds.
    #[must_use]
    pub fn secs(self) -> f64 {
        f64::from(self.ms()) / 1000.0
    }

    /// The choice nearest to `ms`; a tie goes up.
    #[must_use]
    pub fn nearest(ms: i64) -> Self {
        nearest(&Self::ALL, ms, |c| i64::from(c.ms()))
    }
}

/// How long the pointer rests on the collapsed pill before the pill takes clicks (ADR 0038).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RestDelay {
    /// 0.1 s.
    Ms100,
    /// 0.2 s, the rest before this was a setting (ADR 0032).
    #[default]
    Ms200,
    /// 0.4 s.
    Ms400,
    /// 0.7 s.
    Ms700,
}

impl RestDelay {
    /// Every choice in the window's order.
    pub const ALL: [Self; 4] = [Self::Ms100, Self::Ms200, Self::Ms400, Self::Ms700];

    /// The rest in milliseconds.
    #[must_use]
    pub fn ms(self) -> u32 {
        match self {
            Self::Ms100 => 100,
            Self::Ms200 => 200,
            Self::Ms400 => 400,
            Self::Ms700 => 700,
        }
    }

    /// The choice nearest to `ms`; a tie goes up.
    #[must_use]
    pub fn nearest(ms: i64) -> Self {
        nearest(&Self::ALL, ms, |c| i64::from(c.ms()))
    }
}

/// How long the OSD stays after the last change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OsdHold {
    /// 1.5 s, the hold before this was a setting.
    #[default]
    Ms1500,
    /// Three seconds.
    S3,
    /// Five seconds.
    S5,
}

impl OsdHold {
    /// Every choice in the window's order.
    pub const ALL: [Self; 3] = [Self::Ms1500, Self::S3, Self::S5];

    /// The hold in milliseconds.
    #[must_use]
    pub fn ms(self) -> u16 {
        match self {
            Self::Ms1500 => 1500,
            Self::S3 => 3000,
            Self::S5 => 5000,
        }
    }

    /// The choice nearest to `ms`; a tie goes up.
    #[must_use]
    pub fn nearest(ms: i64) -> Self {
        nearest(&Self::ALL, ms, |c| i64::from(c.ms()))
    }
}

/// The entry of `all` (sorted ascending) nearest to `ms`; a tie goes to the later entry.
fn nearest<T: Copy>(all: &[T], ms: i64, value: impl Fn(T) -> i64) -> T {
    let mut best = all[0];
    for &choice in all {
        if (value(choice) - ms).abs() <= (value(best) - ms).abs() {
            best = choice;
        }
    }
    best
}

/// Where the island and the OSD live, their two timings, and whether the island shows track
/// and output changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayPrefs {
    /// The chosen monitor's device path; empty means the primary monitor.
    pub monitor_path: String,
    /// The chosen monitor's name as last seen, for showing while it is unplugged.
    pub monitor_name: String,
    /// The collapse delay.
    pub collapse: CollapseDelay,
    /// The rest before the collapsed pill takes clicks.
    pub rest: RestDelay,
    /// The OSD hold.
    pub osd_hold: OsdHold,
    /// Track and output changes show as a brief on the island; levels always do.
    pub brief_media: bool,
}

impl Default for DisplayPrefs {
    fn default() -> Self {
        Self {
            monitor_path: String::new(),
            monitor_name: String::new(),
            collapse: CollapseDelay::default(),
            rest: RestDelay::default(),
            osd_hold: OsdHold::default(),
            brief_media: true,
        }
    }
}

/// Applies one display line. `None` for a key it does not own; otherwise whether the value was
/// good. A number off the list is good: it snaps.
pub(super) fn apply(d: &mut DisplayPrefs, key: &str, value: &str) -> Option<bool> {
    match key {
        "display.monitor" => value.clone_into(&mut d.monitor_path),
        "display.monitor_name" => value.clone_into(&mut d.monitor_name),
        "display.collapse_ms" => {
            let Ok(ms) = value.parse::<i64>() else {
                return Some(false);
            };
            d.collapse = CollapseDelay::nearest(ms);
        }
        "display.rest_ms" => {
            let Ok(ms) = value.parse::<i64>() else {
                return Some(false);
            };
            d.rest = RestDelay::nearest(ms);
        }
        "display.osd_hold_ms" => {
            let Ok(ms) = value.parse::<i64>() else {
                return Some(false);
            };
            d.osd_hold = OsdHold::nearest(ms);
        }
        "display.brief_media" => {
            let Some(on) = super::parse_bool(value) else {
                return Some(false);
            };
            d.brief_media = on;
        }
        _ => return None,
    }
    Some(true)
}

/// The six display lines in a fixed order, each ending with a newline.
pub(super) fn lines(d: &DisplayPrefs) -> String {
    format!(
        "display.monitor={}\ndisplay.monitor_name={}\ndisplay.collapse_ms={}\n\
         display.rest_ms={}\ndisplay.osd_hold_ms={}\ndisplay.brief_media={}\n",
        d.monitor_path,
        d.monitor_name,
        d.collapse.ms(),
        d.rest.ms(),
        d.osd_hold.ms(),
        super::on_off(d.brief_media),
    )
}

#[cfg(test)]
mod tests;
