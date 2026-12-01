use macroquad::prelude::*;

struct Ray {
    pos: Vec2, 
    dir: Vec2,
    trail: Vec<Vec2>,
}

const SCALE: f32 = 40.0; // pixels

// We measure all distances relative to the black hole's radius (rs = 1).
fn to_screen(p: Vec2) -> Vec2 {
    vec2(screen_width() / 2.0 + p.x * SCALE, screen_height() / 2.0 - p.y * SCALE)
}

fn spawn() -> Vec<Ray> {
    (-14..=14).map(|i| Ray {
        pos: vec2(-12.0, i as f32 * 0.5),
        dir: vec2(1.0, 0.0),
        trail: Vec::new(),
    }).collect()
}

#[macroquad::main("light_ray")]
async fn main() {
    let mut rays = spawn();
    loop {
        clear_background(BLACK);
        let c = to_screen(Vec2::ZERO);
        draw_circle(c.x, c.y, SCALE, RED);

        for ray in &mut rays {
            ray.trail.push(ray.pos);
            if ray.trail.len() > 200 { ray.trail.remove(0); }
            ray.pos += ray.dir * 0.08;

            let n = ray.trail.len();
            for i in 1..n {
                let (a, b) = (to_screen(ray.trail[i - 1]), to_screen(ray.trail[i]));
                draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 1.0, 1.0, i as f32 / n as f32));
            }
        }
        if is_key_pressed(KeyCode::R) { rays = spawn(); }
        next_frame().await
    }
}