//! The pointer sampler. A click-through window gets no mouse messages, so a shell timer reads
//! the pointer, the left button, Ctrl and the move-size flag, and reports each reading to the app
//! as `ShellEvent::Pointer`. The decisions live in `plith_core::gate`. The timer runs only while
//! the app asks for it (`AwayHandle::set_sampling`): slowly while the pointer is far from the
//! window, fast once it is near, so the idle cost stays small and a pointer arriving on the island
//! is seen within a few milliseconds.

use crate::handles::hwnd_of;
use crate::window::ShellEvent;
use crate::window::mouse::island_point;
use crate::window::state::Inner;
use plith_core::gate::Sample;
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GUI_INMOVESIZE, GUITHREADINFO, GetCursorPos, GetGUIThreadInfo, GetSystemMetrics, GetWindowRect,
    KillTimer, SM_SWAPBUTTON, SetTimer,
};

/// Timer id of the sampler, owned by the visual window (below the app timer range).
pub(crate) const TIMER_ID: usize = 0x20;

/// Period while the pointer is far from the window, in milliseconds.
pub(crate) const SLOW_MS: u32 = 100;

/// Period while the pointer is near the window, in milliseconds.
pub(crate) const FAST_MS: u32 = 10;

/// How far outside the window rectangle the pointer still counts as near, in pixels.
const NEAR_PX: i32 = 40;

/// The timer period for a pointer that is `near` the window or not.
pub(crate) fn rate(near: bool) -> u32 {
    if near { FAST_MS } else { SLOW_MS }
}

/// Whether `next` goes to the app. A sample inside the island always does, because the gate needs
/// time to pass while the pointer rests; any other sample only when it differs from the last one.
pub(crate) fn should_emit(last: Option<Sample>, next: Sample) -> bool {
    next.at.is_some() || last != Some(next)
}

/// Whether `point` lies in `window` (`left, top, right, bottom`) grown by [`NEAR_PX`].
pub(crate) fn is_near(point: (i32, i32), window: (i32, i32, i32, i32)) -> bool {
    let (left, top, right, bottom) = window;
    point.0 >= left - NEAR_PX
        && point.0 <= right + NEAR_PX
        && point.1 >= top - NEAR_PX
        && point.1 <= bottom + NEAR_PX
}

/// Starts the timer at the slow period, or stops it and forgets the last sample.
/// Returns `false` when the timer could not start; `sample_ms` then stays 0 so a later call retries.
pub(crate) fn set_sampling(inner: &Inner, on: bool) -> bool {
    let hwnd = hwnd_of(inner.visual.get());
    if on {
        if inner.sample_ms.get() != 0 {
            // Already sampling: keep the period and the last sample.
            return true;
        }
        inner.last_sample.set(None);
        // SAFETY: the visual window belongs to this thread; no callback, so ticks are WM_TIMER.
        if unsafe { SetTimer(Some(hwnd), TIMER_ID, SLOW_MS, None) } == 0 {
            return false;
        }
        inner.sample_ms.set(SLOW_MS);
    } else {
        inner.last_sample.set(None);
        inner.sample_ms.set(0);
        // SAFETY: the visual window belongs to this thread; failing because no timer runs is fine.
        let _ = unsafe { KillTimer(Some(hwnd), TIMER_ID) };
    }
    true
}

/// The virtual key of the logical left button: the physical right one when the buttons are swapped.
/// `GetAsyncKeyState` reports physical buttons, so the swap is applied here.
pub(crate) fn left_button_key(swapped: bool) -> u16 {
    if swapped { VK_RBUTTON.0 } else { VK_LBUTTON.0 }
}

/// Whether the high bit of an async key state is set.
fn key_down(vk: u16) -> bool {
    // SAFETY: plain state read with a virtual key code.
    unsafe { GetAsyncKeyState(i32::from(vk)) < 0 }
}

/// Whether the logical left button is down, honouring swapped buttons.
fn left_down() -> bool {
    // SAFETY: plain system metric read.
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    key_down(left_button_key(swapped))
}

/// Whether some window is being moved or resized on the desktop.
fn in_move_size() -> bool {
    let mut info = GUITHREADINFO {
        cbSize: u32::try_from(size_of::<GUITHREADINFO>()).unwrap_or(0),
        ..GUITHREADINFO::default()
    };
    // SAFETY: `info` is a writable GUITHREADINFO with `cbSize` set; thread id 0 asks for the
    // foreground thread. A failure leaves the flags empty.
    let _ = unsafe { GetGUIThreadInfo(0, &raw mut info) };
    info.flags.contains(GUI_INMOVESIZE)
}

/// The island DIP under the pointer (`None` outside the drawn shape) and whether the pointer is
/// near the window.
fn read_pointer(inner: &Inner) -> (Option<(f64, f64)>, bool) {
    let hwnd = hwnd_of(inner.visual.get());
    let mut point = POINT::default();
    // SAFETY: `point` is a writable POINT.
    if unsafe { GetCursorPos(&raw mut point) }.is_err() {
        return (None, false);
    }
    let mut rect = RECT::default();
    // SAFETY: `rect` is a writable RECT. A failure means the window rectangle is unknown, so the
    // pointer is not near.
    let near = unsafe { GetWindowRect(hwnd, &raw mut rect) }.is_ok()
        && is_near(
            (point.x, point.y),
            (rect.left, rect.top, rect.right, rect.bottom),
        );
    // SAFETY: the visual window belongs to this thread and `point` is writable.
    if !unsafe { ScreenToClient(hwnd, &raw mut point) }.as_bool() {
        return (None, near);
    }
    let at = inner.shapes.latest().and_then(|frame| {
        island_point(
            &inner.layout(),
            frame.shape,
            (f64::from(point.x), f64::from(point.y)),
        )
    });
    (at, near)
}

/// One tick: read, adapt the period, and report the sample when it matters.
pub(crate) fn on_tick(inner: &Inner) {
    if inner.sample_ms.get() == 0 {
        return;
    }
    let (at, near) = read_pointer(inner);
    let sample = Sample {
        at,
        left: left_down(),
        ctrl: key_down(VK_CONTROL.0),
        move_size: in_move_size(),
    };
    let period = rate(near);
    if period != inner.sample_ms.get() {
        inner.sample_ms.set(period);
        // SAFETY: the visual window belongs to this thread; SetTimer on a live id restarts it.
        let _ = unsafe { SetTimer(Some(hwnd_of(inner.visual.get())), TIMER_ID, period, None) };
    }
    let last = inner.last_sample.get();
    inner.last_sample.set(Some(sample));
    if should_emit(last, sample) {
        inner.emit(ShellEvent::Pointer(sample));
    }
}

#[cfg(test)]
mod tests;
