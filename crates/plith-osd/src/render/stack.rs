//! The graphics objects of the render thread, built together and rebuilt together after a
//! device loss (a game's driver reset must not end the OSD). The painter is the island's own
//! (`plith_render::Painter`) in a plain world: the helper's pill colours, no theme pack.

use super::frame::{Content, Pill, paint_frame};
use crate::model::SealFrame;
use plith_core::draw::Family;
use plith_core::layout::SurfaceLayout;
use plith_core::levers::Levers;
use plith_render::{CompositionTarget, Gpu, Painter, TextSystem};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HWND};
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_DEVICE_HUNG, DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET,
};
use windows::core::{Error, HRESULT};

/// Whether `code` means the device or the target is gone and everything must be rebuilt.
#[must_use]
pub fn is_device_lost(code: HRESULT) -> bool {
    [
        DXGI_ERROR_DEVICE_REMOVED,
        DXGI_ERROR_DEVICE_RESET,
        DXGI_ERROR_DEVICE_HUNG,
        D2DERR_RECREATE_TARGET,
    ]
    .contains(&code)
}

/// Milliseconds in `d`.
fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Device, swap chain target and painter. Fields drop in order: the painter's brushes, then
/// the target, then the device.
pub struct Stack {
    painter: Painter,
    target: CompositionTarget,
    gpu: Gpu,
    /// The surface the target was built for; it places the shape.
    layout: SurfaceLayout,
    /// The painter's content for the brief list.
    content: Content,
    /// The mono family the text system resolved, captured at build.
    family: String,
}

impl Stack {
    /// Builds everything for `hwnd`, on WARP when `warp` is true, painting in `pill`.
    ///
    /// # Errors
    /// Returns the failing step and its error.
    pub fn build(
        hwnd: HWND,
        layout: &SurfaceLayout,
        warp: bool,
        pill: Pill,
    ) -> Result<Self, String> {
        let gpu = Gpu::new(warp).map_err(|e| format!("Gpu::new: {e}"))?;
        let target = CompositionTarget::new(&gpu, hwnd, layout, Levers::default())
            .map_err(|e| format!("CompositionTarget::new: {e}"))?;
        let text = TextSystem::new().map_err(|e| format!("TextSystem::new: {e}"))?;
        let family = text.family_name(Family::Mono).to_owned();
        let mut painter = Painter::new(gpu.context(), gpu.d2d_factory(), pill.palette, text)
            .map_err(|e| format!("painter: {e}"))?;
        painter.set_plain(pill.palette, pill.punch);
        Ok(Self {
            painter,
            target,
            gpu,
            layout: *layout,
            content: Content::default(),
            family,
        })
    }

    /// Paints from now on in `pill`; the pill bitmap is redrawn at the next paint.
    pub fn set_pill(&mut self, pill: Pill) {
        self.painter.set_plain(pill.palette, pill.punch);
    }

    /// Whether the device is the WARP software rasterizer.
    #[must_use]
    pub fn is_warp(&self) -> bool {
        self.gpu.is_warp()
    }

    /// The mono family the painter uses.
    #[must_use]
    pub fn family(&self) -> &str {
        &self.family
    }

    /// The `paint:` notes recorded while building the painter (font fallbacks), for the log.
    pub fn take_notes(&mut self) -> Vec<String> {
        self.painter.take_notes()
    }

    /// Paints and presents each of `frames`, so the first real show finds the text formats,
    /// the layout cache and the glyphs warm. Meant for a hidden window. Returns the total
    /// draw time in ms.
    ///
    /// # Errors
    /// Returns the first draw or `Present` error, like [`Stack::paint`].
    pub fn prewarm(&mut self, frames: &[SealFrame]) -> Result<f64, Error> {
        let mut total = 0.0;
        for frame in frames {
            let start = Instant::now();
            self.draw(frame)?;
            total += ms(start.elapsed());
            self.target.present()?;
        }
        Ok(total)
    }

    /// Draws `frame` and presents it. Returns draw and present times in ms.
    ///
    /// # Errors
    /// Returns the draw (`EndDraw`) or `Present` error; [`is_device_lost`] tells a loss. A text
    /// failure is not an error: the frame draws without that text and [`Stack::take_notes`]
    /// has the note.
    pub fn paint(&mut self, frame: &SealFrame) -> Result<(f64, f64), Error> {
        let start = Instant::now();
        self.draw(frame)?;
        let drawn = Instant::now();
        self.target.present()?;
        Ok((ms(drawn - start), ms(drawn.elapsed())))
    }

    /// Draws `frame` on the context through the island painter, which begins and ends the draw.
    fn draw(&mut self, frame: &SealFrame) -> Result<(), Error> {
        let content = self.content.for_list(&frame.list);
        let paint = paint_frame(frame, &self.layout, content);
        self.painter.paint(self.gpu.context(), &paint)
    }
}

#[cfg(test)]
mod tests;
