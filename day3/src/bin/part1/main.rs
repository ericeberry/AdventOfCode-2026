use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day3/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mut result = 0;
    let grid = Grid::new(input)?;
    let width = grid.width();
    for r in 0..width.saturating_sub(1) {
        for c in 0..width.saturating_sub(1) {
            if grid.get(r, c) != Some('#') {
                continue;
            }
            for w in 1..width.saturating_sub(r).min(width.saturating_sub(c)) {
                if grid.get(r + w, c) == Some('#')
                    && grid.get(r, c + w) == Some('#')
                    && grid.get(r + w, c + w) == Some('#')
                {
                    result += 1
                }
            }
        }
    }

    Ok(result)
}

struct Grid {
    width: usize,
    data: Vec<char>,
}

impl Grid {
    pub fn new(input: &str) -> Result<Grid, String> {
        let mut width = 0;
        let mut data = Vec::new();
        for line in input.lines() {
            let line = line.trim();
            if width == 0 {
                width = line.len();
            } else if width != line.len() {
                return Err(format!("Grid is not a square {}", line.len()));
            }

            data.extend(line.chars());
        }

        if width == 0 || data.len() != width * width {
            return Err("Grid is not a non-empty square".into());
        }

        Ok(Self { width, data })
    }

    fn idx(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    pub fn get(&self, row: usize, col: usize) -> Option<char> {
        if row < self.width && col < self.width {
            Some(self.data[self.idx(row, col)])
        } else {
            None
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 10] = [
        (
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            "\
.#..#
.....
.....
.#..#
.....",
            1,
        ),
        (
            "\
.....
.....
.##..
.##..
.....",
            1,
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        ),
        (
            "\
#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "\
#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        (
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        (
            "\
.##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        (
            "\
#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        (
            "\
#####
#####
#####
#####
#####",
            30,
        ),
    ];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
