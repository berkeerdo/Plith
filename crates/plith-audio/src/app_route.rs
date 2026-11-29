//! Per-app output routing: the persisted default endpoint of a process, through the
//! undocumented `IAudioPolicyConfigFactory`.
//!
//! The interface has no contract, so everything here fails closed: one activation at start, a
//! readable answer required before the feature is offered, a read back after every write and
//! the feature off for the run after one failed write (see the service in `plith`). The pure rules (id
//! wrapper, process match, stations) are in `plith-core`.

mod factory;
mod process;
pub mod service;
mod sessions;

use std::fmt;

pub use factory::PolicyFactory;
use plith_core::app_route::matching::Candidate;
pub use sessions::RenderSession;
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::core::w;

use crate::endpoints::com::{ComGuard, create_enumerator};

/// What the route service last read or did, for one media source.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RouteSnapshot {
    /// Routing works on this machine this run (the factory activated and answered a read).
    pub available: bool,
    /// One line for the log: the build and why routing is on or off.
    pub note: String,
    /// The media source the reading below is for (SMTC app user model id).
    pub source_id: String,
    /// Whether the source has an audio session.
    pub found: bool,
    /// The endpoint id the source is routed to; `None` follows the default.
    pub current: Option<String>,
    /// Counts finished route writes, so a reader sees a result it has not seen.
    pub write_seq: u64,
    /// Whether the last route write took (read back equal).
    pub write_ok: bool,
}

/// A failed Windows call: what was called and its HRESULT (0 when there was none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteError {
    /// The call or check that failed.
    pub what: &'static str,
    /// Its HRESULT.
    pub hresult: i32,
}

impl RouteError {
    pub(crate) fn new(what: &'static str, hresult: i32) -> Self {
        Self { what, hresult }
    }
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (HRESULT {:#010x})", self.what, self.hresult)
    }
}

/// The Windows build number (`26300`), read from the registry; 0 when unreadable.
#[must_use]
pub fn windows_build() -> u32 {
    let mut buf = [0u16; 16];
    let mut bytes = u32::try_from(size_of_val(&buf)).unwrap_or(32);
    // SAFETY: `buf` is a writable buffer of `bytes` bytes; the value is a registry string.
    let code = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&raw mut bytes),
        )
    };
    if code.is_err() {
        return 0;
    }
    let units = (bytes as usize / 2).saturating_sub(1).min(buf.len());
    String::from_utf16_lossy(&buf[..units])
        .trim()
        .parse()
        .unwrap_or(0)
}

/// Every render session on every active endpoint. Needs COM on the calling thread (this joins
/// the multithreaded apartment when the thread has none).
///
/// # Errors
/// [`RouteError`] when COM or the device enumerator is unavailable.
pub fn list_sessions() -> Result<Vec<RenderSession>, RouteError> {
    let _com = ComGuard::init().map_err(|e| RouteError::new("CoInitializeEx", e.code().0))?;
    let en = create_enumerator().map_err(|e| RouteError::new("MMDeviceEnumerator", e.code().0))?;
    Ok(sessions::render_sessions(&en))
}

/// The distinct processes among `sessions` that play `source_id`.
#[must_use]
pub fn pids_of(source_id: &str, sessions: &[RenderSession]) -> Vec<u32> {
    let candidates: Vec<Candidate> = sessions.iter().map(|s| s.process.clone()).collect();
    plith_core::app_route::matching::matching_pids(source_id, &candidates)
}
