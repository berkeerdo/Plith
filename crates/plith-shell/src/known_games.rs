//! Games Windows itself knows (Game Bar's list, `HKCU\System\GameConfigStore\Children`).
use crate::foreground::base_name_from_full_path;
use std::collections::HashSet;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_ENUMERATE_SUB_KEYS, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW,
    RegGetValueW, RegOpenKeyExW,
};
use windows::core::{PCWSTR, PWSTR, w};

/// The key whose children each describe one game Windows has seen.
const CHILDREN: PCWSTR = w!(r"System\GameConfigStore\Children");
/// The value of a child that holds the game's full image path.
const EXE_VALUE: PCWSTR = w!("MatchedExeFullPath");
/// Longest registry key name, in UTF-16 units, plus the terminator.
const KEY_NAME_MAX: usize = 256;
/// Longest image path read; longer values are skipped.
const PATH_MAX: usize = 1024;

/// Lower-case base names of the games Windows knows.
#[derive(Debug, Default, Clone)]
pub struct KnownGames {
    names: HashSet<String>,
}

impl KnownGames {
    /// Builds the set from full image paths; empty values are ignored.
    #[must_use]
    pub fn from_paths(paths: &[String]) -> Self {
        let names = paths
            .iter()
            .filter_map(|path| base_name_from_full_path(path.trim()))
            .collect();
        Self { names }
    }

    /// Reads the list from the registry. A missing key gives an empty set.
    #[must_use]
    pub fn load() -> Self {
        Self::from_paths(&read_paths())
    }

    /// Whether `exe` (any case) is in the set.
    #[must_use]
    pub fn contains(&self, exe: &str) -> bool {
        !exe.is_empty() && self.names.contains(&exe.to_lowercase())
    }

    /// Adds one base name (any case); empty names are ignored.
    pub fn insert(&mut self, exe: &str) {
        if !exe.is_empty() {
            self.names.insert(exe.to_lowercase());
        }
    }

    /// How many names are held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// Closes the key on drop.
struct Open(HKEY);

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful open and is closed once, here.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

fn read_paths() -> Vec<String> {
    let mut key = HKEY::default();
    // SAFETY: a constant NUL-terminated name; `key` receives the handle.
    let code = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            CHILDREN,
            None,
            KEY_ENUMERATE_SUB_KEYS,
            &raw mut key,
        )
    };
    if code != ERROR_SUCCESS {
        return Vec::new();
    }
    let parent = Open(key);
    let mut paths = Vec::new();
    for index in 0_u32.. {
        let mut name = [0_u16; KEY_NAME_MAX];
        let mut len = u32::try_from(name.len()).unwrap_or(0);
        // SAFETY: the buffer and its length match; the optional outputs are not requested.
        let code = unsafe {
            RegEnumKeyExW(
                parent.0,
                index,
                Some(PWSTR(name.as_mut_ptr())),
                &raw mut len,
                None,
                None,
                None,
                None,
            )
        };
        if code != ERROR_SUCCESS {
            break;
        }
        if let Some(path) = read_path(parent.0, &name) {
            paths.push(path);
        }
    }
    paths
}

/// The `MatchedExeFullPath` of the child named by the NUL-terminated `child`.
fn read_path(parent: HKEY, child: &[u16]) -> Option<String> {
    let mut buffer = [0_u16; PATH_MAX];
    let mut bytes = u32::try_from(size_of_val(&buffer)).unwrap_or(0);
    // SAFETY: `child` is NUL-terminated (the enumeration wrote it); the buffer and its byte
    // size match.
    let code = unsafe {
        RegGetValueW(
            parent,
            PCWSTR(child.as_ptr()),
            EXE_VALUE,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&raw mut bytes),
        )
    };
    if code != ERROR_SUCCESS {
        return None;
    }
    let units = (usize::try_from(bytes).ok()? / 2).min(PATH_MAX);
    let text = String::from_utf16_lossy(&buffer[..units]);
    Some(text.trim_end_matches('\0').to_string())
}

#[cfg(test)]
mod tests;
