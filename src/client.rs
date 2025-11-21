use std::{fs, io};
use std::fs::File;
use std::io::Write;
use crate::image::Image;

// implement the parse_args() function here

// client.rs
use crate::complex::Complex;
use crate::fractal::Fractal;

pub fn parse_args(args: Vec<String>) -> Result<(Fractal, String), String> {
    let mut width: Option<usize> = None;
    let mut height: Option<usize> = None;
    let mut max_iter: usize = 300;
    let mut c: Complex = Complex { re: -0.7, im: 0.27015 };
    let mut center: Complex = Complex { re: 0.0, im: 0.0 };
    let mut zoom: f64 = 1.0;
    let mut output: String = "julia.ppm".to_string();

    let mut i = 1usize;
    while i < args.len() {
        let a = &args[i];

        let (key, val_opt): (&str, Option<String>) = if let Some(eq_pos) = a.find('=') {
            (&a[..eq_pos], Some(a[eq_pos + 1..].to_string()))
        } else {
            (a.as_str(), None)
        };

        let mut take_val = |i_ref: &mut usize| -> Result<String, String> {
            if let Some(v) = val_opt.clone() {
                Ok(v)
            } else {
                *i_ref += 1;
                if *i_ref >= args.len() {
                    Ok(String::new()) 
                } else {
                    Ok(args[*i_ref].clone())
                }
            }
        };

        match key {
            "--width" => {
                let v = take_val(&mut i)?;
                width = v.parse::<usize>().ok();
                if width.is_none() {
                    return Err("Invalid width".to_string());
                }
            }
            "--height" => {
                let v = take_val(&mut i)?;
                height = v.parse::<usize>().ok();
                if height.is_none() {
                    return Err("Invalid height".to_string());
                }
            }
            "--max-iter" => {
                let v = take_val(&mut i)?;
                max_iter = v.parse::<usize>().map_err(|_| "Invalid max-iter".to_string())?;
            }
            "--zoom" => {
                let v = take_val(&mut i)?;
                zoom = v.parse::<f64>().map_err(|_| "Invalid zoom".to_string())?;
            }
            "--c" => {
                let v = take_val(&mut i)?;
                let parts: Vec<&str> = v.split(',').collect();
                if parts.len() != 2 {
                    return Err("Invalid format for --c. Use --c re,im".to_string());
                }
                let re = parts[0]
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "Invalid real part for --c".to_string())?;
                let im = parts[1]
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "Invalid imaginary part for --c".to_string())?;
                c = Complex { re, im };
            }
            "--center" => {
                let v = take_val(&mut i)?;
                let parts: Vec<&str> = v.split(',').collect();
                if parts.len() != 2 {
                    return Err("Invalid format for --center. Use --center re,im".to_string());
                }
                let re = parts[0]
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "Invalid real part for --center".to_string())?;
                let im = parts[1]
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "Invalid imaginary part for --center".to_string())?;
                center = Complex { re, im };
            }
            "--o" => {
                let v = take_val(&mut i)?;
                output = v;
            }

            other => return Err(format!("Unknown argument: {}", other)),
        }

        i += 1;
    }

    let width = width.ok_or_else(|| "Invalid width".to_string())?;
    let height = height.ok_or_else(|| "Invalid height".to_string())?;

    let fractal = Fractal {
        width,
        height,
        max_iter,
        c,
        zoom,
        center,
        color_fn: None,
    };

    Ok((fractal, output))
}


#[allow(dead_code)]
pub fn save_ppm_p6(image: &Image, filename: &str) -> io::Result<()> {
    let mut file = File::create(filename)?;

    // P6 header (binary PPM)
    // Format:
    // P6
    // <width> <height>
    // 255
    // <newline>
    writeln!(file, "P6")?;
    writeln!(file, "{} {}", image.width, image.height)?;
    writeln!(file, "255")?;

    // Write raw RGB bytes row by row
    for p in &image.data {
        file.write_all(&[p.r, p.g, p.b])?;
    }

    Ok(())
}


// do not change code below
pub fn save_ppm(image: &Image, filename: &str, format: &str) -> std::io::Result<()> {
    if format == "P3" {
        save_ppm_p3(image, filename)
    } else if format == "P6" {
        save_ppm_p6(image, filename)
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Unsupported PPM format"))
    }
}

#[allow(dead_code)]
pub fn save_ppm_p3(image: &Image, filename: &str) -> std::io::Result<()> {
let mut s = String::new();
    s.push_str(&format!("P3\n{} {}\n255\n", image.width, image.height));

    for y in 0..image.height {
        for x in 0..image.width {
            let pixel = image.get(x, y).unwrap();
            s.push_str(&format!("{}\n", pixel));
        }
    }

    fs::write(filename, s)?;

    Ok(())
}


