//! Global hotkey registration against real message-only windows. F24 with three modifiers is
//! never pressed by a person, so nothing here can fire a real action.

use plith_core::hotkey::{Hotkey, HotkeyId, Mods};
use plith_shell::hotkeys::{Bound, Hotkeys, key_label};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_MESSAGE, RegisterClassExW,
    WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSEXW,
};
use windows::core::w;

const VK_F24: u16 = 0x87;
const VK_F23: u16 = 0x86;

extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: forwards the arguments of this window procedure unchanged.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// A message-only window on the calling thread, destroyed on drop.
struct TestWindow(HWND);

impl TestWindow {
    fn new() -> Self {
        // SAFETY: plain Win32 calls on this thread with a valid class and no extra memory.
        unsafe {
            let instance = GetModuleHandleW(None).expect("module handle");
            let class = WNDCLASSEXW {
                cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).expect("size"),
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                lpszClassName: w!("PlithHotkeyTest"),
                ..Default::default()
            };
            // A second registration of the same class fails and is fine.
            RegisterClassExW(&raw const class);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("PlithHotkeyTest"),
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance.into()),
                None,
            )
            .expect("message window");
            Self(hwnd)
        }
    }

    fn raw(&self) -> isize {
        self.0.0 as isize
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        // SAFETY: destroys the window this value created on this thread.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// Registrations are system wide and tests run in parallel, so each test owns one F key.
fn combo(vk: u16) -> Hotkey {
    Hotkey::new(Mods::CTRL | Mods::ALT | Mods::SHIFT, vk).expect("valid combination")
}

type Set = [(HotkeyId, Option<Hotkey>); HotkeyId::COUNT];

fn only_summon(key: Option<Hotkey>) -> Set {
    [
        (HotkeyId::Summon, key),
        (HotkeyId::Brighter, None),
        (HotkeyId::Dimmer, None),
        (HotkeyId::Game, None),
    ]
}

#[test]
fn register_then_taken_then_free() {
    let (w1, w2) = (TestWindow::new(), TestWindow::new());
    let mut first = Hotkeys::new(w1.raw());
    let mut second = Hotkeys::new(w2.raw());
    assert_eq!(
        first.apply(only_summon(Some(combo(VK_F24))))[0].1,
        Bound::Ok
    );
    assert_eq!(
        second.apply(only_summon(Some(combo(VK_F24))))[0].1,
        Bound::Taken
    );
    drop(first);
    assert_eq!(second.resume()[0].1, Bound::Ok);
}

#[test]
fn suspend_unregisters() {
    let (w1, w2) = (TestWindow::new(), TestWindow::new());
    let mut first = Hotkeys::new(w1.raw());
    let mut third = Hotkeys::new(w2.raw());
    assert_eq!(
        first.apply(only_summon(Some(combo(VK_F23))))[0].1,
        Bound::Ok
    );
    first.suspend();
    assert_eq!(
        third.apply(only_summon(Some(combo(VK_F23))))[0].1,
        Bound::Ok
    );
}

#[test]
fn none_is_unbound() {
    let w = TestWindow::new();
    let mut keys = Hotkeys::new(w.raw());
    let result = keys.apply(only_summon(None));
    assert!(result.iter().all(|(_, bound)| *bound == Bound::Unbound));
    assert_eq!(result.map(|r| r.0), HotkeyId::ALL);
}

fn set(summon: Option<Hotkey>, brighter: Option<Hotkey>) -> Set {
    [
        (HotkeyId::Summon, summon),
        (HotkeyId::Brighter, brighter),
        (HotkeyId::Dimmer, None),
        (HotkeyId::Game, None),
    ]
}

#[test]
fn a_combination_can_move_between_ids() {
    let w = TestWindow::new();
    let mut keys = Hotkeys::new(w.raw());
    let a = combo(0x85);
    assert_eq!(keys.apply(set(Some(a), None))[0].1, Bound::Ok);
    let moved = keys.apply(set(None, Some(a)));
    assert_eq!(moved[0].1, Bound::Unbound);
    assert_eq!(moved[1].1, Bound::Ok);
}

#[test]
fn two_combinations_can_swap_ids() {
    let w = TestWindow::new();
    let mut keys = Hotkeys::new(w.raw());
    let (a, b) = (combo(0x84), combo(0x83));
    let first = keys.apply(set(Some(a), Some(b)));
    assert_eq!((first[0].1, first[1].1), (Bound::Ok, Bound::Ok));
    let swapped = keys.apply(set(Some(b), Some(a)));
    assert_eq!((swapped[0].1, swapped[1].1), (Bound::Ok, Bound::Ok));
}

#[test]
fn key_label_names_the_parts() {
    let label = key_label(Hotkey::new(Mods::CTRL | Mods::ALT, u16::from(b'B')).expect("valid"));
    assert!(label.ends_with('B'), "{label}");
    assert_eq!(label.matches('+').count(), 2, "{label}");
    let unknown = key_label(Hotkey::new(Mods::WIN, VK_F24).expect("valid"));
    assert!(unknown.starts_with("Win+"), "{unknown}");
}
