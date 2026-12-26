use super::*;
use plith_core::layout::SurfaceLayout;

#[test]
fn top_centre_scales_and_centres_on_the_monitor_top() {
    let monitor = RectPx {
        x: -2560,
        y: 0,
        width: 2560,
        height: 1440,
    };
    let rect = top_centre(monitor, 1.5, 360.0, 96.0);
    assert_eq!(
        rect,
        RectPx {
            x: -2560 + (2560 - 540) / 2,
            y: 0,
            width: 540,
            height: 144,
        }
    );
}

#[test]
fn top_centre_width_is_even() {
    let monitor = RectPx {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    let rect = top_centre(monitor, 1.0, 321.0, 40.0);
    assert_eq!(rect.width, 322);
    assert_eq!(rect.x + rect.width / 2, 960);
}

#[test]
fn helper_centre_is_the_island_centre() {
    let monitor = RectPx {
        x: -2561,
        y: 0,
        width: 2561,
        height: 1440,
    };
    for scale in [1.25, 1.75] {
        let helper = top_centre(monitor, scale, 320.0, 40.0);
        let island = SurfaceLayout::new(monitor, scale).surface;
        assert_eq!(helper.width % 2, 0, "{scale}");
        assert_eq!(
            helper.x + helper.width / 2,
            island.x + island.width / 2,
            "{scale}"
        );
    }
}

#[test]
fn creation_words_match_the_command_line() {
    assert_eq!(Creation::InBand.as_str(), "inband");
    assert_eq!(Creation::SetBand.as_str(), "setband");
    assert_eq!(Creation::Plain.as_str(), "plain");
}
