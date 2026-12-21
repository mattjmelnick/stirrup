//! Windows adapter. Keep all Win32 calls and unsafe blocks in this module.

use super::{DesktopPlatform, PlatformError};
use crate::core::image::RgbaImage;

pub struct WindowsPlatform;

impl DesktopPlatform for WindowsPlatform {
    fn register_hotkey(&mut self) -> Result<(), PlatformError> {
        Err(PlatformError::NotImplemented("RegisterHotKey / WM_HOTKEY"))
    }

    fn capture_desktop(&self) -> Result<RgbaImage, PlatformError> {
        Err(PlatformError::NotImplemented("desktop pixel capture"))
    }

    fn copy_image(&self, _image: &RgbaImage) -> Result<(), PlatformError> {
        Err(PlatformError::NotImplemented("CF_DIBV5 clipboard transfer"))
    }
}
