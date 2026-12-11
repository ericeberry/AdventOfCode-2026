use aoc_utils::Grid;
use std::collections::{BTreeSet, HashSet};
use std::{collections::VecDeque, fs};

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

        let path = Path {
            positions: BTreeSet::new(),
            steps: 0,
        };
        let mut queue: VecDeque<Path> = VecDeque::from([path]);
        for r in 0..height {
            for c in 0..width {
                if grid[(r, c)] != Tile::Robot {
                    continue;
                }

                let path = queue.front_mut().expect("Unexpected front failure");
                path.positions.insert((r, c));
            }
        }

        let path = queue.front().expect("Unexpected front failure");
        let mut visited: HashSet<BTreeSet<(usize, usize)>> =
            HashSet::from([path.positions.clone()]);
        let mut lowest: Option<usize> = None;
        'outer: while !queue.is_empty() {
            let path = queue.pop_front().expect("Unexpected pop failure");
            for d in Direction::ALL.iter() {
                let mut new_positions: BTreeSet<(usize, usize)> = BTreeSet::new();
                for p in &path.positions {
                    let new_position: (usize, usize);
                    if let Some((dr, dc)) = d.coor(*p) {
                        if dr >= height || dc >= width || grid[(dr, dc)] == Tile::Crystal {
                            new_position = *p;
                        } else {
                            new_position = (dr, dc);
                        }
                    } else {
                        new_position = *p;
                    }

                    new_positions.insert(new_position);
                }

                if !visited.insert(new_positions.clone()) {
                    continue;
                }

                let new_path = Path {
                    positions: new_positions,
                    steps: path.steps + 1,
                };
                if new_path.positions.iter().all(|&p| grid[p] == Tile::Shelter) {
                    lowest = Some(new_path.steps);
                    break 'outer;
                } else {
                    queue.push_back(new_path);
                }
            }
        }

        result *= lowest.ok_or("No solution found for grid")?;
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

#[derive(Clone)]
struct Path {
    positions: BTreeSet<(usize, usize)>,
    steps: usize,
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
    const TESTS: [(&str, usize); 1] = [(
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
        11424,
    )];

    #[test]
    fn test_execute() -> Result<(), Box<dyn std::error::Error>> {
        for (i, &(grid, expected)) in TESTS.iter().enumerate() {
            assert_eq!(execute(grid)?, expected, "failed on test: {i}")
        }

        Ok(())
    }
}
