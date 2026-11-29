//! What a process id says about its app: the image name and the packaged app user model id.

use plith_core::app_route::matching::Candidate;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

/// Closes the process handle on every path.
struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful `OpenProcess` and is closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// The match facts of `pid`; `None` when the process cannot be opened (gone, or protected).
pub(super) fn candidate(pid: u32) -> Option<Candidate> {
    // SAFETY: a limited query handle, closed by the guard.
    let process =
        Handle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?);
    Some(Candidate {
        pid,
        aumid: aumid(process.0),
        exe_stem: exe_stem(process.0),
    })
}

fn exe_stem(process: HANDLE) -> String {
    let mut buf = [0u16; 520];
    let mut len = 520u32;
    // SAFETY: `buf` is a writable buffer of `len` units.
    let ok = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &raw mut len,
        )
    }
    .is_ok();
    if !ok {
        return String::new();
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    let file = path.rsplit(['\\', '/']).next().unwrap_or_default();
    let lower = file.to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_owned()
}

/// The packaged app user model id; `None` for an unpackaged process.
fn aumid(process: HANDLE) -> Option<String> {
    let mut buf = [0u16; 256];
    let mut len = 256u32;
    // SAFETY: `buf` holds `len` units; the call reports the needed size when it is too small.
    let code =
        unsafe { GetApplicationUserModelId(process, &raw mut len, Some(PWSTR(buf.as_mut_ptr()))) };
    // An unpackaged process answers APPMODEL_ERROR_NO_APPLICATION; a too small buffer is just
    // as unusable here (real ids are far shorter than 256 units).
    if code.is_err() {
        return None;
    }
    let used = (len as usize).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..used]))
}
