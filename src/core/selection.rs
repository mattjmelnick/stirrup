use super::geometry::{Point, Rect};

#[derive(Default)]
pub struct Selection {
    drag: Option<(Point, Point)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_normalizes_in_any_direction() {
        let mut selection = Selection::default();
        selection.begin(Point { x: 80, y: 50 });
        selection.update(Point { x: 10, y: 5 });
        assert_eq!(
            selection.finish(),
            Some(Rect {
                left: 10,
                top: 5,
                right: 80,
                bottom: 50,
            })
        );
        assert_eq!(selection.preview(), None);
    }

    #[test]
    fn cancel_and_zero_area_do_not_commit() {
        let mut selection = Selection::default();
        selection.begin(Point { x: 2, y: 3 });
        assert_eq!(selection.finish(), None);
        selection.begin(Point { x: 2, y: 3 });
        selection.update(Point { x: 8, y: 9 });
        selection.cancel();
        assert_eq!(selection.finish(), None);
    }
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
