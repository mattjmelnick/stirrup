use super::geometry::{Point, Rect};

#[derive(Default)]
pub struct Selection {
    drag: Option<(Point, Point)>,
}

impl Selection {
    pub fn begin(&mut self, at: Point) {
        self.drag = Some((at, at));
    }

    pub fn update(&mut self, at: Point) {
        if let Some((_, end)) = self.drag.as_mut() {
            *end = at;
        }
    }

    pub fn preview(&self) -> Option<Rect> {
        self.drag.map(|(start, end)| Rect::from_drag(start, end))
    }

    pub fn finish(&mut self) -> Option<Rect> {
        self.drag
            .take()
            .map(|(start, end)| Rect::from_drag(start, end))
            .filter(|rect| !rect.is_empty())
    }

    pub fn cancel(&mut self) {
        self.drag = None;
    }
}
