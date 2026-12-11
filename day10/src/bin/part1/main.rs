use aoc_utils::Grid;
use std::{collections::VecDeque, fs};
use std::collections::HashSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day10/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mut result = 1;

    for grid_input in input.split("\n\n").filter(|grid| !grid.trim().is_empty()) {
        let grid: Grid<Tile> = Grid::try_from(grid_input)?;
        let width = grid.width();
        let height = grid.height();
        let mut instructions: Vec<usize> = Vec::new();

        for r in 0..height {
            for c in 0..width {
                if grid[(r, c)] != Tile::Robot {
                    continue;
                }

                let path = Path {
                    position: (r, c),
                    instructions: 0,
                };
                let mut queue: VecDeque<Path> = VecDeque::from([path]);
                let mut solutions: Vec<Path> = Vec::new();
                let mut visited: HashSet<(usize, usize)> = HashSet::new();
                while !queue.is_empty() {
                    let path = queue.pop_front().expect("Unexpected pop failure");
                    for d in Direction::ALL.iter() {
                        if let Some((dr, dc)) = d.coor(path.position) {
                            if dr >= height || dc >= width {
                                continue;
                            }

                            if visited.contains(&(dr, dc)) {
                                continue;
                            }

                            if grid[(dr, dc)] == Tile::Crystal {
                                continue;
                            }

                            let mut next_path = path;
                            if grid[(dr, dc)] == Tile::Shelter {
                                next_path.instructions += 1;
                                next_path.position = (dr, dc);
                                solutions.push(next_path);
                            }

                            if grid[(dr, dc)] == Tile::Path {
                                next_path.instructions += 1;
                                next_path.position = (dr, dc);
                                queue.push_back(next_path);
                                visited.insert((dr, dc));
                            }
                        }
                    }
                }

                if let Some(lowest) = solutions.iter().min_by_key(|n| n.instructions) {
                    instructions.push(lowest.instructions);
                }
            }
        }

        result *= instructions.iter().sum::<usize>();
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

#[derive(Clone, Copy)]
struct Path {
    position: (usize, usize),
    instructions: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tile {
    Path,
    #[default]
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            _ => Err(format!("Invalid tile character: '{}'", c)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTS: [(&str, usize); 1] = [
        (
            "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
            48384,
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
