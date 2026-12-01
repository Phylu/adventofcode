use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// 2D point / direction. Screen coordinates: `x` grows right, `y` grows down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

pub const UP: Point = Point::new(0, -1);
pub const DOWN: Point = Point::new(0, 1);
pub const LEFT: Point = Point::new(-1, 0);
pub const RIGHT: Point = Point::new(1, 0);

/// Orthogonal directions, clockwise starting with UP.
pub const DIRS4: [Point; 4] = [UP, RIGHT, DOWN, LEFT];

/// All eight neighbours, clockwise starting with UP.
pub const DIRS8: [Point; 8] = [
    UP,
    Point::new(1, -1),
    RIGHT,
    Point::new(1, 1),
    DOWN,
    Point::new(-1, 1),
    LEFT,
    Point::new(-1, -1),
];

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// Rotate 90° clockwise (as seen on screen): UP → RIGHT.
    pub const fn turn_right(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// Rotate 90° counter-clockwise: UP → LEFT.
    pub const fn turn_left(self) -> Self {
        Self::new(self.y, -self.x)
    }

    pub const fn manhattan(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn neighbours4(self) -> impl Iterator<Item = Point> {
        DIRS4.into_iter().map(move |d| self + d)
    }

    pub fn neighbours8(self) -> impl Iterator<Item = Point> {
        DIRS8.into_iter().map(move |d| self + d)
    }
}

impl From<(i64, i64)> for Point {
    fn from((x, y): (i64, i64)) -> Self {
        Self::new(x, y)
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<i64> for Point {
    type Output = Self;
    fn mul(self, k: i64) -> Self {
        Self::new(self.x * k, self.y * k)
    }
}

impl Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning() {
        assert_eq!(UP.turn_right(), RIGHT);
        assert_eq!(RIGHT.turn_right(), DOWN);
        assert_eq!(UP.turn_left(), LEFT);
        assert_eq!(UP.turn_right().turn_right().turn_right().turn_right(), UP);
    }

    #[test]
    fn arithmetic() {
        let p = Point::new(2, 3);
        assert_eq!(p + RIGHT * 3, Point::new(5, 3));
        assert_eq!(p.manhattan(Point::new(-1, 0)), 6);
        assert_eq!(-p, Point::new(-2, -3));
    }
}
