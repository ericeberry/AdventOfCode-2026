use aoc_utils::Grid;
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
