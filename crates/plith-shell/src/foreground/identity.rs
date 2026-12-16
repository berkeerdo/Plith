//! The app user model id of the window in front. Media sessions name their app by this id, so it
//! is what ties a paused film to the window that shows it.

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::core::PWSTR;

/// Room for an id, in UTF-16 units; real ids are far shorter.
const ID_MAX: usize = 256;

/// The id of the packaged process `pid`; `None` for an unpackaged or unreadable one.
fn of_process(pid: u32) -> Option<String> {
    let mut buffer = [0_u16; ID_MAX];
    let mut len = u32::try_from(ID_MAX).unwrap_or(0);
    // SAFETY: a plain id and access mask; the handle is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    // SAFETY: the buffer and `len` match; the handle is live for the call.
    let code = unsafe {
        GetApplicationUserModelId(process, &raw mut len, Some(PWSTR(buffer.as_mut_ptr())))
    };
    // SAFETY: the handle came from OpenProcess above and is closed once.
    let _ = unsafe { CloseHandle(process) };
    if code.is_err() {
        return None;
    }
    // `len` counts the terminating zero.
    let used = usize::try_from(len).unwrap_or(0).saturating_sub(1);
    Some(String::from_utf16_lossy(buffer.get(..used)?))
}

/// The id set on the window itself: store apps run behind `ApplicationFrameHost`, whose process
/// has no id of theirs.
fn of_window(hwnd: HWND) -> Option<String> {
    // SAFETY: the call accepts any window handle value and fails on a stale one.
    let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(hwnd) }.ok()?;
    let key = PKEY_AppUserModel_ID;
    // SAFETY: the key outlives the call; the returned value owns its memory.
    let value = unsafe { store.GetValue(&raw const key) }.ok()?;
    let id = value.to_string();
    (!id.is_empty()).then_some(id)
}

/// The app user model id behind the window: the process's, else the window's.
pub(super) fn aumid_of_window(hwnd: HWND) -> Option<String> {
    let mut pid = 0_u32;
    // SAFETY: `pid` is writable; a stale handle only leaves it 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    (pid != 0)
        .then(|| of_process(pid))
        .flatten()
        .or_else(|| of_window(hwnd))
}
