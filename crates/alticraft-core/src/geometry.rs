//! Points and axis-aligned rectangles in the plane of a sheet or a board.

use crate::Length;

/// A position: `x` grows to the right and `y` grows upwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Point {
    /// The horizontal coordinate.
    pub x: Length,
    /// The vertical coordinate.
    pub y: Length,
}

impl Point {
    /// The origin.
    pub const ORIGIN: Point = Point { x: Length::ZERO, y: Length::ZERO };

    /// The point at `x`, `y`.
    pub const fn new(x: Length, y: Length) -> Point {
        Point { x, y }
    }

    /// This point moved by `dx` and `dy`, or `None` if a coordinate leaves the range.
    pub const fn checked_offset(self, dx: Length, dy: Length) -> Option<Point> {
        match (self.x.checked_add(dx), self.y.checked_add(dy)) {
            (Some(x), Some(y)) => Some(Point { x, y }),
            _ => None,
        }
    }
}

/// An axis-aligned rectangle. Its edges belong to it, and it may have no width or no height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rect {
    min: Point,
    max: Point,
}

impl Rect {
    /// The rectangle with `a` and `b` as opposite corners, in any order.
    pub fn from_corners(a: Point, b: Point) -> Rect {
        Rect { min: Point::new(a.x.min(b.x), a.y.min(b.y)), max: Point::new(a.x.max(b.x), a.y.max(b.y)) }
    }

    /// The corner with the smallest `x` and `y`.
    pub const fn min(&self) -> Point {
        self.min
    }

    /// The corner with the largest `x` and `y`.
    pub const fn max(&self) -> Point {
        self.max
    }

    /// The width, or `None` if it does not fit in a [`Length`].
    pub const fn width(&self) -> Option<Length> {
        self.max.x.checked_sub(self.min.x)
    }

    /// The height, or `None` if it does not fit in a [`Length`].
    pub const fn height(&self) -> Option<Length> {
        self.max.y.checked_sub(self.min.y)
    }

    /// Whether `point` is inside the rectangle or on its edge.
    pub fn contains(&self, point: Point) -> bool {
        self.min.x <= point.x && point.x <= self.max.x && self.min.y <= point.y && point.y <= self.max.y
    }

    /// Whether the two rectangles share at least one point. Touching edges count.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.min.x <= other.max.x && other.min.x <= self.max.x && self.min.y <= other.max.y && other.min.y <= self.max.y
    }

    /// The smallest rectangle that holds both.
    pub fn union(&self, other: &Rect) -> Rect {
        Rect {
            min: Point::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            max: Point::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: i64, y: i64) -> Point {
        Point::new(Length::from_nm(x), Length::from_nm(y))
    }

    fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Rect {
        Rect::from_corners(point(x0, y0), point(x1, y1))
    }

    #[test]
    fn corners_in_any_order_give_the_same_rectangle() {
        assert_eq!(rect(10, 20, -5, 3), rect(-5, 3, 10, 20));
        assert_eq!(rect(10, 3, -5, 20), rect(-5, 3, 10, 20));
        let r = rect(10, 20, -5, 3);
        assert_eq!((r.min(), r.max()), (point(-5, 3), point(10, 20)));
        assert_eq!((r.width(), r.height()), (Some(Length::from_nm(15)), Some(Length::from_nm(17))));
    }

    #[test]
    fn the_edges_belong_to_the_rectangle() {
        let r = rect(0, 0, 10, 10);
        assert!(r.contains(point(0, 0)) && r.contains(point(10, 10)) && r.contains(point(5, 10)));
        assert!(!r.contains(point(11, 5)) && !r.contains(point(5, -1)));
    }

    #[test]
    fn rectangles_that_only_touch_intersect_and_separate_ones_do_not() {
        let r = rect(0, 0, 10, 10);
        assert!(r.intersects(&rect(10, 10, 20, 20)));
        assert!(r.intersects(&rect(3, 3, 4, 4)) && rect(3, 3, 4, 4).intersects(&r));
        assert!(!r.intersects(&rect(11, 0, 20, 10)));
        assert!(!r.intersects(&rect(0, 11, 10, 20)));
    }

    #[test]
    fn a_union_holds_both_rectangles() {
        let (a, b) = (rect(0, 0, 10, 10), rect(-4, 5, 3, 30));
        let both = a.union(&b);
        for corner in [a.min(), a.max(), b.min(), b.max()] {
            assert!(both.contains(corner));
        }
        assert_eq!(both, rect(-4, 0, 10, 30));
        assert_eq!(a.union(&a), a);
    }

    #[test]
    fn sizes_and_moves_that_leave_the_range_give_none() {
        let whole = Rect::from_corners(Point::new(Length::MIN, Length::MIN), Point::new(Length::MAX, Length::MAX));
        assert_eq!((whole.width(), whole.height()), (None, None));
        assert_eq!(Point::new(Length::MAX, Length::ZERO).checked_offset(Length::from_nm(1), Length::ZERO), None);
        assert_eq!(point(1, 2).checked_offset(Length::from_nm(3), Length::from_nm(-5)), Some(point(4, -3)));
    }
}
