//! The two forms of the seal and where everything sits in them, in DIP. Both live in one window,
//! sized for the full form; the slim one is centred at its top.

use super::{line_px, snap};

/// Where a form puts its parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Form {
    /// Left edge in the window.
    pub left: f32,
    /// Width of the seal.
    pub width: f32,
    /// Height of the seal.
    pub height: f32,
    /// Bottom corner radius.
    pub radius: f32,
    /// Left edge and width of the device label; `None` when the form has none.
    pub label: Option<(f32, f32)>,
    /// Ruler left and right edges.
    pub ruler: (f32, f32),
    /// Left edge and width of the value: at least 48 wide, room for the muted word in Martian
    /// Mono (45.6 measured).
    pub value: (f32, f32),
}

/// The seal over games and everything else.
pub const FULL: Form = Form {
    left: 0.0,
    width: 300.0,
    height: 40.0,
    radius: 16.0,
    label: Some((16.0, 68.0)),
    ruler: (92.0, 228.0),
    value: (236.0, 48.0),
};

/// The seal over a film: a lower, shorter strip with no device label.
pub const SLIM: Form = Form {
    left: 50.0,
    width: 200.0,
    height: 22.0,
    radius: 11.0,
    label: None,
    ruler: (64.0, 178.0),
    value: (186.0, 50.0),
};

impl Form {
    /// The form a frame is drawn in.
    #[must_use]
    pub fn of(slim: bool) -> &'static Self {
        if slim { &SLIM } else { &FULL }
    }

    /// The x of tick `i` (0 to 10) on the ruler.
    #[must_use]
    pub fn tick_x(&self, i: u8) -> f32 {
        self.ruler.0 + (self.ruler.1 - self.ruler.0) * f32::from(i) / 10.0
    }

    /// The right edge of the ruler fill at `level` (0 to 1).
    #[must_use]
    pub fn fill_right(&self, level: f32) -> f32 {
        self.ruler.0 + (self.ruler.1 - self.ruler.0) * level.clamp(0.0, 1.0)
    }

    /// Tick `i` (0 to 10) as `(left, right)`: its centre snapped, every tick the same
    /// [`line_px`] wide, both edges on device pixels.
    #[must_use]
    pub fn tick_span(&self, i: u8, scale: f32) -> (f32, f32) {
        let width = line_px(scale) / scale;
        let left = snap(self.tick_x(i) - width / 2.0, scale);
        (left, left + width)
    }

    /// The track and fill rows as `((top, bottom), (top, bottom))`, centred on the form's
    /// middle: the track is [`line_px`] thick, the fill twice that, edges on device pixels.
    #[must_use]
    pub fn ruler_rows(&self, scale: f32) -> ((f32, f32), (f32, f32)) {
        let mid = self.height / 2.0;
        let row = |px: f32| {
            let thick = px / scale;
            let top = snap(mid - thick / 2.0, scale);
            (top, top + thick)
        };
        (row(line_px(scale)), row(2.0 * line_px(scale)))
    }

    /// The top of a text line of `height` centred in the form.
    #[must_use]
    pub fn centred_top(&self, height: f32) -> f32 {
        (self.height - height) / 2.0
    }
}
