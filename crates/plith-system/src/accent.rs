//! The Windows accent colour, read live: `UISettings` holds it and raises `ColorValuesChanged`
//! on a background thread when any system colour moves (the accent included, but also others),
//! so the event only wakes the consumer; the consumer reads [`AccentWatch::current`] and
//! compares.

use windows::Foundation::TypedEventHandler;
use windows::UI::Color;
use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::core::IInspectable;

/// An opaque colour from 8-bit sRGB channels; the app maps it to its own colour type (this
/// crate may not depend on `plith-core`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub [u8; 3]);

impl From<Color> for Rgb {
    fn from(c: Color) -> Self {
        Self([c.R, c.G, c.B])
    }
}

/// Follows the Windows accent colour. Dropping it revokes the event handler.
pub struct AccentWatch {
    settings: UISettings,
    token: i64,
}

impl AccentWatch {
    /// Subscribes to `ColorValuesChanged`; `waker` runs on a background thread on every colour
    /// change, so it must only wake the UI thread (for example post a message).
    ///
    /// # Errors
    /// Fails when `UISettings` cannot be created (COM not initialised on this thread) or the
    /// event cannot be subscribed.
    pub fn start(waker: impl Fn() + Send + 'static) -> windows::core::Result<Self> {
        let settings = UISettings::new()?;
        let handler = TypedEventHandler::<UISettings, IInspectable>::new(move |_, _| {
            waker();
            Ok(())
        });
        let token = settings.ColorValuesChanged(&handler)?;
        Ok(Self { settings, token })
    }

    /// The accent now, or `None` when Windows cannot say.
    #[must_use]
    pub fn current(&self) -> Option<Rgb> {
        self.settings
            .GetColorValue(UIColorType::Accent)
            .ok()
            .map(Rgb::from)
    }
}

impl Drop for AccentWatch {
    fn drop(&mut self) {
        let _ = self.settings.RemoveColorValuesChanged(self.token);
    }
}

#[cfg(test)]
mod tests;
