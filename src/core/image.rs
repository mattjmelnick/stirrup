use super::geometry::Rect;

/// Owned, tightly packed RGBA8 pixels. Never implies a file on disk.
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// Convert a top-down 32-bit Windows DIB from BGRA to owned RGBA pixels.
    pub fn from_bgra(width: u32, height: u32, bgra: &[u8]) -> Option<Self> {
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if bgra.len() != len {
            return None;
        }
        let mut pixels = Vec::with_capacity(len);
        for pixel in bgra.chunks_exact(4) {
            pixels.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
        }
        Some(Self {
            width,
            height,
            pixels,
        })
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_top_down_bgra_and_crops_without_mutating_source() {
        let image = RgbaImage::from_bgra(2, 1, &[3, 2, 1, 0, 6, 5, 4, 0]).unwrap();
        assert_eq!(image.pixels, [1, 2, 3, 255, 4, 5, 6, 255]);
        let crop = image
            .crop(Rect {
                left: 1,
                top: 0,
                right: 2,
                bottom: 1,
            })
            .unwrap();
        assert_eq!(crop.pixels, [4, 5, 6, 255]);
        assert_eq!(image.pixels.len(), 8);
    }

    #[test]
    fn rejects_invalid_pixel_lengths_and_out_of_bounds_crop() {
        assert!(RgbaImage::from_bgra(2, 1, &[0; 4]).is_none());
        let image = RgbaImage::from_bgra(1, 1, &[0; 4]).unwrap();
        assert!(
            image
                .crop(Rect {
                    left: 0,
                    top: 0,
                    right: 2,
                    bottom: 1,
                })
                .is_none()
        );
    }
}
