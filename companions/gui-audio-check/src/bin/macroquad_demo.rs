//! 17.6 macroquad 2D loop — COMPILE-CHECKED ONLY (`cargo check`).
//! Launching needs a display; do not run this from automation.

use macroquad::prelude::*;

#[macroquad::main("demo")]
async fn main() {
    let mut x = 100.0;
    loop {
        clear_background(DARKGRAY);
        draw_circle(x, 100.0, 20.0, YELLOW);
        draw_text("moving!", 20.0, 40.0, 24.0, WHITE);
        next_frame().await;
        x = (x + 2.0) % 800.0;
    }
}
