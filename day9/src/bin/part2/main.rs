use aoc_utils::Grid;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day9/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}
fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let grid: Grid<Tile> = Grid::try_from(input)?;
    let width = grid.width();
    let height = grid.height();

    let mut uf = UnionFind::new(width * height);
    let mut blocked_count = 0;

    // 1. Initialize Union-Find with pre-placed pipes and count target loop cells
    for r in 0..height {
        for c in 0..width {
            match grid[(r, c)] {
                Tile::Blocked => blocked_count += 1,
                Tile::Empty => {}
                Tile::Pipe(p) => {
                    let idx = r * width + c;
                    for d in Direction::ALL {
                        if p.connects(d)
                            && let Some((nr, nc)) = d.coor((r, c))
                            && nr < height
                            && nc < width
                            && let Tile::Pipe(np) = grid[(nr, nc)]
                            && np.connects(d.opposite())
                        {
                            uf.union(idx, nr * width + nc);
                        }
                    }
                }
            }
        }
    }

    let total_pipe_cells = width * height - blocked_count;

    // 2. Run propagation + MRV backtracking
    let solved = solve(grid, uf, total_pipe_cells).ok_or("No valid single-loop solution found")?;

    // 3. Compute final score
    let mut result = 0;
    for r in 0..height {
        for c in 0..width {
            result += solved[(r, c)].print_val() * (1 + r + c * 1000);
        }
    }
    Ok(result)
}

fn solve(mut grid: Grid<Tile>, mut uf: UnionFind, total_pipe_cells: usize) -> Option<Grid<Tile>> {
    let width = grid.width();
    let height = grid.height();

    // Phase 1: Propagate all forced moves until fixed point
    loop {
        let mut changed = false;
        for r in 0..height {
            for c in 0..width {
                if grid[(r, c)] != Tile::Empty {
                    continue;
                }

                let mask = cell_candidates(&grid, (r, c));
                match mask.count_ones() {
                    0 => return None, // Contradiction: no pipe fits here
                    1 => {
                        let idx = mask.trailing_zeros() as usize;
                        let pipe = Pipe::ALL[idx];
                        if !place_pipe(&mut grid, &mut uf, (r, c), pipe, total_pipe_cells) {
                            return None; // Closed a premature sub-loop
                        }
                        changed = true;
                    }
                    _ => {}
                }
            }
        }

        if !changed {
            break;
        }
    }

    // Phase 2: Find the empty cell with the fewest valid candidates (MRV)
    let mut best_cell: Option<((usize, usize), u8)> = None;
    for r in 0..height {
        for c in 0..width {
            if grid[(r, c)] != Tile::Empty {
                continue;
            }

            let mask = cell_candidates(&grid, (r, c));
            let count = mask.count_ones();
            if count == 0 {
                return None;
            }

            if best_cell.is_none_or(|(_, best_mask)| count < best_mask.count_ones()) {
                best_cell = Some(((r, c), mask));
                if count == 2 {
                    break;
                }
            }
        }
    }

    // Phase 3: Base case vs. Branching
    let Some((pos, mask)) = best_cell else {
        // No empty cells remain. Verify that all pipe cells belong to 1 single loop.
        for r in 0..height {
            for c in 0..width {
                if let Tile::Pipe(_) = grid[(r, c)] {
                    return if uf.component_size(r * width + c) == total_pipe_cells {
                        Some(grid)
                    } else {
                        None
                    };
                }
            }
        }
        return None;
    };

    // Try each candidate pipe on a cloned state
    for pipe in Pipe::iter_candidates(mask) {
        let mut next_grid = grid.clone();
        let mut next_uf = uf.clone();
        if place_pipe(&mut next_grid, &mut next_uf, pos, pipe, total_pipe_cells)
            && let Some(solution) = solve(next_grid, next_uf, total_pipe_cells)
        {
            return Some(solution);
        }
    }

    None
}

fn cell_candidates(grid: &Grid<Tile>, (r, c): (usize, usize)) -> u8 {
    let width = grid.width();
    let height = grid.height();
    let mut must_connect = 0;
    let mut cannot_connect = 0;

    for d in Direction::ALL {
        if let Some((x, y)) = d.coor((r, c)) {
            if x < height && y < width {
                match grid[(x, y)] {
                    Tile::Blocked => cannot_connect |= d.mask(),
                    Tile::Empty => {}
                    Tile::Pipe(p) => {
                        if p.connects(d.opposite()) {
                            must_connect |= d.mask();
                        } else {
                            cannot_connect |= d.mask();
                        }
                    }
                }
            } else {
                cannot_connect |= d.mask();
            }
        } else {
            cannot_connect |= d.mask();
        }
    }

    Pipe::candidates(must_connect, cannot_connect)
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    North = 1 << 0, // 1
    South = 1 << 1, // 2
    East = 1 << 2,  // 4
    West = 1 << 3,  // 8
}

impl Direction {
    const ALL: [Self; 4] = [Self::North, Self::South, Self::East, Self::West];

    pub const fn mask(self) -> u8 {
        self as u8
    }

    pub const fn opposite(self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }

    pub const fn coor(self, c: (usize, usize)) -> Option<(usize, usize)> {
        match self {
            Direction::North => {
                if c.0 == 0 {
                    None
                } else {
                    Some((c.0 - 1, c.1))
                }
            }
            Direction::South => Some((c.0 + 1, c.1)),
            Direction::East => Some((c.0, c.1 + 1)),
            Direction::West => {
                if c.1 == 0 {
                    None
                } else {
                    Some((c.0, c.1 - 1))
                }
            }
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pipe {
    Vertical = Direction::North.mask() | Direction::South.mask(), // '|' -> 3
    Horizontal = Direction::East.mask() | Direction::West.mask(), // '-' -> 12
    PipeF = Direction::South.mask() | Direction::East.mask(),     // 'F' -> 6
    Pipe7 = Direction::South.mask() | Direction::West.mask(),     // '7' -> 10
    PipeL = Direction::North.mask() | Direction::East.mask(),     // 'L' -> 5
    PipeJ = Direction::North.mask() | Direction::West.mask(),     // 'J' -> 9
}

impl TryFrom<char> for Pipe {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '|' => Ok(Pipe::Vertical),
            '-' => Ok(Pipe::Horizontal),
            'F' => Ok(Pipe::PipeF),
            '7' => Ok(Pipe::Pipe7),
            'L' => Ok(Pipe::PipeL),
            'J' => Ok(Pipe::PipeJ),
            _ => Err(c),
        }
    }
}

impl Pipe {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::PipeF,
        Self::Pipe7,
        Self::PipeL,
        Self::PipeJ,
    ];
    const CANDIDATE_TABLE: [[u8; 16]; 16] = Self::build_candidate_table();

    const fn build_candidate_table() -> [[u8; 16]; 16] {
        let mut table = [[0u8; 16]; 16];
        let mut must = 0u8;
        while must < 16 {
            let mut cannot = 0u8;
            while cannot < 16 {
                let mut valid_mask = 0u8;
                let mut i = 0;
                while i < Self::ALL.len() {
                    let bits = Self::ALL[i].mask();
                    if (bits & must == must) && (bits & cannot) == 0 {
                        valid_mask |= 1 << i;
                    }
                    i += 1;
                }
                table[must as usize][cannot as usize] = valid_mask;
                cannot += 1;
            }
            must += 1;
        }
        table
    }

    /// Returns a 6-bit mask of valid `Pipe::ALL` indices.
    pub const fn candidates(must_connect: u8, cannot_connect: u8) -> u8 {
        Self::CANDIDATE_TABLE[(must_connect & 0x0F) as usize][(cannot_connect & 0x0F) as usize]
    }

    /// Iterates over all `Pipe` values present in a candidate bitmask.
    pub fn iter_candidates(mut mask: u8) -> impl Iterator<Item = Self> {
        std::iter::from_fn(move || {
            if mask == 0 {
                None
            } else {
                let idx = mask.trailing_zeros() as usize;
                mask &= mask - 1; // clear lowest set bit
                Some(Self::ALL[idx])
            }
        })
    }

    pub const fn mask(self) -> u8 {
        self as u8
    }

    pub const fn connects(self, dir: Direction) -> bool {
        (self.mask()) & (dir.mask()) != 0
    }

    pub const fn print_val(self) -> usize {
        match self {
            Pipe::Vertical => 2,
            Pipe::Horizontal => 3,
            Pipe::PipeF => 5,
            Pipe::Pipe7 => 7,
            Pipe::PipeL => 11,
            Pipe::PipeJ => 13,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tile {
    #[default]
    Empty,
    Blocked,
    Pipe(Pipe),
}

impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Tile::Empty),
            '#' => Ok(Tile::Blocked),
            _ => Pipe::try_from(c).map(Tile::Pipe),
        }
    }
}

impl Tile {
    pub const fn print_val(self) -> usize {
        match self {
            Tile::Pipe(p) => p.print_val(),
            _ => 0,
        }
    }
}
#[derive(Clone)]
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]]; // path halving
            x = self.parent[x];
        }
        x
    }

    /// Unions `a` and `b`. Returns `true` if they were in different sets,
    /// or `false` if they were already connected (meaning a loop just closed).
    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut root_a = self.find(a);
        let mut root_b = self.find(b);
        if root_a == root_b {
            return false;
        }
        if self.size[root_a] < self.size[root_b] {
            std::mem::swap(&mut root_a, &mut root_b);
        }
        self.parent[root_b] = root_a;
        self.size[root_a] += self.size[root_b];
        true
    }

    fn component_size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}

fn place_pipe(
    grid: &mut Grid<Tile>,
    uf: &mut UnionFind,
    (r, c): (usize, usize),
    pipe: Pipe,
    total_pipe_cells: usize,
) -> bool {
    let width = grid.width();
    let height = grid.height();
    let idx = r * width + c;
    grid[(r, c)] = Tile::Pipe(pipe);

    for d in Direction::ALL {
        if !pipe.connects(d) {
            continue;
        }
        if let Some((nr, nc)) = d.coor((r, c))
            && nr < height
            && nc < width
            && let Tile::Pipe(_) = grid[(nr, nc)]
        {
            let n_idx = nr * width + nc;
            if !uf.union(idx, n_idx) && uf.component_size(idx) < total_pipe_cells {
                return false;
            }
        }
    }
    true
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
            662985,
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
            2663193,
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
