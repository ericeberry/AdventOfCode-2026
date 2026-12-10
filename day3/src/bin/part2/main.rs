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
    let grid: Grid<char> = Grid::try_from(input)?;
    let width = grid.width();

    for r in 0..width - 1 {
        for c in 0..width - 1 {
            if grid[(r, c)] != '#' {
                continue;
            }

            let max_dr = c.min(width - 1 - r);
            for dr in 0..=max_dr {
                let max_dc = (width - 1 - c).min(width - 1 - r - dr);
                for dc in 1..=max_dc {
                    if grid[(r + dr, c + dc)] == '#'
                        && grid[(r + dc, c - dr)] == '#'
                        && grid[(r + dr + dc, c + dc - dr)] == '#'
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 8] = [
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
.#...
....#
.....
#....
...#.",
            1,
        ),
        (
            "\
..#..
.....
#...#
.....
..#..",
            1,
        ),
        (
            "\
....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        (
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        (
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        (
            "\
#######
#######
#######
#######
#######
#######
#######",
            196,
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
