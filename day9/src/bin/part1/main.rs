use aoc_utils::Grid;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("day9/input.txt")?;
    let result = execute(contents.trim())?;
    println!("Result {}", result);
    Ok(())
}

fn execute(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mut result = 0;
    let mut grid: Grid<Tile> = Grid::try_from(input)?;
    let width = grid.width();
    let height = grid.height();

    loop {
        let mut changed = false;
        for r in 0..height {
            for c in 0..width {
                if grid[(r, c)] != Tile::Empty {
                    continue;
                }

                let mut cannot_connect = 0;
                let mut must_connect = 0;
                for d in Direction::ALL {
                    if let Some((x, y)) = d.coor((r, c)) {
                        if x < height && y < width {
                            let tile = grid[(x, y)];
                            match tile {
                                Tile::Blocked => {
                                    cannot_connect |= d.mask();
                                }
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

                if let Some(p) = Pipe::unique_candidate(must_connect, cannot_connect) {
                    grid[(r, c)] = Tile::Pipe(p);
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }

    for r in 0..height {
        for c in 0..width {
            let tile = grid[(r, c)];
            result += tile.print_val() * (1 + r + c * 1000);
        }
    }
    Ok(result)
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
    const CANDIDATE_TABLE: [[Option<Self>; 16]; 16] = Self::build_candidate_table();

    const fn build_candidate_table() -> [[Option<Self>; 16]; 16] {
        let mut table = [[None; 16]; 16];
        let mut must = 0u8;
        while must < 16 {
            let mut cannot = 0u8;
            while cannot < 16 {
                let mut found = None;
                let mut count = 0;
                let mut i = 0;
                while i < Self::ALL.len() {
                    let p = Self::ALL[i];
                    let bits = p.mask();
                    if (bits & must == must) && (bits & cannot) == 0 {
                        found = Some(p);
                        count += 1;
                    }
                    i += 1;
                }
                if count == 1 {
                    table[must as usize][cannot as usize] = found;
                }
                cannot += 1;
            }
            must += 1;
        }
        table
    }

    pub const fn unique_candidate(must_connect: u8, cannot_connect: u8) -> Option<Self> {
        Self::CANDIDATE_TABLE[(must_connect & 0x0F) as usize][(cannot_connect & 0x0F) as usize]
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
