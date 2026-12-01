use crate::point::Point;
use std::fmt;
use std::ops::{Index, IndexMut};

/// Dense 2D grid addressed by [`Point`]. Out-of-bounds access via `get` returns
/// `None` instead of wrapping or panicking — no more `(x - 1) as usize` tricks.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    pub cells: Vec<T>,
}

impl Grid<u8> {
    /// Parse a block of text into a byte grid (`grid[p] == b'#'`).
    pub fn parse(s: &str) -> Self {
        Self::parse_with(s, |c| c as u8)
    }
}

impl<T> Grid<T> {
    pub fn new(width: i64, height: i64, fill: T) -> Self
    where
        T: Clone,
    {
        Self { width, height, cells: vec![fill; (width * height) as usize] }
    }

    /// Parse text, mapping each char, e.g. `Grid::parse_with(s, |c| c.to_digit(10).unwrap())`.
    pub fn parse_with(s: &str, mut f: impl FnMut(char) -> T) -> Self {
        let lines: Vec<&str> = s.lines().map(|l| l.trim_end_matches('\r')).collect();
        let height = lines.len() as i64;
        let width = lines.first().map_or(0, |l| l.chars().count()) as i64;
        let mut cells = Vec::with_capacity((width * height) as usize);
        for (y, line) in lines.iter().enumerate() {
            assert_eq!(line.chars().count() as i64, width, "ragged grid in line {y}");
            cells.extend(line.chars().map(&mut f));
        }
        Self { width, height, cells }
    }

    /// Same shape, different content.
    pub fn same_size_with<U: Clone>(&self, fill: U) -> Grid<U> {
        Grid::new(self.width, self.height, fill)
    }

    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid { width: self.width, height: self.height, cells: self.cells.iter().map(f).collect() }
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    fn idx(&self, p: Point) -> usize {
        (p.y * self.width + p.x) as usize
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.idx(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.contains(p) {
            let i = self.idx(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// All points, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (w, h) = (self.width, self.height);
        (0..h).flat_map(move |y| (0..w).map(move |x| Point::new(x, y)))
    }

    /// `(point, &value)` for every cell, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(self.cells.iter())
    }

    /// In-bounds orthogonal neighbours of `p`.
    pub fn neighbours4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbours4().filter(|&q| self.contains(q))
    }

    /// In-bounds neighbours of `p` including diagonals.
    pub fn neighbours8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbours8().filter(|&q| self.contains(q))
    }

    /// First point holding `value`.
    pub fn find(&self, value: &T) -> Option<Point>
    where
        T: PartialEq,
    {
        self.iter().find(|(_, v)| *v == value).map(|(p, _)| p)
    }

    /// All points holding `value`.
    pub fn find_all<'a>(&'a self, value: &'a T) -> impl Iterator<Item = Point> + 'a
    where
        T: PartialEq,
    {
        self.iter().filter(move |(_, v)| *v == value).map(|(p, _)| p)
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        assert!(self.contains(p), "{p:?} out of bounds ({}x{})", self.width, self.height);
        &self.cells[self.idx(p)]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        assert!(self.contains(p), "{p:?} out of bounds ({}x{})", self.width, self.height);
        let i = self.idx(p);
        &mut self.cells[i]
    }
}

/// Debug view: prints the grid as text (`u8`/`char`/digits look like the input).
impl<T: fmt::Display> fmt::Debug for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.width.max(1) as usize) {
            for c in row {
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.width.max(1) as usize) {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::point::{DOWN, LEFT, UP};

    const G: &str = "#.#\n.S.\n#..";

    #[test]
    fn parse_and_access() {
        let g = Grid::parse(G);
        assert_eq!((g.width, g.height), (3, 3));
        let s = g.find(&b'S').unwrap();
        assert_eq!(s, Point::new(1, 1));
        assert_eq!(g[s + UP], b'.');
        assert_eq!(g.get(Point::new(0, 0) + LEFT), None);
        assert_eq!(g.get(Point::new(0, 2) + DOWN), None);
        assert_eq!(g.find_all(&b'#').count(), 3);
        assert_eq!(g.to_string(), "#.#\n.S.\n#..\n");
    }

    #[test]
    fn neighbours_stay_in_bounds() {
        let g = Grid::parse(G);
        assert_eq!(g.neighbours4(Point::new(0, 0)).count(), 2);
        assert_eq!(g.neighbours8(Point::new(1, 1)).count(), 8);
        assert_eq!(g.neighbours8(Point::new(2, 2)).count(), 3);
    }

    #[test]
    fn digits_and_mutation() {
        let mut g = Grid::parse_with("12\n34", |c| c.to_digit(10).unwrap());
        g[Point::new(1, 1)] += 10;
        assert_eq!(g.cells, vec![1, 2, 3, 14]);
        assert_eq!(format!("{g:?}"), "12\n314\n");
    }
}
