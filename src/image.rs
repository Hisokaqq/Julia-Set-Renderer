use crate::pixel::Pixel;

pub struct Image {
    pub width: usize,
    pub height: usize,
    pub data: Vec<Pixel>,
}
impl Image {
    pub fn new(w: usize, h: usize) -> Image {
        let p = Pixel { r: 0, g: 0, b: 0};
        Image { width: w, height: h, data: vec![p; w * h]}
    }

    #[allow(dead_code)]
    pub fn get(&self, x: usize, y: usize) -> Option<&Pixel> {
        self.data.get(self.width * y + x)
    }

    #[allow(dead_code)]
    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Pixel> {
        self.data.get_mut(self.width * y + x)
    }

    pub fn get_black_pixel_count(&self) -> u32 {
        self.data
            .iter()
            .filter(|p| p.r == 0 && p.g == 0 && p.b == 0)
            .count() as u32
    }
}


fn main() {}
