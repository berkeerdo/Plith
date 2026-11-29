//! The render audio sessions of every active endpoint: which process plays where.

use plith_core::app_route::matching::Candidate;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::core::{Interface, PCWSTR};

use super::process::candidate;
use crate::endpoints::com::list_active;

/// One session: a process that has a render stream open on an endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderSession {
    /// The endpoint the stream plays on (Core Audio id).
    pub endpoint_id: String,
    /// What is known about the process.
    pub process: Candidate,
    /// Whether the stream is playing now (else paused or idle).
    pub active: bool,
}

/// Every session on every active render endpoint, skipping the system sounds and processes that
/// cannot be opened. Empty when the stack fails: no match is an expected state.
pub(crate) fn render_sessions(en: &IMMDeviceEnumerator) -> Vec<RenderSession> {
    let mut found = Vec::new();
    for endpoint in list_active(en) {
        let wide: Vec<u16> = endpoint.id.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `wide` is NUL terminated and outlives the call; the interfaces are owned.
        let manager = unsafe {
            en.GetDevice(PCWSTR(wide.as_ptr()))
                .and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None))
        };
        let Ok(manager) = manager else {
            continue;
        };
        found.extend(endpoint_sessions(&manager, &endpoint.id));
    }
    found
}

fn endpoint_sessions(manager: &IAudioSessionManager2, endpoint_id: &str) -> Vec<RenderSession> {
    // SAFETY: plain enumeration on a live manager.
    let Ok(list) = (unsafe { manager.GetSessionEnumerator() }) else {
        return Vec::new();
    };
    let count = unsafe { list.GetCount() }.unwrap_or(0);
    (0..count)
        .filter_map(|i| {
            // SAFETY: `i` is below the count just read; the control is an owned interface.
            let control = unsafe { list.GetSession(i) }.ok()?;
            let control: IAudioSessionControl2 = control.cast().ok()?;
            // SAFETY: plain getters on a live interface. `S_OK` of the system sounds query means yes.
            let (system, pid, state) = unsafe {
                (
                    control.IsSystemSoundsSession().0 == 0,
                    control.GetProcessId().ok()?,
                    control.GetState().ok()?,
                )
            };
            if system || pid == 0 {
                return None;
            }
            Some(RenderSession {
                endpoint_id: endpoint_id.to_owned(),
                process: candidate(pid)?,
                active: state == AudioSessionStateActive,
            })
        })
        .collect()
}
