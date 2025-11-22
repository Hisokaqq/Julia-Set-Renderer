use std::env;
use std::process::exit;

mod pixel;
mod image;
mod complex;
mod fractal;
mod client;


use crate::client::parse_args;
use crate::client::save_ppm;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        println!(
            "USAGE: julia [OPTION]

Options:
 --width=INT        width of the image in pixels (required)
 --height=INT       height of the image in pixels (required)
 --o=FILE           filename where the image will be saved (PPM P6 format, default: julia.ppm)
 --max-iter=INT     maximum number of iterations used to determine escape (default: 300)
 --c=REAL,REAL      coordinates of the center point in the complex plane (default: -0.7,0.27015)
 --center=REAL,REAL coordinates of the center point in the complex plane (default: 0.0,0.0)
 --zoom=FLOAT       magnification factor for the fractal view (default: 1.0)"
        );

        exit(1);
    }

    let (fractal, filename) = match parse_args(args) {
        Ok(v) => v,
        Err(msg) => {
            println!("{}", msg);
            exit(1);
        }
    };

    let img = fractal.render();
    let black = img.get_black_pixel_count();

    if let Err(e) = save_ppm(&img, &filename, "P6") {
        println!("{}", e);
        exit(1);
    }

    println!("Julia set saved to {} (pixel check: {})", filename, black);
}
