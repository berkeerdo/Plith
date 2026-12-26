//! From the model's frame to the island painter's frame: the pill colours from `Prefs`, the
//! brief as the painter's pill list, the shape centred on the surface. Pure, no Windows calls.

use crate::model::SealFrame;
use plith_core::ambient::LiveValues;
use plith_core::draw::{DisplayList, PageContent};
use plith_core::layout::SurfaceLayout;
use plith_core::material::MaterialLayers;
use plith_core::page::PageLayers;
use plith_core::theme::Palette;
use plith_ipc::Look;
use plith_render::PaintFrame;
use std::sync::Arc;

/// How the helper's pill looks: a plain world's palette and its flow style.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pill {
    /// The pill's colours (floor, border and inks as the island draws them collapsed).
    pub palette: Palette,
    /// Whether the flow is drawn as punched holes.
    pub punch: bool,
}

impl Default for Pill {
    /// The default theme's pill (Gece), until the first `Prefs` bring the user's.
    fn default() -> Self {
        Self {
            palette: Palette::pill_default(),
            punch: false,
        }
    }
}

/// The pill of a `Prefs` look.
#[must_use]
pub fn pill_of(look: &Look) -> Pill {
    Pill {
        palette: Palette::from_rgba8(look.roles),
        punch: look.punch,
    }
}

/// The painter's content for the brief list, kept between frames so the same list keeps the
/// same content and generation.
#[derive(Default)]
pub struct Content {
    /// The content last built and its generation.
    current: Option<Arc<PageContent>>,
    generation: u64,
}

impl Content {
    /// The content whose pill is `list`, with its generation: the same as last time when the
    /// list is the same `Arc`, else new content and the next generation.
    pub fn for_list(&mut self, list: &Arc<DisplayList>) -> (Arc<PageContent>, u64) {
        if let Some(current) = &self.current
            && Arc::ptr_eq(&current.pill, list)
        {
            return (Arc::clone(current), self.generation);
        }
        let pages = self.current.as_ref().map_or_else(
            || PageContent::empty().pages,
            |current| current.pages.clone(),
        );
        let content = Arc::new(PageContent {
            pages,
            pill: Arc::clone(list),
            art: Vec::new(),
        });
        self.generation += 1;
        self.current = Some(Arc::clone(&content));
        (content, self.generation)
    }
}

/// The painter's frame for `frame` on `layout`: the shape centred at the top of the surface,
/// no pages, the content hidden so the pill (the brief) draws at full opacity, no material.
#[must_use]
pub fn paint_frame(
    frame: &SealFrame,
    layout: &SurfaceLayout,
    (content, content_gen): (Arc<PageContent>, u64),
) -> PaintFrame {
    PaintFrame {
        shape: frame.shape,
        origin: layout.island_origin(frame.shape),
        pages: PageLayers::empty(),
        content_opacity: 0.0,
        content,
        content_gen,
        live: LiveValues::default(),
        material: MaterialLayers::OPEN,
    }
}

#[cfg(test)]
mod tests;
