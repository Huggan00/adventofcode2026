//! Rectangular character grids and cardinal navigation.

use std::io::{self, BufRead};
use std::ops::{Add, Sub};

use crate::input::read_line;

/// A zero-based grid coordinate: `x` increases right, `y` increases down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Point {
    pub fn rotate_cw(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn rotate_ccw(self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }
}

/// A cardinal direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

/// A nonempty rectangular grid of Unicode characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    rows: Vec<Vec<char>>,
    width: usize,
}

impl Grid {
    /// Reads a nonempty rectangular grid of characters from a buffered reader.
    ///
    /// Rows must be nonempty and have equal widths in Unicode characters. LF
    /// and CRLF endings are removed, and the final line may omit its newline.
    /// Embedded NULs and invalid UTF-8 are rejected.
    ///
    /// ```
    /// use advent_of_code_2026::grid::{Direction, Grid, Point};
    ///
    /// let grid = Grid::read("ab\ncd\n".as_bytes())?;
    /// let origin = Point { x: 0, y: 0 };
    /// let right = grid.neighbor(origin, Direction::Right).unwrap();
    /// assert_eq!(grid.get(right), Some('b'));
    /// # Ok::<(), std::io::Error>(())
    /// ```
    ///
    /// To read standard input, pass `std::io::stdin().lock()`. For a file, use
    /// `std::io::BufReader::new(std::fs::File::open(path)?)`.
    pub fn read(mut reader: impl BufRead) -> io::Result<Self> {
        let mut rows = Vec::new();
        let mut width = None;
        while let Some(line) = read_line(&mut reader)? {
            let row: Vec<char> = line.chars().collect();
            if row.is_empty() || width.is_some_and(|width| width != row.len()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "grid must have nonempty rows of equal width",
                ));
            }
            width = Some(row.len());
            rows.push(row);
        }
        let width =
            width.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "grid is empty"))?;
        Ok(Self { rows, width })
    }

    /// Returns the number of characters per row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the number of rows.
    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Returns whether the point is inside the grid.
    pub fn contains(&self, point: Point) -> bool {
        point.x >= 0 && point.x < self.width as i32 && point.y >= 0 && point.y < self.height() as i32
    }

    /// Returns the character at the point, or `None` if it is out of bounds.
    pub fn get(&self, point: Point) -> Option<char> {
        self.rows.get(point.y as usize)?.get(point.x as usize).copied()
    }

    /// Returns the cardinal neighbor, or `None` if either point is out of bounds.
    pub fn neighbor(&self, point: Point, direction: Direction) -> Option<Point> {
        if !self.contains(point) {
            return None;
        }
        let next = match direction {
            Direction::Up => Point {
                y: point.y.checked_sub(1)?,
                ..point
            },
            Direction::Right => Point {
                x: point.x.checked_add(1)?,
                ..point
            },
            Direction::Down => Point {
                y: point.y.checked_add(1)?,
                ..point
            },
            Direction::Left => Point {
                x: point.x.checked_sub(1)?,
                ..point
            },
        };
        self.contains(next).then_some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_grid_and_checks_neighbors() {
        let grid = Grid::read("ab\r\ncd".as_bytes()).unwrap();
        assert_eq!((grid.width(), grid.height()), (2, 2));
        assert_eq!(grid.get(Point { x: 1, y: 1 }), Some('d'));
        assert_eq!(grid.get(Point { x: 2, y: 0 }), None);
        let point = Point { x: 0, y: 0 };
        assert_eq!(grid.neighbor(point, Direction::Up), None);
        assert_eq!(grid.neighbor(point, Direction::Left), None);
        assert_eq!(
            grid.neighbor(point, Direction::Right),
            Some(Point { x: 1, y: 0 })
        );
        assert_eq!(
            grid.neighbor(point, Direction::Down),
            Some(Point { x: 0, y: 1 })
        );
        assert_eq!(grid.neighbor(Point { x: 2, y: 0 }, Direction::Left), None);
        assert_eq!(grid.neighbor(Point { x: 1, y: 1 }, Direction::Right), None);
        assert_eq!(grid.neighbor(Point { x: 1, y: 1 }, Direction::Down), None);
        assert_eq!(
            grid.neighbor(Point { x: 1, y: 1 }, Direction::Up),
            Some(Point { x: 1, y: 0 })
        );
        assert_eq!(
            grid.neighbor(Point { x: 1, y: 1 }, Direction::Left),
            Some(Point { x: 0, y: 1 })
        );
    }

    #[test]
    fn widths_count_characters_not_bytes() {
        let grid = Grid::read("éa\nbc\n".as_bytes()).unwrap();
        assert_eq!(grid.width(), 2);
        assert_eq!(grid.get(Point { x: 0, y: 0 }), Some('é'));
    }

    #[test]
    fn rejects_invalid_grids() {
        for input in ["", "\n", "abc\nxy\n", "ab\n\n", "ab\nc\0"] {
            assert_eq!(
                Grid::read(input.as_bytes()).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
}