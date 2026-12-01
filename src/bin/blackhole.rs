use macroquad::prelude::*;

#[macroquad::main("blackhole")]
async fn main() {
    // Sagittarius A*
    let g = 6.67e-11_f64;
    let c = 299_792_458.0_f64;
    let mass = 8.54e36_f64;
    let rs = 2.0 * g * mass / (c * c);

    loop {
        clear_background(BLACK);
        let (cx, cy) = (screen_width() / 2.0, screen_height() / 2.0);
        draw_circle(cx, cy, 40.0, RED);
        draw_text(&format!("Sag A* rs = {:.3e} m", rs), 20.0, 30.0, 28.0, WHITE);
        next_frame().await
    }
}