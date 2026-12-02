//! The keep-on-top guard, Win32 half: a repeating timer on the notch window looks at the windows
//! above the island and raises it when a top bar covers the drawn island. The decisions (which
//! windows count, the fight brake and its escalation, the log throttle, when the timer runs)
//! live in `plith_core::topmost::guard`. A topmost bar can re-assert itself without any
//! foreground change or `WinEvent`, so the only way to see it is to look.

use super::raise;
use crate::foreground::{class_of, exe_name};
use crate::handles::hwnd_of;
use crate::window::ShellEvent;
use crate::window::state::Inner;
use plith_core::layout::RectPx;
use plith_core::shapes::REST;
use plith_core::topmost::guard::{
    Candidate, GuardAction, TICK_MS, fight_line, is_cover, island_rect, raised_line, timer_wanted,
};
use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GW_HWNDPREV, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, KillTimer, SetTimer, WS_EX_TRANSPARENT,
};

/// Timer id of the guard, owned by the visual window.
pub(crate) const TIMER_ID: usize = 3;

/// How many windows above us to look through per tick. Only topmost windows sit above a topmost
/// window, and a desktop has a handful of them (bars, overlays, helper windows), so 64 is far
/// more than needed; a cover below 64 other topmost windows would go unseen.
const WALK_DEPTH: usize = 64;

/// The exe name of the OSD helper, which sits in the same band and is never fought.
const OSD_EXE: &str = "plith-osd.exe";

/// A window above the island that covers it.
struct Cover {
    id: isize,
    class: String,
    pid: u32,
}

/// Starts or stops the guard's timer so that it runs exactly while the island is shown and the
/// session is live. Call after every change of `away` or `suppression`, and at build.
pub(crate) fn sync(inner: &Inner) {
    let s = inner.suppression.get();
    let want = timer_wanted(inner.away.get().raises(), s.locked, s.display_off);
    if want == inner.guard_timer.get() {
        return;
    }
    inner.guard_timer.set(want);
    let hwnd = hwnd_of(inner.visual.get());
    if want {
        // SAFETY: the visual window belongs to this thread; no callback, so ticks are WM_TIMER.
        let _ = unsafe { SetTimer(Some(hwnd), TIMER_ID, TICK_MS, None) };
    } else {
        // SAFETY: the visual window belongs to this thread; failing because no timer runs is fine.
        let _ = unsafe { KillTimer(Some(hwnd), TIMER_ID) };
    }
}

/// Stops the guard's timer for good (shutdown).
pub(crate) fn stop(inner: &Inner) {
    inner.guard_timer.set(false);
    // SAFETY: the visual window belongs to this thread; failing because no timer runs is fine.
    let _ = unsafe { KillTimer(Some(hwnd_of(inner.visual.get())), TIMER_ID) };
}

/// One tick: look, and raise when a bar covers the island.
pub(crate) fn on_tick(inner: &Inner) {
    let s = inner.suppression.get();
    if !timer_wanted(inner.away.get().raises(), s.locked, s.display_off) {
        return;
    }
    let now_ms = u64::try_from(inner.origin.elapsed().as_millis()).unwrap_or(u64::MAX);
    if inner.guard.borrow().backing_off(now_ms) {
        return;
    }
    let layout = inner.layout();
    let shape = inner.applied.get().unwrap_or(REST);
    let island = island_rect(&layout, shape);
    let Some(cover) = find_cover(inner, island, layout.surface.y) else {
        inner.guard.borrow_mut().on_clear();
        return;
    };
    let action = inner.guard.borrow_mut().on_covered(now_ms, cover.id);
    match action {
        GuardAction::Raise { log } => {
            raise(inner);
            if log {
                inner.emit(ShellEvent::TopGuard(raised_line(&cover.class)));
            }
        }
        GuardAction::BackOff { ms, log } => {
            if log {
                let exe = exe_name(cover.pid).unwrap_or_else(|| String::from("?"));
                inner.emit(ShellEvent::TopGuard(fight_line(&cover.class, &exe, ms)));
            }
        }
        GuardAction::Idle => {}
    }
}

/// The nearest window above ours that counts as a cover (see `is_cover`), is not ours or the
/// OSD's and has a readable process.
fn find_cover(inner: &Inner, island: RectPx, monitor_top: i32) -> Option<Cover> {
    // SAFETY: no arguments.
    let own_pid = unsafe { GetCurrentProcessId() };
    let mut walker = hwnd_of(inner.visual.get());
    for _ in 0..WALK_DEPTH {
        // SAFETY: GetWindow reads no memory of ours and accepts any handle value; a stale one fails.
        let above = match unsafe { GetWindow(walker, GW_HWNDPREV) } {
            Ok(above) if !above.0.is_null() => above,
            _ => return None,
        };
        walker = above;
        if !is_candidate(above) {
            continue;
        }
        let Some(rect) = frame_of(above) else {
            continue;
        };
        let class = class_of(above);
        let candidate = Candidate {
            rect,
            class: &class,
            owned: is_owned(above),
            click_through: is_click_through(above),
        };
        if !is_cover(&candidate, island, monitor_top) {
            continue;
        }
        let pid = pid_of(above);
        if pid == 0
            || pid == own_pid
            || exe_name(pid).is_some_and(|e| e.eq_ignore_ascii_case(OSD_EXE))
        {
            continue;
        }
        return Some(Cover {
            id: above.0 as isize,
            class,
            pid,
        });
    }
    None
}

/// Whether `hwnd` has an owner window.
fn is_owned(hwnd: HWND) -> bool {
    // SAFETY: GetWindow reads no memory of ours and accepts any handle value; a stale one fails.
    unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok_and(|owner| !owner.0.is_null())
}

/// Whether `hwnd` lets mouse input through (`WS_EX_TRANSPARENT`).
fn is_click_through(hwnd: HWND) -> bool {
    // SAFETY: GetWindowLongPtrW reads no memory of ours and accepts any handle value.
    let ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    ex & isize::try_from(WS_EX_TRANSPARENT.0).unwrap_or(0) != 0
}

/// Visible, not minimized and not cloaked (a window on another virtual desktop is cloaked).
fn is_candidate(hwnd: HWND) -> bool {
    // SAFETY: both calls read no memory of ours and accept any handle value.
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { IsIconic(hwnd) }.as_bool() {
        return false;
    }
    let mut cloaked = 0_u32;
    // SAFETY: `cloaked` is a writable u32 of the size passed; a failure leaves it 0.
    let _ = unsafe {
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast::<c_void>(), 4)
    };
    cloaked == 0
}

/// The visible bounds of `hwnd` in physical pixels.
fn frame_of(hwnd: HWND) -> Option<RectPx> {
    let mut rect = RECT::default();
    // SAFETY: `rect` is a writable RECT of the size passed.
    let framed = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut rect).cast::<c_void>(),
            u32::try_from(size_of::<RECT>()).unwrap_or(16),
        )
    };
    // SAFETY: `rect` is a writable RECT for the call.
    if framed.is_err() && unsafe { GetWindowRect(hwnd, &raw mut rect) }.is_err() {
        return None;
    }
    Some(RectPx {
        x: rect.left,
        y: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
    })
}

fn pid_of(hwnd: HWND) -> u32 {
    let mut pid = 0_u32;
    // SAFETY: `pid` is writable; a stale handle only leaves it 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    pid
}
