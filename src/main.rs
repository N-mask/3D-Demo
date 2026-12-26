use std::f32::consts::PI;

use macroquad::prelude::*;
struct GameUI {
    font_size: f32,
    pitch: f32, // Angle from Z axis
    yaw: f32,   // Angle from X axis
    position: Vec3,
    forward: Vec3,
    right: Vec3,
    font_color: Color,
}
impl GameUI {
    fn new() -> GameUI {
        Self {
            font_size: 0.,
            font_color: Color::default(),
            position: vec3(10 as f32, 10 as f32, 10 as f32),
            pitch: 0.,
            yaw: 0.,
            forward: vec3(0., 0., 1.),
            right: vec3(1., 0., 0.),
        }
    }
    fn compute_font(&mut self) {
        self.font_size = screen_width()*10.  / screen_height();
    }
    fn set_color_font(&mut self, color: Color) {
        self.font_color = color;
    }
}
#[macroquad::main("3D camera demo")]
/*
 *Start window -> Select number of mines -> Start game
 */
async fn main() {
    let mut ui: GameUI = GameUI::new();
    ui.compute_font();
    ui.set_color_font(RED);
    loop {
        clear_background(BLACK);
        draw_title_screen(&mut ui);
        if is_key_down(KeyCode::Escape) {
            break;
        }
        next_frame().await;
    }
    println!("Exited");
}

fn draw_title_screen(ui: &mut GameUI) {
    animate(ui);
    set_default_camera();
    draw_text(
        "3D FP Camera",
        screen_width() / 2. - ui.font_size * 2.,
        ui.font_size * (1.1),
        ui.font_size * 2.,
        ui.font_color,
    );
    draw_text(
        format!("pitch:{:.2} yaw:{:.2}", ui.pitch / PI, ui.yaw / PI),
        0.,
        20.,
        20.,
        WHITE,
    );
}

fn animate(g3d: &mut GameUI) {
    set_camera(&Camera3D {
        position: g3d.position,
        up: vec3(0., 1., 0.),
        target: g3d.forward + g3d.position,
        ..Default::default()
    });
    g3d.forward = vec3(
        g3d.yaw.sin(),
        g3d.pitch.sin(),
        g3d.yaw.cos() * g3d.pitch.cos(),
    )
    .normalize();
    g3d.right = g3d.forward.cross(vec3(0., 1., 0.));
    if is_any_key_down() {
        if is_key_down(KeyCode::Q) {
            g3d.yaw += 0.04 * PI;
        }
        if is_key_down(KeyCode::E) {
            g3d.yaw -= 0.04 * PI;
        }

        if is_key_down(KeyCode::W) {
            g3d.position += g3d.forward;
        }
        if is_key_down(KeyCode::S) {
            g3d.position -= g3d.forward;
        }
        if is_key_down(KeyCode::A) {
            g3d.position -= g3d.right;
        }
        if is_key_down(KeyCode::D) {
            g3d.position += g3d.right;
        }
        if is_key_down(KeyCode::LeftShift) {
            g3d.position -= vec3(0., 1., 0.);
        }
        if is_key_down(KeyCode::Space) {
            g3d.position += vec3(0., 1., 0.);
        }
    }
    if is_mouse_button_down(MouseButton::Left) {
        let del = mouse_delta_position();
        g3d.yaw += del.x;
        g3d.pitch += del.y;
    }
    draw_cube(
        vec3(0., 0., 0.),
        vec3(5., 5., 5.),
        Option::Some(&Texture2D::empty()),
        GRAY,
    );
    draw_grid(500, 3., RED, WHITE);
}
