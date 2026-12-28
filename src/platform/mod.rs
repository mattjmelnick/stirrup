//! Platform boundary. Future OS adapters implement this contract.

use crate::core::image::RgbaImage;
use std::{error::Error, fmt, io};

#[cfg(windows)]
pub mod windows;

#[derive(Debug)]
pub enum PlatformError {
    Windows(io::Error),
    InvalidImage,
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Windows(error) => write!(f, "Windows operation failed: {error}"),
            Self::InvalidImage => write!(f, "Invalid image dimensions or pixels"),
        }
    }
}

impl Error for PlatformError {}

impl From<io::Error> for PlatformError {
    fn from(error: io::Error) -> Self {
        Self::Windows(error)
    }
}

pub trait DesktopPlatform {
    /// Captures desktop pixels before any overlay becomes visible.
    fn capture_desktop(&self) -> Result<RgbaImage, PlatformError>;
    /// Publishes an image to the system clipboard without creating a file.
    fn copy_image(&self, image: &RgbaImage) -> Result<(), PlatformError>;
}
