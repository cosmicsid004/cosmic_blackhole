use cosmic_blackhole::*;
use macroquad::prelude::*;

struct Ray { s: State, trail: Vec<Vec2>, alive: bool }

const SCALE: f32 = 40.0;

// We measure all distances relative to the black hole's radius (rs = 1).
fn to_screen(p: Vec2) -> Vec2 {
    vec2(screen_width() / 2.0 + p.x * SCALE, screen_height() / 2.0 - p.y * SCALE)
}

fn spawn() -> Vec<Ray> {
    (-14..=14).map(|i| Ray {
        s: new_ray(-12.0, i as f64 * 0.5, 1.0, 0.0),
        trail: Vec::new(),
        alive: true
    }).collect()
}

// comapre with RK4
fn euler(s: State, h: f64) -> State {
    let k = geodesic(s);
    std::array::from_fn(|i| s[i] + h * k[i])
}

#[macroquad::main("Final")]
async fn main() {
    let mut rays = spawn();
    let mut use_rk4 = true;

    loop {
        clear_background(BLACK);
        let c = to_screen(Vec2::ZERO);
        draw_circle_lines(c.x, c.y, 1.5 * SCALE, 1.0, ORANGE);
        draw_circle(c.x, c.y, SCALE, RED);

        for ray in &mut rays {
            if ray.alive {
                ray.s = if use_rk4 { rk4(ray.s, 0.1) } else { euler(ray.s, 0.1) };
                let (r, phi) = (ray.s[0], ray.s[1]);

                // polar back to x, y
                ray.trail.push(vec2((r * phi.cos()) as f32, (r * phi.sin()) as f32));
                if r <= RS * 1.01 || r > 40.0 { ray.alive = false }
            }
            let n = ray.trail.len();
            for i in 1..n {
                let (a, b) = (to_screen(ray.trail[i - 1]), to_screen(ray.trail[i]));
                draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.9, 0.6, i as f32 / n as f32));
            }
        }

        if is_key_pressed(KeyCode::E) { use_rk4 = !use_rk4; rays = spawn(); }
        if is_key_pressed(KeyCode::R) { rays = spawn() }
        let name = if use_rk4 { "RK4" } else { "Euler" };
        draw_text(&format!("Integrator: {name}  [E] switch. [R] restart"), 20.0, 30.0, 24.0, WHITE);
        next_frame().await
    }
}