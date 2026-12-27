//! The whole window's opacity, animated by the compositor: one animation is handed over per
//! fade and no frame is drawn for it.

use plith_core::scene::{FADE_IN_MS, FADE_OUT_MS, Fade};
use windows::Win32::Graphics::DirectComposition::{
    IDCompositionDevice, IDCompositionEffectGroup, IDCompositionVisual,
};
use windows::core::Result;

/// One fade: from an opacity to another over a time, easing out (fast, then settling).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Curve {
    from: f64,
    to: f64,
    secs: f64,
}

impl Curve {
    /// Opaque, at rest.
    const REST: Self = Self {
        from: 1.0,
        to: 1.0,
        secs: 0.0,
    };

    /// The opacity `t` seconds in.
    fn at(&self, t: f64) -> f64 {
        if t >= self.secs {
            return self.to;
        }
        let x = t.max(0.0) / self.secs;
        self.from + (self.to - self.from) * (2.0 * x - x * x)
    }

    /// The constant, linear and quadratic coefficients of the curve in seconds.
    fn coefficients(&self) -> (f64, f64, f64) {
        let change = self.to - self.from;
        (
            self.from,
            2.0 * change / self.secs,
            -change / (self.secs * self.secs),
        )
    }
}

/// Which way the window faded last and since when.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FadeState {
    way: Fade,
    curve: Curve,
    since: f64,
}

impl Default for FadeState {
    fn default() -> Self {
        Self {
            way: Fade::None,
            curve: Curve::REST,
            since: 0.0,
        }
    }
}

impl FadeState {
    /// Turns to `way` at `now` (seconds): the curve to run. A fade in starts transparent from
    /// rest; a turnaround starts at the opacity on screen.
    pub(crate) fn turn(&mut self, way: Fade, now: f64) -> Curve {
        let shown = self.curve.at(now - self.since);
        let run = |from, to, ms: u32| Curve {
            from,
            to,
            secs: f64::from(ms) / 1000.0,
        };
        self.curve = match way {
            Fade::None => Curve::REST,
            Fade::In if self.way == Fade::Out => run(shown, 1.0, FADE_IN_MS),
            Fade::In => run(0.0, 1.0, FADE_IN_MS),
            Fade::Out => run(shown, 0.0, FADE_OUT_MS),
        };
        self.way = way;
        self.since = now;
        self.curve
    }
}

/// Hands `curve` to the compositor as the opacity of `visual` and commits it. `group` is made on
/// the first fade and kept.
pub(crate) fn run(
    dcomp: &IDCompositionDevice,
    visual: &IDCompositionVisual,
    group: &mut Option<IDCompositionEffectGroup>,
    curve: Curve,
) -> Result<()> {
    if group.is_none() && curve == Curve::REST {
        return Ok(());
    }
    // SAFETY: plain COM calls on live interfaces of one device, all on the render thread.
    unsafe {
        let effect = if let Some(effect) = group {
            effect
        } else {
            let effect = dcomp.CreateEffectGroup()?;
            visual.SetEffect(&effect)?;
            group.insert(effect)
        };
        // Always an animation: a static opacity set after one does not take on screen (measured
        // 2026-12-24: the window stayed transparent after a fade out), a new animation does.
        let animation = dcomp.CreateAnimation()?;
        if curve.secs > 0.0 {
            let (constant, linear, quadratic) = curve.coefficients();
            animation.AddCubic(
                0.0,
                narrow(constant),
                narrow(linear),
                narrow(quadratic),
                0.0,
            )?;
            animation.End(curve.secs, narrow(curve.to))?;
        } else {
            animation.AddCubic(0.0, narrow(curve.to), 0.0, 0.0, 0.0)?;
        }
        effect.SetOpacity(&animation)?;
        dcomp.Commit()
    }
}

// Allowed: opacities and their slopes are small numbers, well inside f32.
#[allow(clippy::cast_possible_truncation)]
fn narrow(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_fade_in_runs_from_transparent_to_opaque() {
        let mut state = FadeState::default();
        let curve = state.turn(Fade::In, 5.0);
        assert!(near(curve.at(0.0), 0.0) && near(curve.at(0.18), 1.0));
        assert!(near(curve.secs, 0.18));
    }

    #[test]
    fn a_turnaround_starts_at_the_opacity_on_screen() {
        let mut state = FadeState::default();
        let shown = state.turn(Fade::In, 0.0).at(0.06);
        assert!(shown > 0.0 && shown < 1.0);
        let out = state.turn(Fade::Out, 0.06);
        assert!(near(out.at(0.0), shown) && near(out.at(0.16), 0.0));
        let left = out.at(0.05);
        let back = state.turn(Fade::In, 0.11);
        assert!(near(back.at(0.0), left) && near(back.at(1.0), 1.0));
    }

    #[test]
    fn a_fade_in_after_a_finished_one_starts_over() {
        let mut state = FadeState::default();
        state.turn(Fade::In, 0.0);
        state.turn(Fade::None, 1.0);
        assert!(near(state.turn(Fade::In, 2.0).at(0.0), 0.0));
        state.turn(Fade::Out, 3.0);
        assert!(near(state.turn(Fade::In, 4.0).at(0.0), 0.0));
    }

    #[test]
    fn the_coefficients_are_the_curve() {
        let curve = FadeState::default().turn(Fade::Out, 0.0);
        let (a, b, c) = curve.coefficients();
        for t in [0.0, 0.04, 0.1, 0.159] {
            assert!(near(a + b * t + c * t * t, curve.at(t)), "{t}");
        }
    }
}
