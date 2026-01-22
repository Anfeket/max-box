#[derive(Debug)]
pub struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Rect {
    pub fn area(&self) -> usize {
        self.width * self.height
    }

    pub fn x(&self) -> usize {
        self.x
    }

    pub fn x2(&self) -> usize {
        self.x + self.width - 1
    }

    pub fn y(&self) -> usize {
        self.y
    }

    pub fn y2(&self) -> usize {
        self.y + self.height - 1
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn from_corners(x1: usize, y1: usize, x2: usize, y2: usize) -> Self {
        Rect {
            x: x1,
            y: y1,
            width: x2 - x1 + 1,
            height: y2 - y1 + 1,
        }
    }

    pub fn corners(&self) -> (usize, usize, usize, usize) {
        (
            self.x,
            self.y,
            self.x + self.width - 1,
            self.y + self.height - 1,
        )
    }
}

#[derive(Debug)]
pub enum Error {
    InvalidInput,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidInput => write!(f, "Invalid input"),
        }
    }
}
impl std::error::Error for Error {}
