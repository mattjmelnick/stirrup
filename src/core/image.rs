use super::geometry::Rect;

/// Owned, tightly packed RGBA8 pixels. Never implies a file on disk.
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    pub fn is_valid(&self) -> bool {
        (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            == Some(self.pixels.len())
    }

    /// `region` uses image-local physical pixel coordinates.
    pub fn crop(&self, region: Rect) -> Option<Self> {
        if !self.is_valid()
            || region.is_empty()
            || region.left < 0
            || region.top < 0
            || region.right > self.width as i32
            || region.bottom > self.height as i32
        {
            return None;
        }

        let width = (region.right - region.left) as usize;
        let height = (region.bottom - region.top) as usize;
        let row_bytes = width.checked_mul(4)?;
        let mut pixels = Vec::with_capacity(row_bytes.checked_mul(height)?);
        for y in region.top as usize..region.bottom as usize {
            let start = (y * self.width as usize + region.left as usize) * 4;
            pixels.extend_from_slice(&self.pixels[start..start + row_bytes]);
        }
        Some(Self {
            width: width as u32,
            height: height as u32,
            pixels,
        })
    }
}
