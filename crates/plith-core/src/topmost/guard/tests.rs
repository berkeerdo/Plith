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

#[test]
fn a_bar_over_the_island_intersects() {
    let island = rect(1000, 0, 300, 40);
    assert!(intersects(island, rect(0, 0, 2560, 28)));
}

#[test]
fn windows_that_only_touch_or_sit_apart_do_not_intersect() {
    let island = rect(1000, 0, 300, 40);
    assert!(!intersects(island, rect(0, 40, 2560, 28)));
    assert!(!intersects(island, rect(1300, 0, 100, 40)));
    assert!(!intersects(island, rect(0, 0, 1000, 40)));
    assert!(!intersects(island, rect(1000, 0, 0, 40)));
}

#[test]
fn menus_and_tooltips_are_never_fought() {
    assert!(is_transient_class("#32768"));
    assert!(is_transient_class("tooltips_class32"));
    assert!(!is_transient_class("MuelleMenuBar"));
    assert!(!is_transient_class("Shell_TrayWnd"));
}

#[test]
fn the_first_cover_raises_and_logs() {
    let mut guard = TopGuard::default();
    assert_eq!(guard.on_covered(0), GuardAction::Raise { log: true });
}

#[test]
fn raises_log_at_most_once_a_minute() {
    let mut guard = TopGuard::default();
    assert_eq!(guard.on_covered(0), GuardAction::Raise { log: true });
    assert_eq!(guard.on_covered(5_000), GuardAction::Raise { log: false });
    assert_eq!(guard.on_covered(59_999), GuardAction::Raise { log: false });
    assert_eq!(guard.on_covered(60_000), GuardAction::Raise { log: true });
}

#[test]
fn the_ninth_raise_in_ten_seconds_backs_off_once() {
    let mut guard = TopGuard::default();
    for i in 0..8 {
        assert!(matches!(
            guard.on_covered(i * 1_000),
            GuardAction::Raise { .. }
        ));
    }
    assert_eq!(guard.on_covered(8_000), GuardAction::BackOff);
    assert!(guard.backing_off(8_001));
    // While backing off nothing is asked for and nothing is logged again.
    assert_eq!(guard.on_covered(9_000), GuardAction::Idle);
    assert_eq!(guard.on_covered(37_999), GuardAction::Idle);
}

#[test]
fn the_guard_resumes_after_thirty_seconds_with_a_clean_count() {
    let mut guard = TopGuard::default();
    for i in 0..8 {
        guard.on_covered(i * 1_000);
    }
    assert_eq!(guard.on_covered(8_000), GuardAction::BackOff);
    assert!(!guard.backing_off(38_000));
    assert!(matches!(
        guard.on_covered(38_000),
        GuardAction::Raise { .. }
    ));
}

#[test]
fn slow_raises_never_brake() {
    let mut guard = TopGuard::default();
    for i in 0..40 {
        assert!(matches!(
            guard.on_covered(i * 2_000),
            GuardAction::Raise { .. }
        ));
    }
}

#[test]
fn log_lines_name_the_window() {
    assert_eq!(
        raised_line("MuelleMenuBar"),
        "topmost: raised over MuelleMenuBar"
    );
    assert_eq!(
        fight_line("MuelleMenuBar", "muelle.exe"),
        "topmost: fight with MuelleMenuBar (muelle.exe), backing off 30 s"
    );
}

#[test]
#[allow(clippy::cast_possible_truncation)]
fn the_island_rect_is_the_drawn_shape_in_screen_pixels() {
    use crate::shapes::REST;
    let monitor = rect(0, 0, 2560, 1440);
    let layout = SurfaceLayout::new(monitor, 1.0);
    let r = island_rect(&layout, REST);
    assert_eq!(r.y, 0);
    assert_eq!(r.width, REST.width.ceil() as i32);
    assert_eq!(r.height, REST.height.ceil() as i32);
    assert_eq!(r.x + r.width / 2, 1280);
    // The strip is far smaller than the surface, so a window beside it is not a cover.
    assert!(r.width < layout.surface.width);
    assert!(!intersects(r, rect(0, 0, 100, 28)));
    assert!(intersects(r, rect(0, 0, 2560, 28)));
}
