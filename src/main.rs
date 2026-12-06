// SPDX-License-Identifier: GPL-3.0-only
//! Host preview of the Vintner desktop. Renders a PPM after a scripted
//! interaction sequence so the whole shell can be verified without a GUI.

use vintner::{Event, Shell, WIDTH, HEIGHT};
use cider::gfx_core::colour;

fn main() {
    let mut shell = Shell::new();
    shell.boot();
    shell.handle(Event::Click(20, 30));      // focus Welcome
    shell.handle(Event::Launch { title: b"Terminal", body: colour::BLACK });
    shell.handle(Event::Click(300, 190));    // empty desktop
    for _ in 0..3 { shell.handle(Event::Tick); }

    let mut buf = vec![0u8; WIDTH * HEIGHT];
    shell.paint(|x, y, c| { if x < WIDTH && y < HEIGHT { buf[y * WIDTH + x] = c; } });

    const VGA: [(u8, u8, u8); 16] = [
        (0,0,0), (0,0,170), (0,170,0), (0,170,170),
        (170,0,0), (170,0,170), (170,85,0), (170,170,170),
        (85,85,85), (85,85,255), (85,255,85), (85,255,255),
        (255,85,85), (255,85,255), (255,255,85), (255,255,255),
    ];
    let mut out = Vec::new();
    out.extend_from_slice(format!("P6\n{} {}\n255\n", WIDTH, HEIGHT).as_bytes());
    for &i in &buf { let (r,g,b)=VGA[(i&15) as usize]; out.extend_from_slice(&[r,g,b]); }
    std::fs::write("vintner.ppm", &out).unwrap();
    println!("[vintner] desktop: {} windows, {} clicks, {} launches, {} ticks -> vintner.ppm",
             shell.window_count(), shell.clicks, shell.launches, shell.ticks);
}
