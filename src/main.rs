use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}"#;

fn conf() -> Conf {
    Conf {
        window_title: "Cosmic Blackhole - Sagittarius A*".into(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let uniforms = [
        ("camPos", UniformType::Float3),
        ("camRight", UniformType::Float3),
        ("camUp", UniformType::Float3),
        ("camFwd", UniformType::Float3),
        ("aspect", UniformType::Float1),
        ("time", UniformType::Float1),
        ("lensing", UniformType::Float1),
        ("diskOn", UniformType::Float1),
    ];

    let material = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: include_str!("shader.frag"),
        },
        MaterialParams {
            uniforms: uniforms
                .iter()
                .map(|(n, t)| UniformDesc::new(n, *t))
                .collect(),
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("shader error: {e}"));

    let (mut yaw, mut pitch, mut dist) = (0.0_f32, 0.12_f32, 22.0_f32);
    let (mut lensing, mut disk, mut auto_orbit, mut hud) = (true, true, true, true);
    let mut scale = 0.6_f32; // resolution;
    let mut last_mouse: Vec2 = mouse_position().into();
    let mut target: Option<RenderTarget> = None;

    loop {
        let mouse: Vec2 = mouse_position().into();
        if is_mouse_button_down(MouseButton::Left) {
            let d = mouse - last_mouse;
            yaw -= d.x * 0.005;
            pitch = (pitch + d.y * 0.005).clamp(-1.5, 1.5);
        }
        last_mouse = mouse;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            dist = (dist * (1.0 - 0.08 * wheel.signum())).clamp(5.0, 35.0);
        }
        if is_key_pressed(KeyCode::L) {
            lensing = !lensing;
        }
        if is_key_pressed(KeyCode::D) {
            disk = !disk;
        }
        if is_key_pressed(KeyCode::H) {
            hud = !hud;
        }
        if is_key_pressed(KeyCode::Space) {
            auto_orbit = !auto_orbit;
        }
        if is_key_pressed(KeyCode::Key1) {
            scale = 0.35;
        }
        if is_key_pressed(KeyCode::Key2) {
            scale = 0.6;
        }
        if is_key_pressed(KeyCode::Key3) {
            scale = 1.0;
        }
        if auto_orbit {
            yaw += get_frame_time() * 0.08;
        }

        let cam = vec3(
            pitch.cos() * yaw.sin(),
            pitch.sin(),
            pitch.cos() * yaw.cos(),
        ) * dist;
        let fwd = (-cam).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd);

        let w = (screen_width() * scale) as u32;
        let h = (screen_height() * scale) as u32;
        if target.as_ref().map_or(true, |t| {
            t.texture.width() as u32 != w || t.texture.height() as u32 != h
        }) {
            let t = render_target(w, h);
            t.texture.set_filter(FilterMode::Linear);
            target = Some(t);
        }
        let rt = target.as_ref().unwrap();

        material.set_uniform("camPos", cam);
        material.set_uniform("camRight", right);
        material.set_uniform("camUp", up);
        material.set_uniform("camFwd", fwd);
        material.set_uniform("aspect", screen_width() / screen_height());
        material.set_uniform("time", get_time() as f32);
        material.set_uniform("lensing", if lensing { 1.0_f32 } else { 0.0 });
        material.set_uniform("diskOn", if disk { 1.0_f32 } else { 0.0 });

        // run shader into small images
        let mut offscreen = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w as f32, h as f32));
        offscreen.render_target = Some(rt.clone());
        set_camera(&offscreen);
        gl_use_material(&material);
        draw_texture_ex(
            &Texture2D::from_rgba8(1, 1, &[255; 4]),
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w as f32, h as f32)),
                ..Default::default()
            },
        );
        gl_use_default_material();

        // stretch into window
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &rt.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );

        if hud {
            let on = |b: bool| if b { "ON" } else { "OFF" };
            draw_text(
                "SAGITTARIUS A* | Schwarzschild black hole",
                24.0,
                68.0,
                22.0,
                GRAY,
            );
            draw_text(
                &format!(
                    "[L] lensing {}  [D] disk {}  [Space] auto orbit {} [1/2/3] quality  [H] hide",
                    on(lensing),
                    on(disk),
                    on(auto_orbit)
                ),
                24.0,
                screen_height() - 24.0,
                20.0,
                LIGHTGRAY,
            );
        }
        next_frame().await
    }
}
