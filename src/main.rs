//! Rotating animation of barycentric interpolation over a triangle
//! Based on: Terminal is All You Need by Tsoding
//! Link: https://www.youtube.com/watch?v=hKXsGZGeOic
//! GIT: https://gist.github.com/rexim/fa2ee7351a519d4dfbcc414bde4f2400

// TODO Replace ^2 interpolation with okLAB
// TODO Improve explanation text and Algebra
// TODO add line level code explainers
// TODO Add Base, Height, and Scale as cmd arguments
// TODO factor out Triangle drawing from Rendering
// TODO add a second rendering system for Wayland (or Vulkan)


//! ## Deriving the Barycentric Coordinate for the color Interpolation
//! A triangle with (3) vertices (v1,v2,v3) each has a color associated
//! with it (v1_c,v2_c,v3_c).
//! Any position (p) within that triangle is going to be a mixture of those colors.
//! The proportion with which those colors are mixed are based on the
//! distance of (p) from (v1,v2,v3).
//! This distance of (p) from (v1,v2,v3) can be called (u1,u2,u3).
//!
//! A property of trilinear interpolations is when (p) in within the
//! boundaries of (v1,v2,v3) then
//! | u1 + u2 + u3 = 1
//!
//! We can multiply the respective distances of (p) from the colors at each of the vertices
//! to get the color at (p):
//! | v1_c*u1 + v2_c*u2 + v3_c*u3 = p_c
//! each vertex is effectively a vector so we can expand it into separate equations
//! for (x) and (y)
//! | x1*u1 + x2*u2 + x3*u3 = x
//! | y1*u1 + y2*u2 + y3*u3 = y
//!
//! Given this system of equation with (3) unknowns
//! | u1 + u2 + u3 = 1
//! | x1*u1 + x2*u2 + x3*u3 = x
//! | y1*u1 + y2*u2 + y3*u3 = y
//! We can begin to solve for (u1,u2,u3)
//!
//! Algebraically reduce it down to (2) unknowns
//! To do this, start by defining (u3) in terms of (u1,u2)
//! | u1 + u2 + u3 = 1
//! | u3 = 1 - u1 - u2
//!
//! Then substitute (u3) in the other equations
//! | x1*u1 + x2*u2 + x3*(1 - u1 - u2) = x
//! | y1*u1 + y2*u2 + y3*(1 - u1 - u2) = y
//!
//! Simplify this down over the next few steps
//! | x1*u1 + x2*u2 + x3 - x3*u1 - x3*u2 = x
//! | y1*u1 + y2*u2 + y3 - y3*u1 - y3*u2 = y
//!
//! | x1*u1 - x3*u1 + x2*u2 - x3*u2 + x3 = x
//! | y1*u1 - y3*u1 + y2*u2 - y3*u2 + y3 = y
//!
//! | x1*u1 - x3*u1 + x2*u2 - x3*u2 = x - x3
//! | y1*u1 - y3*u1 + y2*u2 - y3*u2 = y - y3
//!
//! | u1(x1 - x3) + u2(x2 - x3) = (x - x3)
//! | u1(y1 - y3) + u2(y2 - y3) = (y - y3)
//!
//! These two equations can be represented by matrices
//! | A = [(x1 - x3) (x2 - x3)]
//! |     [(y1 - y3) (y2 - y3)]
//!
//! | U = [u1]
//! |     [u2]
//!
//! | B = [(x - x3)]
//! |     [(y - y3)]
//!
//! If we multiply the matrices as such, the same equation come out.
//! | A*U = B
//!
//! In order to solve for U, multiply the inverse of A with B
//! | U = A^{-1}*B
//!
//! | A^{-1} = adjA/detA
//!
//! | adjA = [(y2 - y3) -(x2 - x3)]
//! |        [-(y1 - y3) (x1 - x3)]
//!
//! | detA = (x1 - x3)*(y2 - y3) - (x2 - x3)*(y1 - y3)
//!
//! | A^{-1} = [(y2 - y3)/detA -(x2 - x3)/detA]
//! |          [-(y1 - y3)/detA (x1 - x3)/detA]
//!
//! | u1 = (y2 - y3)*(x - x3)/detA - (x2 - x3)*(y - y3)/detA
//! | u2 = (x1 - x3)*(y - y3)/detA - (y1 - y3)*(x - x3)/detA
//! | u3 = 1 - u1 - u2
//!
//! We don't expand out the equations further as this is the simplest form for implementation.

// rustc main.rs && ./main

use std::f64::consts::PI;
use std::thread;
use std::time::Duration;

fn main() {
    // Some useful ANSI escape sequences
    const ESCAPE: &str = "\x1b[";
    const RESET: &str = "\x1b[0m";

    // DEFINE: size of the base triangle and scale multiplier
    let scale: u32 = 5;
    let base: u32 = 20 * scale;
    let height: u32 = 10 * scale;

    // DEFINE: v1_c, v2_c, v3_c
    let r1: u8 = 255;
    let g1: u8 = 0;
    let b1: u8 = 0;

    let r2: u8 = 0;
    let g2: u8 = 255;
    let b2: u8 = 0;

    let r3: u8 = 0;
    let g3: u8 = 0;
    let b3: u8 = 255;

    // current angle of rotation
    let mut angle: f64 = 0.0;
    let step: f64 = 2.0*PI/3.0;

    loop {

        // CALCULATE: (x,y) for (v1,v2,v3)
        let x1: f64 = (angle + step*0.0).cos() * base as f64*0.5 + base as f64*0.5;
        let y1: f64 = (angle + step*0.0).sin() * height as f64*0.5 + height as f64*0.5;
        let x2: f64 = (angle + step*1.0).cos() * base as f64*0.5 + base as f64*0.5;
        let y2: f64 = (angle + step*1.0).sin() * height as f64*0.5 + height as f64*0.5;
        let x3: f64 = (angle + step*2.0).cos() * base as f64*0.5 + base as f64*0.5;
        let y3: f64 = (angle + step*2.0).sin() * height as f64*0.5 + height as f64*0.5;

        let det_a: f64 = (x1 - x3)*(y2 - y3) - (x2 - x3)*(y1 - y3);

        if det_a.abs() < f64::EPSILON {
            continue;
        }

        let inv_det_a = 1.0 / det_a;

        for y in 0..=height {
            for x in 0..=base {
                // CALCULATE: Barycentric Weights
                let u1: f64 = ((y2 - y3)*(x as f64 - x3) - (x2 - x3)*(y as f64 - y3)) * inv_det_a;
                let u2: f64 = ((x1 - x3)*(y as f64 - y3) - (y1 - y3)*(x as f64 - x3)) * inv_det_a;
                let u3: f64 = 1.0 - u1 - u2;

                // Print blank space
                if !(0.0 <= u1 && u1 <= 1.0 &&
                    0.0 <= u2 && u2 <= 1.0 &&
                    0.0 <= u3 && u3 <= 1.0) {
                    print!(" ");
                    continue;
                }

                // Apply weight to colors
                let r: u8 = interpolate(u1, u2, u3, r1, r2, r3);

                let g: u8 = interpolate(u1, u2, u3, g1, g2, g3);

                let b: u8 = interpolate(u1, u2, u3, b1, b2, b3);

                // Print Triangle
                print!("{ESCAPE}38;2;{r};{g};{b}m█")
            }
            println!();
        }
        // Move cursor back to 0,0
        print!("\r{ESCAPE}{height}A");
        print!("{RESET}");

        angle += 0.01;
        thread::sleep(Duration::from_millis(16));
    }
}

fn interpolate(u1: f64, u2: f64, u3: f64, c1: u8, c2: u8, c3: u8) -> u8 {
    return (u1*(c1 as f64).powi(2)
            + u2*(c2 as f64).powi(2)
            + u3*(c3 as f64).powi(2)).sqrt().round() as u8;
}
