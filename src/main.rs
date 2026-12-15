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
