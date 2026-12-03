pub struct Grid {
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
