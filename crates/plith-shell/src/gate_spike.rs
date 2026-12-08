//! Throwaway spike for the click pass-through gate, removed in Task 3. Started only when the
//! environment variable `PLITH_GATE_SPIKE=1` is set at window creation. A 15 ms shell timer
//! reads the pointer, the left button and Ctrl (both `GetAsyncKeyState` and `GetKeyState`) and
//! the move-size flag, flips the click-through style after a rest inside the island, and logs
//! every change through `ShellEvent::TopGuard` with the prefix `gate-spike:`.

use crate::handles::hwnd_of;
use crate::window::ShellEvent;
use crate::window::mouse::island_point;
use crate::window::state::Inner;
use std::cell::RefCell;
use std::time::Instant;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, VK_CONTROL, VK_LBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GUI_INMOVESIZE, GUITHREADINFO, GetCursorPos, GetGUIThreadInfo, SetTimer,
};

/// Timer id of the spike, owned by the visual window (below the app timer range).
pub(crate) const TIMER_ID: usize = 0x20;

/// Tick period in milliseconds.
const TICK_MS: u32 = 15;

/// How long the pointer rests inside before the island takes input.
const REST_MS: u128 = 300;

/// A tick gap above this is logged.
const GAP_LOG_MS: u128 = 25;

/// Everything one tick reads.
// Allowed: a throwaway record of independent readings; enums would only add noise.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Reading {
    inside: bool,
    left_async: bool,
    left_state: bool,
    ctrl_async: bool,
    ctrl_state: bool,
    move_size: bool,
}

struct State {
    last: Option<Reading>,
    last_tick: Option<Instant>,
    arrived: Option<Instant>,
    through: bool,
    took_input: bool,
    flips: u32,
    flip_total_us: u128,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State {
        last: None,
        last_tick: None,
        arrived: None,
        through: true,
        took_input: false,
        flips: 0,
        flip_total_us: 0,
    }) };
}

/// Starts the spike when `PLITH_GATE_SPIKE=1`; does nothing otherwise.
pub(crate) fn start(inner: &Inner) {
    if std::env::var("PLITH_GATE_SPIKE").as_deref() != Ok("1") {
        return;
    }
    crate::away::set_click_through(inner, true);
    // SAFETY: the visual window belongs to this thread; no callback, so ticks are WM_TIMER.
    let _ = unsafe { SetTimer(Some(hwnd_of(inner.visual.get())), TIMER_ID, TICK_MS, None) };
    log(inner, "start timer=15ms rest=300ms click-through=on");
}

fn log(inner: &Inner, text: &str) {
    inner.emit(ShellEvent::TopGuard(format!("gate-spike: {text}")));
}

/// Whether the high bit of an async key state is set.
fn async_down(vk: i32) -> bool {
    // SAFETY: plain state read with a virtual key code.
    let state = unsafe { GetAsyncKeyState(vk) };
    state < 0
}

/// Whether the high bit of the thread key state is set.
fn state_down(vk: i32) -> bool {
    // SAFETY: plain state read with a virtual key code.
    let state = unsafe { GetKeyState(vk) };
    state < 0
}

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

/// Whether the cursor is inside the drawn island shape.
fn cursor_inside(inner: &Inner) -> bool {
    let mut point = POINT::default();
    // SAFETY: `point` is a writable POINT; a failure leaves it at the origin.
    if unsafe { GetCursorPos(&raw mut point) }.is_err() {
        return false;
    }
    // SAFETY: the visual window belongs to this thread and `point` is writable.
    if !unsafe { ScreenToClient(hwnd_of(inner.visual.get()), &raw mut point) }.as_bool() {
        return false;
    }
    let Some(frame) = inner.shapes.latest() else {
        return false;
    };
    island_point(
        &inner.layout(),
        frame.shape,
        (f64::from(point.x), f64::from(point.y)),
    )
    .is_some()
}

fn read(inner: &Inner) -> Reading {
    let lbutton = i32::from(VK_LBUTTON.0);
    let control = i32::from(VK_CONTROL.0);
    Reading {
        inside: cursor_inside(inner),
        left_async: async_down(lbutton),
        left_state: state_down(lbutton),
        ctrl_async: async_down(control),
        ctrl_state: state_down(control),
        move_size: in_move_size(),
    }
}

fn flip(inner: &Inner, st: &mut State, through: bool) {
    let started = Instant::now();
    crate::away::set_click_through(inner, through);
    let micros = started.elapsed().as_micros();
    st.through = through;
    st.flips += 1;
    st.flip_total_us += micros;
    let mean = st.flip_total_us / u128::from(st.flips);
    log(
        inner,
        &format!(
            "flip through={} cost_us={micros} n={} mean_us={mean}",
            if through { "on" } else { "off" },
            st.flips
        ),
    );
}

fn log_changes(inner: &Inner, prev: Option<Reading>, now: Reading) {
    let Some(prev) = prev else {
        log(inner, &format!("initial {}", describe(now)));
        return;
    };
    if prev.inside != now.inside {
        log(inner, &format!("inside={}", u8::from(now.inside)));
    }
    if (prev.left_async, prev.left_state) != (now.left_async, now.left_state) {
        log(
            inner,
            &format!(
                "left async={} state={}",
                u8::from(now.left_async),
                u8::from(now.left_state)
            ),
        );
    }
    if (prev.ctrl_async, prev.ctrl_state) != (now.ctrl_async, now.ctrl_state) {
        log(
            inner,
            &format!(
                "ctrl async={} state={}",
                u8::from(now.ctrl_async),
                u8::from(now.ctrl_state)
            ),
        );
    }
    if prev.move_size != now.move_size {
        log(inner, &format!("move_size={}", u8::from(now.move_size)));
    }
}

fn describe(r: Reading) -> String {
    format!(
        "inside={} left async={} state={} ctrl async={} state={} move_size={}",
        u8::from(r.inside),
        u8::from(r.left_async),
        u8::from(r.left_state),
        u8::from(r.ctrl_async),
        u8::from(r.ctrl_state),
        u8::from(r.move_size)
    )
}

/// One tick of the spike.
pub(crate) fn on_tick(inner: &Inner) {
    let now = read(inner);
    let at = Instant::now();
    STATE.with(|cell| {
        let Ok(mut st) = cell.try_borrow_mut() else {
            return;
        };
        if let Some(last) = st.last_tick {
            let gap = at.duration_since(last).as_millis();
            if gap > GAP_LOG_MS {
                log(inner, &format!("tick_gap_ms={gap}"));
            }
        }
        st.last_tick = Some(at);
        log_changes(inner, st.last, now);
        let was_inside = st.last.is_some_and(|r| r.inside);
        st.last = Some(now);
        step(inner, &mut st, now, was_inside, at);
    });
}

fn step(inner: &Inner, st: &mut State, now: Reading, was_inside: bool, at: Instant) {
    if now.inside && !was_inside {
        st.arrived = Some(at);
        st.took_input = false;
    }
    if !now.inside {
        st.arrived = None;
        if !st.through {
            flip(inner, st, true);
        }
        return;
    }
    let since = st.arrived.map_or(0, |a| at.duration_since(a).as_millis());
    let pressed = now.left_async || now.left_state;
    if pressed {
        // A held button never rests. Outside a move-size loop the window takes input at once
        // so a file drag finds the drop target; a dragged window passes.
        if st.through && !now.move_size {
            flip(inner, st, false);
        }
        if !st.took_input {
            st.took_input = true;
            log(
                inner,
                &format!(
                    "pressed inside arrival_ms={since} move_size={} through={}",
                    u8::from(now.move_size),
                    u8::from(st.through)
                ),
            );
        }
        // The rest starts fresh at the release.
        st.arrived = Some(at);
        return;
    }
    if st.through && since >= REST_MS {
        flip(inner, st, false);
        log(inner, &format!("ready arrival_to_ready_ms={since}"));
    }
}
