use aoc_utils::Grid;
use std::{collections::VecDeque, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day10/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mut result = 0;
    let mut grid: Grid<Tile> = Grid::try_from(input)?;
    let width = grid.width();
    let height = grid.height();
    let instructions: Vec<usize> = Vec::new();

    loop {
        let mut changed = false;
        for r in 0..height {
            for c in 0..width {
                if grid[(r,c)] != Tile::Robot() {
                    continue;
                } 

                let path = Path {position: (r, c), instructions: 0};
                let queue: VecDeque<Path> = VecDeque::from([path]);

            }
        }
    }

    Ok(result)
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Right,
    Left,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Right, Self::Left];

    pub const fn coor(self, c: (usize, usize)) -> Option<(usize, usize)> {
        match self {
            Direction::Up => {
                if c.0 == 0 {
                    None
                } else {
                    Some((c.0 - 1, c.1))
                }
            }
            Direction::Down => Some((c.0 + 1, c.1)),
            Direction::Right => Some((c.0, c.1 + 1)),
            Direction::Left => {
                if c.1 == 0 {
                    None
                } else {
                    Some((c.0, c.1 - 1))
                }
            }
        }
    }
}

struct Path {
    position: (usize, usize),
    instructions: usize
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tile {
    Path('.'),
    #[default]
    Crystal('#'),
    Robot('@'),
    Shelter('S'),
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            '@' => OK(Tile::Robot),
            'S' => OK(Tile::Shelter),
            _ => Err(format!("Invalid tile character: '{}'", c)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 3] = [
        (
            "\
...#..
......
F...F.
L..7..
......
...#..",
            290521,
        ),
        (
            "\
F-7
|#|
L-J",
            50104,
        ),
        (
            "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
            1853455,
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
