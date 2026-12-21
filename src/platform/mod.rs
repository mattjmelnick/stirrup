//! Platform boundary. Future OS adapters implement this contract.

use crate::core::image::RgbaImage;

#[cfg(windows)]
pub mod windows;

#[derive(Debug)]
pub enum PlatformError {
    NotImplemented(&'static str),
}

pub trait DesktopPlatform {
    /// Registers the global trigger; the adapter forwards activations to the app.
    fn register_hotkey(&mut self) -> Result<(), PlatformError>;
    /// Captures desktop pixels before any overlay becomes visible.
    fn capture_desktop(&self) -> Result<RgbaImage, PlatformError>;
    /// Publishes an image to the system clipboard without creating a file.
    fn copy_image(&self, image: &RgbaImage) -> Result<(), PlatformError>;
}
