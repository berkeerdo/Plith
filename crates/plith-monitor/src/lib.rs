//! Monitors for the island and the OSD.
//!
//! [`primary_monitor`] and [`monitor_info`] describe one monitor; [`list`] names the connected
//! ones by device path; [`monitor_for`] turns a stored path into the monitor to use, falling
//! back to the primary. `plith.exe` and `plith-osd.exe` both resolve through this crate, so the
//! island and the OSD always agree.

mod info;
mod list;

pub use info::{MonitorInfo, is_remote_session, monitor_info, primary_monitor};
pub use list::{Listed, list, monitor_for};
pub use plith_core::monitor_choice::{MonitorEntry, Resolved};
