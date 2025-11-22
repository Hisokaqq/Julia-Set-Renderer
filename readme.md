# Julia Set Renderer (Rust)

A small Rust project that generates images of the Julia Set fractal and saves them in **PPM P6** format.  
The program supports custom resolution, zoom, center position, iteration depth, and Julia constant.

## Features
- Render Julia Set fractals in grayscale
- Adjustable width, height, max iterations
- Supports custom complex constants and viewport center
- Binary **P6** output for fast writing
- Clean struct-based architecture (`Pixel`, `Image`, `Complex`, `Fractal`)

## Usage
Run with Cargo:

```bash
cargo run -- --width=600 --height=600 --max-iter=300 --zoom=1.0 --c=-0.7,0.27015 --center=0,0 --o=julia.ppm
