use crate::Error;

pub struct BitGrid {
    width: usize,
    height: usize,
    words_per_row: usize,
    data: Vec<u64>,
}

impl BitGrid {
    pub fn new(width: usize, height: usize) -> Self {
        let words_per_row = (width + 63) / 64;
        let data = vec![0u64; words_per_row * height];
        BitGrid {
            width,
            height,
            words_per_row,
            data,
        }
    }

    pub fn random(width: usize, height: usize, density: f64) -> Self {
        use rand::Rng;
        let mut rng = rand::rng();
        let mut grid = BitGrid::new(width, height);
        for y in 0..height {
            for x in 0..width {
                if rng.random::<f64>() < density {
                    grid.set(x, y);
                }
            }
        }
        grid
    }

    pub fn from_lines(lines: &[String]) -> Result<Self, Error> {
        let height = lines.len();
        if height == 0 {
            return Err(Error::InvalidInput);
        }
        let width = lines[0].len();
        let mut grid = BitGrid::new(width, height);
        for (y, line) in lines.iter().enumerate() {
            if line.len() != width {
                return Err(Error::InvalidInput);
            }
            for (x, c) in line.chars().enumerate() {
                match c {
                    '1' => grid.set(x, y),
                    '0' => {}
                    _ => return Err(Error::InvalidInput),
                }
            }
        }
        Ok(grid)
    }

    pub fn row_words(&self, y: usize) -> &[u64] {
        let start = y * self.words_per_row;
        &self.data[start..start + self.words_per_row]
    }

    pub fn set(&mut self, x: usize, y: usize) {
        let index = y * self.words_per_row + (x >> 6);
        let bit = x & 63;
        self.data[index] |= 1u64 << bit;
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        debug_assert!(x < self.width && y < self.height);
        debug_assert_eq!(self.data.len(), self.height * self.words_per_row);

        let index = y * self.words_per_row + (x / 64);
        let bit = x % 64;
        (self.data[index] & (1u64 << bit)) != 0
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn words_per_row(&self) -> usize {
        self.words_per_row
    }

    pub fn data(&self) -> &[u64] {
        &self.data
    }
}
