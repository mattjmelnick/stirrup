//! Coordinate mapping for the in-memory primary-monitor selection overlay.

use crate::core::geometry::{Point, Rect};

/// Maps egui logical points to physical pixels in the captured image.
pub struct ViewMapping {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub image_width: u32,
    pub image_height: u32,
}

impl ViewMapping {
    pub fn to_image(&self, x: f32, y: f32) -> Point {
        let scaled_x = ((x - self.left) / self.width * self.image_width as f32).round();
        let scaled_y = ((y - self.top) / self.height * self.image_height as f32).round();
        Point {
            x: scaled_x.clamp(0.0, self.image_width as f32) as i32,
            y: scaled_y.clamp(0.0, self.image_height as f32) as i32,
        }
    }

    pub fn to_view(&self, rect: Rect) -> (f32, f32, f32, f32) {
        let scale_x = self.width / self.image_width as f32;
        let scale_y = self.height / self.image_height as f32;
        (
            self.left + rect.left as f32 * scale_x,
            self.top + rect.top as f32 * scale_y,
            self.left + rect.right as f32 * scale_x,
            self.top + rect.bottom as f32 * scale_y,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_scaled_view_and_clamps_pointer_to_image() {
        let mapping = ViewMapping {
            left: 10.0,
            top: 20.0,
            width: 960.0,
            height: 540.0,
            image_width: 1920,
            image_height: 1080,
        };
        assert_eq!(mapping.to_image(490.0, 290.0), Point { x: 960, y: 540 });
        assert_eq!(mapping.to_image(-30.0, 900.0), Point { x: 0, y: 1080 });
        assert_eq!(
            mapping.to_view(Rect {
                left: 0,
                top: 0,
                right: 960,
                bottom: 540,
            }),
            (10.0, 20.0, 490.0, 290.0)
        );
    }
}
