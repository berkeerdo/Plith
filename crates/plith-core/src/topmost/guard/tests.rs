use super::*;
use crate::layout::SurfaceLayout;

fn rect(x: i32, y: i32, width: i32, height: i32) -> RectPx {
    RectPx {
        x,
        y,
        width,
        height,
    }
}

const ISLAND: RectPx = RectPx {
    x: 1000,
    y: 0,
    width: 300,
    height: 40,
};

/// An unowned, opaque window of class `class` at `rect`.
fn window(class: &str, rect: RectPx) -> Candidate<'_> {
    Candidate {
        rect,
        class,
        owned: false,
        click_through: false,
    }
}

#[test]
fn a_bar_over_the_island_intersects() {
    assert!(intersects(ISLAND, rect(0, 0, 2560, 28)));
}

#[test]
fn windows_that_only_touch_or_sit_apart_do_not_intersect() {
    assert!(!intersects(ISLAND, rect(0, 40, 2560, 28)));
    assert!(!intersects(ISLAND, rect(1300, 0, 100, 40)));
    assert!(!intersects(ISLAND, rect(0, 0, 1000, 40)));
    assert!(!intersects(ISLAND, rect(1000, 0, 0, 40)));
}

#[test]
fn menus_and_tooltips_are_never_fought() {
    assert!(is_transient_class("#32768"));
    assert!(is_transient_class("tooltips_class32"));
    assert!(!is_transient_class("MuelleMenuBar"));
    assert!(!is_transient_class("Shell_TrayWnd"));
}

#[test]
fn a_menu_bar_at_the_monitor_top_is_a_cover() {
    let bar = window("MuelleMenuBar", rect(0, 0, 2560, 28));
    assert!(is_cover(&bar, ISLAND, 0));
}

#[test]
fn a_bar_poking_above_the_monitor_top_is_a_cover() {
    let bar = window("Bar", rect(0, -4, 2560, 32));
    assert!(is_cover(&bar, ISLAND, 0));
}

#[test]
fn a_bar_on_a_monitor_with_an_offset_top_counts_against_that_top() {
    let island = rect(1000, -1080, 300, 40);
    assert!(is_cover(
        &window("Bar", rect(0, -1080, 2560, 28)),
        island,
        -1080
    ));
    assert!(!is_cover(
        &window("Bar", rect(0, -1040, 2560, 28)),
        island,
        -1080
    ));
}

#[test]
fn a_dropdown_below_the_top_edge_is_not_a_cover() {
    let dropdown = window("Dropdown", rect(900, 40, 400, 300));
    assert!(!is_cover(&dropdown, rect(1000, 0, 300, 400), 0));
    let low = window("Snap", rect(1000, 8, 300, 60));
    assert!(!is_cover(&low, ISLAND, 0));
}

#[test]
fn an_owned_popup_is_not_a_cover() {
    let mut popup = window("Popup", rect(0, 0, 2560, 28));
    popup.owned = true;
    assert!(!is_cover(&popup, ISLAND, 0));
}

#[test]
fn a_click_through_window_is_not_a_cover() {
    let mut overlay = window("SysDragImage", rect(0, 0, 2560, 28));
    overlay.click_through = true;
    assert!(!is_cover(&overlay, ISLAND, 0));
}

#[test]
fn menus_and_tooltips_are_not_covers_even_at_the_top() {
    assert!(!is_cover(
        &window("#32768", rect(0, 0, 2560, 28)),
        ISLAND,
        0
    ));
    assert!(!is_cover(
        &window("tooltips_class32", rect(1000, 0, 100, 20)),
        ISLAND,
        0
    ));
}

#[test]
fn a_bar_beside_the_island_is_not_a_cover() {
    assert!(!is_cover(&window("Bar", rect(0, 0, 900, 28)), ISLAND, 0));
}

#[test]
fn the_first_cover_raises_and_logs() {
    let mut guard = TopGuard::default();
    assert_eq!(guard.on_covered(0, 1), GuardAction::Raise { log: true });
}

#[test]
fn raises_log_at_most_once_a_minute() {
    let mut guard = TopGuard::default();
    assert_eq!(guard.on_covered(0, 1), GuardAction::Raise { log: true });
    assert_eq!(
        guard.on_covered(5_000, 1),
        GuardAction::Raise { log: false }
    );
    assert_eq!(
        guard.on_covered(59_999, 1),
        GuardAction::Raise { log: false }
    );
    assert_eq!(
        guard.on_covered(60_000, 1),
        GuardAction::Raise { log: true }
    );
}

/// Eight raises one second apart from `start`, then the ninth cover; returns its action.
fn fight(guard: &mut TopGuard, start: u64, id: isize) -> GuardAction {
    for i in 0..8 {
        assert!(matches!(
            guard.on_covered(start + i * 100, id),
            GuardAction::Raise { .. }
        ));
    }
    guard.on_covered(start + 800, id)
}

#[test]
fn the_ninth_raise_in_ten_seconds_backs_off_once() {
    let mut guard = TopGuard::default();
    assert_eq!(
        fight(&mut guard, 0, 1),
        GuardAction::BackOff {
            ms: BACKOFF_MS,
            log: true
        }
    );
    assert!(guard.backing_off(801));
    // While backing off nothing is asked for and nothing is logged again.
    assert_eq!(guard.on_covered(9_000, 1), GuardAction::Idle);
    assert_eq!(guard.on_covered(800 + BACKOFF_MS - 1, 1), GuardAction::Idle);
}

#[test]
fn the_guard_resumes_after_the_back_off_with_a_clean_count() {
    let mut guard = TopGuard::default();
    fight(&mut guard, 0, 1);
    let end = 800 + BACKOFF_MS;
    assert!(!guard.backing_off(end));
    assert!(matches!(
        guard.on_covered(end, 1),
        GuardAction::Raise { .. }
    ));
}

#[test]
fn slow_raises_never_brake() {
    let mut guard = TopGuard::default();
    for i in 0..40 {
        assert!(matches!(
            guard.on_covered(i * 2_000, 1),
            GuardAction::Raise { .. }
        ));
    }
}

#[test]
fn the_same_window_doubles_the_back_off_up_to_five_minutes() {
    let mut guard = TopGuard::default();
    let mut now = 0;
    let mut seen = Vec::new();
    for _ in 0..8 {
        match fight(&mut guard, now, 7) {
            GuardAction::BackOff { ms, log } => {
                seen.push((ms, log));
                now += 800 + ms;
            }
            other => panic!("expected a back-off, got {other:?}"),
        }
    }
    let ms: Vec<u64> = seen.iter().map(|s| s.0).collect();
    assert_eq!(
        ms,
        [
            30_000, 60_000, 120_000, 240_000, 300_000, 300_000, 300_000, 300_000
        ]
    );
    // Logged once per level; the capped repeats stay quiet.
    let logged: Vec<bool> = seen.iter().map(|s| s.1).collect();
    assert_eq!(logged, [true, true, true, true, true, false, false, false]);
}

#[test]
fn a_different_window_starts_again_at_the_first_level_and_logs() {
    let mut guard = TopGuard::default();
    let GuardAction::BackOff { ms, .. } = fight(&mut guard, 0, 7) else {
        panic!("first fight");
    };
    let now = 800 + ms;
    let GuardAction::BackOff { ms: second, .. } = fight(&mut guard, now, 7) else {
        panic!("second fight");
    };
    assert_eq!(second, 2 * BACKOFF_MS);
    let now = now + 800 + second;
    assert_eq!(
        fight(&mut guard, now, 8),
        GuardAction::BackOff {
            ms: BACKOFF_MS,
            log: true
        }
    );
}

#[test]
fn no_cover_resets_the_escalation() {
    let mut guard = TopGuard::default();
    let GuardAction::BackOff { ms, .. } = fight(&mut guard, 0, 7) else {
        panic!("first fight");
    };
    guard.on_clear();
    let now = 800 + ms;
    assert_eq!(
        fight(&mut guard, now, 7),
        GuardAction::BackOff {
            ms: BACKOFF_MS,
            log: true
        }
    );
}

#[test]
fn the_timer_runs_only_while_the_island_is_shown_and_the_session_is_live() {
    assert!(timer_wanted(true, false, false));
    assert!(!timer_wanted(false, false, false));
    assert!(!timer_wanted(true, true, false));
    assert!(!timer_wanted(true, false, true));
}

#[test]
fn the_island_rect_is_the_drawn_shape_in_screen_pixels() {
    use crate::shapes::REST;
    let monitor = rect(0, 0, 2560, 1440);
    let layout = SurfaceLayout::new(monitor, 1.0);
    let r = island_rect(&layout, REST);
    assert_eq!(r.y, 0);
    assert_eq!(r.width, px(REST.width));
    assert_eq!(r.height, px(REST.height));
    assert_eq!(r.x + r.width / 2, 1280);
    // The strip is far smaller than the surface, so a window beside it is not a cover.
    assert!(r.width < layout.surface.width);
    assert!(!intersects(r, rect(0, 0, 100, 28)));
    assert!(intersects(r, rect(0, 0, 2560, 28)));
}

#[allow(clippy::cast_possible_truncation)]
fn px(v: f64) -> i32 {
    v.ceil() as i32
}

#[test]
fn log_lines_name_the_window_and_the_back_off() {
    assert_eq!(
        raised_line("MuelleMenuBar"),
        "topmost: raised over MuelleMenuBar"
    );
    assert_eq!(
        fight_line("MuelleMenuBar", "muelle.exe", BACKOFF_MS),
        "topmost: fight with MuelleMenuBar (muelle.exe), backing off 30 s"
    );
    assert_eq!(
        fight_line("Bar", "bar.exe", 120_000),
        "topmost: fight with Bar (bar.exe), backing off 120 s"
    );
}
