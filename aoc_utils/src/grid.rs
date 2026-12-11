use std::fmt::Display;
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T> TryFrom<&str> for Grid<T>
where
    T: TryFrom<char>,
    T::Error: Display,
{
    type Error = String;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        let mut width = 0;
        let mut height = 0;
        let mut data = Vec::new();
        for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if width == 0 {
                width = line.len();
            } else if width != line.len() {
                return Err(format!("Grid is not a rectangle {}", line.len()));
            }

            for ch in line.chars() {
                let item = T::try_from(ch).map_err(|e| format!("Invalid character '{ch}': {e}"))?;
                data.push(item);
            }

            height += 1;
        }

        if width == 0 {
            return Err("Grid is empty".into());
        }

        Ok(Self {
            width,
            height,
            data,
        })
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        assert!(
            row < self.height && col < self.width,
            "index out of bounds: ({row}, {col}) for grid of size {}x{}",
            self.height,
            self.width
        );
        let idx = self.idx(row, col);
        &self.data[idx]
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        assert!(
            row < self.height && col < self.width,
            "index out of bounds: ({row}, {col}) for grid of size {}x{}",
            self.height,
            self.width
        );
        let idx = self.idx(row, col);
        &mut self.data[idx]
    }
}

impl<T> Grid<T>
where
    T: Clone + Default,
{
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![T::default(); width * height],
        }
    }
}

impl<T> Grid<T> {
    const fn idx(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }
}

