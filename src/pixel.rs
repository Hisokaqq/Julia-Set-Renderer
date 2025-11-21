use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Display for Pixel {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{} {} {}", self.r, self.g, self.b)
    }
}

impl Pixel {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self {r, g, b }
    }
}