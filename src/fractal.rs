use crate::complex::Complex;
use crate::image::Image;
use crate::pixel::Pixel;

pub type ColorFn = fn(usize, usize) -> Pixel;

// Grayscale with inversion
fn default_color_fn(iter: usize, max_iter: usize) -> Pixel {
    let v = 255 - (255.0 * iter as f64 / max_iter as f64) as u8;
    Pixel::new(v, v, v)
}

pub struct Fractal {
    pub width: usize,
    pub height: usize,
    pub max_iter: usize,
    pub c: Complex,
    pub zoom: f64,
    pub center: Complex,
    pub color_fn: Option<ColorFn>,
}

impl Fractal {
    pub fn render(&self) -> Image {
        let mut img = Image::new(self.width, self.height);

        let scale_x = 3.0 / self.zoom / self.width as f64;
        let scale_y = 3.0 / self.zoom / self.height as f64;

        let color_fn = self.color_fn.unwrap_or(default_color_fn);

        for y in 0..self.height {
            for x in 0..self.width {
                let zx = self.center.re + (x as f64 - self.width as f64 / 2.0) * scale_x;
                let zy = self.center.im + (y as f64 - self.height as f64 / 2.0) * scale_y;

                let z0 = Complex {re: zx, im: zy};

                let pixel_ref = img.get_mut(x, y).unwrap();

                match self.check_pixel(z0) {
                    Some(iter) => {
                        *pixel_ref = color_fn(iter, self.max_iter)
                    }
                    None => {
                        *pixel_ref = Pixel::new(0, 0, 0);
                    }
                }

            }
        }

        img
    }

    pub fn check_pixel(&self, z0: Complex) -> Option<usize> {
        let mut z = z0;
        let mut iter: usize = 0;

        while iter < self.max_iter {
            z = z * z + self.c;
            if z.mag_squared() > 4.0 { return Some(iter) }

            iter += 1;
        }
        None
    }

}

