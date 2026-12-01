//! The connected monitors by device path, and the resolver both exes share.

use plith_core::monitor_choice::{MonitorEntry, Resolved, resolve};
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
    DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME, DisplayConfigGetDeviceInfo,
    GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
};
use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows::core::BOOL;

use crate::info::{MonitorInfo, info_ex, monitor_info, primary_handle, primary_monitor};

/// One active display path: its GDI source name, the monitor's device path and friendly name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Target {
    pub(crate) gdi: String,
    pub(crate) path: String,
    pub(crate) name: String,
}

/// One connected monitor: the entry the settings window shows and its GDI source name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// Path, friendly name and whether it is the primary.
    pub entry: MonitorEntry,
    /// The `\\.\DISPLAYn` name of its source, valid until the next display change.
    pub gdi: String,
}

/// The text of a NUL-terminated (or full) UTF-16 buffer.
pub(crate) fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&u| u == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

/// Keeps the first target of each source: a cloned pair shows one picture, so the island has
/// one place on it.
pub(crate) fn one_per_source(targets: Vec<Target>) -> Vec<Target> {
    let mut kept: Vec<Target> = Vec::with_capacity(targets.len());
    for target in targets {
        if !kept.iter().any(|k| k.gdi.eq_ignore_ascii_case(&target.gdi)) {
            kept.push(target);
        }
    }
    kept
}

/// The active display paths, or an empty list when Windows reports none (a remote session) or
/// a query fails.
fn active_paths() -> Vec<DISPLAYCONFIG_PATH_INFO> {
    let (mut paths, mut modes) = (0_u32, 0_u32);
    // SAFETY: both counters are valid out pointers for the call.
    let sized = unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &raw mut paths, &raw mut modes)
    };
    if sized != ERROR_SUCCESS || paths == 0 {
        return Vec::new();
    }
    let mut path_info = vec![DISPLAYCONFIG_PATH_INFO::default(); paths as usize];
    let mut mode_info = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
    // SAFETY: the arrays hold the counts passed in, which the call may lower.
    let queried = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &raw mut paths,
            path_info.as_mut_ptr(),
            &raw mut modes,
            mode_info.as_mut_ptr(),
            None,
        )
    };
    if queried != ERROR_SUCCESS {
        return Vec::new();
    }
    path_info.truncate(paths as usize);
    path_info
}

/// The source and target names of one path, or `None` when either query fails.
fn target_of(path: &DISPLAYCONFIG_PATH_INFO) -> Option<Target> {
    let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
        header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(
            DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            path.sourceInfo.adapterId,
            path.sourceInfo.id,
        ),
        ..Default::default()
    };
    let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(
            DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            path.targetInfo.adapterId,
            path.targetInfo.id,
        ),
        ..Default::default()
    };
    // SAFETY: each packet starts with its header, whose size names the whole packet.
    let ok = unsafe {
        DisplayConfigGetDeviceInfo(&raw mut source.header) == 0
            && DisplayConfigGetDeviceInfo(&raw mut target.header) == 0
    };
    ok.then(|| Target {
        gdi: from_wide(&source.viewGdiDeviceName),
        path: from_wide(&target.monitorDevicePath),
        name: from_wide(&target.monitorFriendlyDeviceName),
    })
}

fn header<T>(
    kind: windows::Win32::Devices::Display::DISPLAYCONFIG_DEVICE_INFO_TYPE,
    adapter: windows::Win32::Foundation::LUID,
    id: u32,
) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER {
        r#type: kind,
        size: u32::try_from(size_of::<T>()).unwrap_or(0),
        adapterId: adapter,
        id,
    }
}

/// The GDI device name of `hmon`, or an empty string.
fn gdi_name(hmon: isize) -> String {
    info_ex(HMONITOR(hmon as *mut core::ffi::c_void))
        .map(|i| from_wide(&i.szDevice))
        .unwrap_or_default()
}

/// The connected monitors in Windows' path order, one per source.
#[must_use]
pub fn list() -> Vec<Listed> {
    let primary = gdi_name(primary_handle());
    let targets = active_paths().iter().filter_map(target_of).collect();
    one_per_source(targets)
        .into_iter()
        .map(|t| Listed {
            entry: MonitorEntry {
                primary: t.gdi.eq_ignore_ascii_case(&primary),
                path: t.path,
                name: t.name,
            },
            gdi: t.gdi,
        })
        .collect()
}

unsafe extern "system" fn collect(hmon: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `data` is the `Vec` that `handle_of` passes and keeps alive for the enumeration.
    let found = unsafe { &mut *(data.0 as *mut Vec<isize>) };
    found.push(hmon.0 as isize);
    BOOL::from(true)
}

/// The `HMONITOR` whose GDI name is `gdi`, if one is attached now.
fn handle_of(gdi: &str) -> Option<isize> {
    let mut found: Vec<isize> = Vec::new();
    // SAFETY: the callback only pushes into `found`, which outlives the synchronous call.
    let _ =
        unsafe { EnumDisplayMonitors(None, None, Some(collect), LPARAM(&raw mut found as isize)) };
    found
        .into_iter()
        .find(|&h| gdi_name(h).eq_ignore_ascii_case(gdi))
}

/// The monitor for the stored device path `path` (empty for the primary) and what the choice
/// resolved to. A gone monitor, a remote session without paths and any failed query all give
/// the primary.
#[must_use]
pub fn monitor_for(path: &str) -> (MonitorInfo, Resolved) {
    if path.is_empty() {
        return (primary_monitor(), Resolved::Primary);
    }
    let listed = list();
    let entries: Vec<MonitorEntry> = listed.iter().map(|l| l.entry.clone()).collect();
    match resolve(path, &entries) {
        Resolved::Chosen(index) => match handle_of(&listed[index].gdi) {
            Some(handle) => (monitor_info(handle), Resolved::Chosen(index)),
            None => (primary_monitor(), Resolved::Gone),
        },
        other => (primary_monitor(), other),
    }
}

#[cfg(test)]
mod tests;
