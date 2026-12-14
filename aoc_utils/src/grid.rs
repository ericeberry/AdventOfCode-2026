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

impl<T> Grid<T> {
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.data.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.data.iter_mut()
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl<T> IntoIterator for Grid<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::Grid;

    #[test]
    fn iterates_over_grid_in_row_major_order() {
        let grid: Grid<char> = Grid::try_from("abc\ndef").unwrap();

        assert_eq!(
            grid.iter().copied().collect::<Vec<_>>(),
            "abcdef".chars().collect::<Vec<_>>()
        );
    }

    #[test]
    fn mutable_iterator_updates_grid_in_row_major_order() {
        let mut grid: Grid<char> = Grid::try_from("abc\ndef").unwrap();

        for item in grid.iter_mut() {
            *item = item.to_ascii_uppercase();
        }

        assert_eq!(grid.iter().copied().collect::<String>(), "ABCDEF");
    }
}
