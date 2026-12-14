use aoc_utils::Grid;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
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
        let lowest = min_broadcasts_for_region(&grid).ok_or("No solution found for grid")?;

        result *= lowest;
    }

    Ok(result)
}

fn compute_shelter_distances(grid: &Grid<Tile>, shelters: &Vec<(usize, usize)>) -> Grid<usize> {
    let mut dist: Grid<usize> = Grid::new(grid.width(), grid.height());
    for d in dist.iter_mut() {
        *d = usize::MAX;
    }

    let mut queue = VecDeque::new();
    for &shelter in shelters {
        dist[shelter] = 0;
        queue.push_back(shelter);
    }

    while !queue.is_empty() {
        let curr = queue.pop_front().unwrap();
        for direction in Direction::ALL {
            if let Some(neighbor) = direction.coor(curr) {
                if (grid[neighbor] == Tile::Path || grid[neighbor] == Tile::Robot)
                    && dist[neighbor] > dist[curr] + 1
                {
                    dist[neighbor] = dist[curr] + 1;
                    queue.push_back(neighbor);
                }
            }
        }
    }

    dist
}

fn heuristic(
    position: &Vec<(usize, usize)>,
    shelters: &Vec<(usize, usize)>,
    dist: &Grid<usize>,
) -> usize {
    let mut max_rem = 0;
    for &pos in position {
        if !shelters.contains(&pos) {
            max_rem = max_rem.max(dist[pos]);
        }
    }
    max_rem
}

fn step_all_robots(
    positions: &Vec<(usize, usize)>,
    d: Direction,
    grid: &Grid<Tile>,
) -> Vec<(usize, usize)> {
    let mut next_positions: Vec<(usize, usize)> = Vec::new();
    for &pos in positions {
        if let Some(candidate) = d.coor(pos) {
            if matches!(grid[candidate], Tile::Path | Tile::Shelter | Tile::Robot) {
                next_positions.push(candidate);
            } else {
                next_positions.push(pos);
            }
        } else {
            next_positions.push(pos);
        }
    }
    next_positions
}

fn min_broadcasts_for_region(grid: &Grid<Tile>) -> Option<usize> {
    let mut start_positions: Vec<(usize, usize)> = Vec::new();
    let mut shelters: Vec<(usize, usize)> = Vec::new();
    for r in 0..grid.height() {
        for c in 0..grid.width() {
            match grid[(r, c)] {
                Tile::Robot => start_positions.push((r, c)),
                Tile::Shelter => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    let dist = compute_shelter_distances(&grid, &shelters);
    if start_positions.iter().all(|pos| shelters.contains(pos)) {
        return Some(0);
    }

    // Min-heap storing Reverse((f_score, g_score, positions))
    let mut pq = BinaryHeap::new();
    let initial_h = heuristic(&start_positions, &shelters, &dist);
    pq.push(Reverse((initial_h, 0usize, start_positions.clone())));

    // Map tracking the lowest g_score seen for each state
    let mut best_g: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
    best_g.insert(start_positions, 0);

    while !pq.is_empty() {
        if let Some(Reverse((_, g, positions))) = pq.pop() {
            if g > *best_g.get(&positions).unwrap_or(&usize::MAX) {
                continue;
            }

            if positions.iter().all(|pos| shelters.contains(pos)) {
                return Some(g);
            }

            for dir in Direction::ALL {
                let next_pos = step_all_robots(&positions, dir, &grid);
                let next_g = g + 1;

                if next_g < *best_g.get(&next_pos).unwrap_or(&usize::MAX) {
                    best_g.insert(next_pos.clone(), next_g);
                    let h = heuristic(&next_pos, &shelters, &dist);
                    pq.push(Reverse((next_g + h, next_g, next_pos)));
                }
            }
        }
    }

    None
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
