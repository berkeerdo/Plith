//! Global hotkeys: `RegisterHotKey` on the notch window and the key names Windows shows.

use crate::handles::hwnd_of;
use plith_core::hotkey::{Hotkey, HotkeyId, Mods};
use windows::Win32::Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, HWND, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyNameTextW, HOT_KEY_MODIFIERS, MAPVK_VK_TO_VSC, MOD_NOREPEAT, MapVirtualKeyW,
    RegisterHotKey, UnregisterHotKey,
};

/// What registering one hotkey came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bound {
    /// Registered.
    Ok,
    /// No combination is set, so nothing is registered.
    Unbound,
    /// Another program (or window) already owns the combination.
    Taken,
    /// `RegisterHotKey` failed with this Win32 error code.
    Failed(u32),
}

/// The registrations of the notch window.
///
/// `RegisterHotKey` binds to the thread that created the window and `WM_HOTKEY` arrives in that
/// thread's queue, so this value belongs to the UI thread only; it is neither `Send` nor `Sync`
/// because it holds an `HWND`.
pub struct Hotkeys {
    hwnd: HWND,
    last: [Option<Hotkey>; HotkeyId::COUNT],
    suspended: bool,
}

impl Hotkeys {
    /// A registry for the window with this handle value (see `Shell::hwnd`); nothing is bound yet.
    #[must_use]
    pub fn new(hwnd: isize) -> Self {
        Self {
            hwnd: hwnd_of(hwnd),
            last: [None; HotkeyId::COUNT],
            suspended: false,
        }
    }

    /// Replaces every binding: each id is unregistered, then registered again when set.
    /// While suspended the choice is only remembered and set ids report `Ok`.
    pub fn apply(
        &mut self,
        set: [(HotkeyId, Option<Hotkey>); HotkeyId::COUNT],
    ) -> [(HotkeyId, Bound); HotkeyId::COUNT] {
        for (id, key) in set {
            self.last[slot(id)] = key;
        }
        self.register_all()
    }

    /// Unregisters everything and keeps the choice, so a settings window can capture keys.
    pub fn suspend(&mut self) {
        self.suspended = true;
        for id in HotkeyId::ALL {
            self.unregister(id);
        }
    }

    /// Registers the remembered choice again and reports how each one went.
    pub fn resume(&mut self) -> [(HotkeyId, Bound); HotkeyId::COUNT] {
        self.suspended = false;
        self.register_all()
    }

    fn register_all(&mut self) -> [(HotkeyId, Bound); HotkeyId::COUNT] {
        // Release everything first: a combination may move between ids or swap.
        for id in HotkeyId::ALL {
            self.unregister(id);
        }
        HotkeyId::ALL.map(|id| {
            let bound = match self.last[slot(id)] {
                None => Bound::Unbound,
                Some(_) if self.suspended => Bound::Ok,
                Some(key) => self.register(id, key),
            };
            (id, bound)
        })
    }

    fn register(&self, id: HotkeyId, key: Hotkey) -> Bound {
        let mut mods = HOT_KEY_MODIFIERS(key.mods.bits());
        if matches!(id, HotkeyId::Summon | HotkeyId::Game) {
            mods |= MOD_NOREPEAT;
        }
        // SAFETY: `hwnd` is the notch window of this thread; the call only reads its arguments.
        let result = unsafe { RegisterHotKey(Some(self.hwnd), id as i32, mods, u32::from(key.vk)) };
        match result {
            Ok(()) => Bound::Ok,
            Err(e) if e.code() == ERROR_HOTKEY_ALREADY_REGISTERED.to_hresult() => Bound::Taken,
            Err(e) => Bound::Failed(u32::from_ne_bytes(e.code().0.to_ne_bytes()) & 0xFFFF),
        }
    }

    fn unregister(&self, id: HotkeyId) {
        // SAFETY: only reads its arguments; an id that is not registered just fails.
        let _ = unsafe { UnregisterHotKey(Some(self.hwnd), id as i32) };
    }
}

impl Drop for Hotkeys {
    fn drop(&mut self) {
        for id in HotkeyId::ALL {
            self.unregister(id);
        }
    }
}

/// Turns a `WM_HOTKEY` into an event; an id that is not ours is ignored.
pub(crate) fn on_message(inner: &crate::window::state::Inner, wparam: WPARAM) {
    let raw = i32::try_from(wparam.0).unwrap_or(0);
    if let Some(id) = HotkeyId::from_raw(raw) {
        inner.emit(crate::window::ShellEvent::Hotkey(id));
    }
}

fn slot(id: HotkeyId) -> usize {
    id as usize - 1
}

/// The text Windows shows for the combination, such as `Ctrl+Alt+B`; any part Windows cannot name
/// falls back to `Hotkey::fallback_label`.
#[must_use]
pub fn key_label(k: Hotkey) -> String {
    let fallback = k.fallback_label();
    let mut prefix = String::new();
    let mut out = String::new();
    for (bit, vk, name) in [
        (Mods::CTRL, 0x11, "Ctrl"),
        (Mods::ALT, 0x12, "Alt"),
        (Mods::SHIFT, 0x10, "Shift"),
        (Mods::WIN, 0x5B, "Win"),
    ] {
        if k.mods.bits() & bit.bits() == 0 {
            continue;
        }
        prefix.push_str(name);
        prefix.push('+');
        // The left Windows key is "Left Windows" there; the short name is the better label.
        let text = if bit == Mods::WIN { None } else { key_name(vk) };
        out.push_str(text.as_deref().unwrap_or(name));
        out.push('+');
    }
    let fallback_key = fallback.strip_prefix(&prefix).unwrap_or(&fallback);
    out.push_str(key_name(k.vk).as_deref().unwrap_or(fallback_key));
    out
}

/// Keys whose scan code needs the extended bit for `GetKeyNameTextW`: the arrows, Home, End,
/// Page Up and Down, Insert, Delete and the numpad divide.
fn is_extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2D | 0x2E | 0x6F)
}

fn key_name(vk: u16) -> Option<String> {
    // SAFETY: pure lookup of the scan code for a virtual key.
    let scan = unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC) };
    if scan == 0 {
        return None;
    }
    let extended = if is_extended(vk) { 1 << 24 } else { 0 };
    let lparam = i32::try_from((scan << 16) | extended).ok()?;
    let mut buf = [0u16; 64];
    // SAFETY: writes at most `buf.len()` UTF-16 units into the buffer and returns the count.
    let len = unsafe { GetKeyNameTextW(lparam, &mut buf) };
    let len = usize::try_from(len).ok().filter(|n| *n > 0)?;
    Some(String::from_utf16_lossy(&buf[..len]))
}
