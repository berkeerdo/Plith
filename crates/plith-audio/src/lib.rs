//! Audio services: the Voicemeeter Remote API, Windows Core Audio endpoints, endpoint pinning and mic mute.

#[cfg(windows)]
pub mod app_route;
pub mod endpoints;
pub mod microphone;
pub mod voicemeeter;
#[cfg(windows)]
mod waker;
