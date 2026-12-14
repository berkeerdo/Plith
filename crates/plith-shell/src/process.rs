//! Process-wide setup.

use plith_core::situation::Quns;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};

/// Makes the process per-monitor DPI aware (v2). Call once, before creating any window.
///
/// # Errors
/// Returns the Win32 error, for example when the awareness was already set.
pub fn init_process() -> windows::core::Result<()> {
    // SAFETY: the call takes a plain constant and has no pointer arguments.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
}

/// Makes the calling thread a single-threaded apartment with OLE (needed for drag and drop).
/// Call on the UI thread before creating the window; pair a success with [`uninit_ui_thread`].
///
/// # Errors
/// Returns the COM error when the apartment cannot be entered.
pub fn init_ui_thread() -> windows::core::Result<()> {
    // SAFETY: the reserved argument must be null, which `None` passes.
    unsafe { OleInitialize(None) }
}

/// Leaves the apartment entered by a successful [`init_ui_thread`], on the same thread.
pub fn uninit_ui_thread() {
    // SAFETY: balances one successful `OleInitialize` on this thread.
    unsafe { OleUninitialize() }
}

/// Names the reason the user must not be disturbed right now (an exclusive fullscreen game, a
/// busy state or presentation mode), or `None` when it is fine to show a window. Fails closed:
/// when the query itself fails it reports `QUNS_QUERY_FAILED`.
#[must_use]
pub fn user_busy() -> Option<&'static str> {
    match crate::foreground::quns_now() {
        Quns::Failed => Some("QUNS_QUERY_FAILED"),
        Quns::D3dFullscreen => Some("QUNS_RUNNING_D3D_FULL_SCREEN"),
        Quns::Busy => Some("QUNS_BUSY"),
        Quns::Presentation => Some("QUNS_PRESENTATION_MODE"),
        Quns::Clear => None,
    }
}

/// The creation time of this process as a FILETIME (100 ns ticks since 1601), to tell a reused
/// process id apart. Zero when the query fails.
#[must_use]
pub fn creation_time() -> u64 {
    let mut created = FILETIME::default();
    let (mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: the pseudo handle of the current process needs no closing; all four out pointers
    // are valid for the call.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &raw mut created,
            &raw mut exit,
            &raw mut kernel,
            &raw mut user,
        )
    };
    if ok.is_err() {
        return 0;
    }
    (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime)
}
