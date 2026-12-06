// BlocoCraft - protótipo de jogo de blocos (voxel sandbox) em Rust + macroquad.
// Controles de toque:
//   - Joystick (lado esquerdo da tela): andar
//   - Arrastar no lado direito: olhar em volta
//   - Toque rápido no lado direito: quebrar ou colocar bloco (conforme o modo)
//   - Botões: PULAR, MODO (quebrar/colocar), BLOCO (trocar tipo de bloco)
// Teste no PC: WASD + espaço + setas + Q (modo) + E (bloco) + Enter (ação)

use macroquad::prelude::*;
use std::collections::HashMap;

const W: usize = 32;
const D: usize = 32;
const H: usize = 24;
const EYE: f32 = 1.62;
const PLAYER_H: f32 = 1.75;
const RADIUS: f32 = 0.3;
const DRAW_DIST: f32 = 26.0;

fn conf() -> Conf {
    Conf {
        window_title: "BlocoCraft".to_owned(),
        high_dpi: true,
        ..Default::default()
    }
}

// ---------------------------------------------------------------- mundo

struct World {
    blocks: Vec<u8>,
    visible: Vec<(Vec3, Color)>,
}

impl World {
    fn idx(x: usize, y: usize, z: usize) -> usize {
        (y * D + z) * W + x
    }

    fn new() -> Self {
        let mut blocks = vec![0u8; W * D * H];
        for x in 0..W {
            for z in 0..D {
                let fx = x as f32;
                let fz = z as f32;
                let h = 8.0
                    + (fx * 0.30).sin() * 2.0
                    + (fz * 0.25).cos() * 2.0
                    + ((fx + fz) * 0.15).sin() * 3.0;
                let h = (h as i32).clamp(2, H as i32 - 6) as usize;
                for y in 0..=h {
                    let t = if y == h {
                        1 // grama
                    } else if y + 3 >= h {
                        2 // terra
                    } else {
                        3 // pedra
                    };
                    blocks[Self::idx(x, y, z)] = t;
                }
            }
        }
        let mut w = World { blocks, visible: vec![] };
        w.rebuild();
        w
    }

    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if y < 0 {
            return 3; // chão infinito embaixo
        }
        if x < 0 || z < 0 || y >= H as i32 || x >= W as i32 || z >= D as i32 {
            return 0;
        }
        self.blocks[Self::idx(x as usize, y as usize, z as usize)]
    }

    fn set(&mut self, x: i32, y: i32, z: i32, t: u8) {
        if x < 0 || y < 1 || z < 0 || y >= H as i32 || x >= W as i32 || z >= D as i32 {
            return;
        }
        self.blocks[Self::idx(x as usize, y as usize, z as usize)] = t;
        self.rebuild();
    }

    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.get(x, y, z) != 0
    }

    // Guarda só os blocos que têm pelo menos uma face exposta.
    fn rebuild(&mut self) {
        self.visible.clear();
        for y in 0..H as i32 {
            for z in 0..D as i32 {
                for x in 0..W as i32 {
                    let t = self.get(x, y, z);
                    if t == 0 {
                        continue;
                    }
                    let exposed = !self.solid(x + 1, y, z)
                        || !self.solid(x - 1, y, z)
                        || !self.solid(x, y + 1, z)
                        || (y > 0 && !self.solid(x, y - 1, z))
                        || !self.solid(x, y, z + 1)
                        || !self.solid(x, y, z - 1);
                    if exposed {
                        let c = block_color(t, x, y, z);
                        self.visible
                            .push((vec3(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), c));
                    }
                }
            }
        }
    }
}

fn block_color(t: u8, x: i32, y: i32, z: i32) -> Color {
    let base = match t {
        1 => (0.33, 0.68, 0.25),
        2 => (0.50, 0.34, 0.20),
        3 => (0.50, 0.50, 0.52),
        _ => (0.72, 0.55, 0.30), // madeira/tábua
    };
    // pequena variação por posição para dar textura
    let n = ((x * 73856093) ^ (y * 19349663) ^ (z * 83492791)).rem_euclid(100) as f32 / 100.0;
    let k = 0.88 + 0.12 * n;
    Color::new(base.0 * k, base.1 * k, base.2 * k, 1.0)
}

// ---------------------------------------------------------------- jogador

struct Player {
    pos: Vec3, // pés
    vel_y: f32,
    on_ground: bool,
    yaw: f32,
    pitch: f32,
}

impl Player {
    fn front(&self) -> Vec3 {
        vec3(
            self.pitch.cos() * self.yaw.cos(),
            self.pitch.sin(),
            self.pitch.cos() * self.yaw.sin(),
        )
    }

    fn eye(&self) -> Vec3 {
        self.pos + vec3(0.0, EYE, 0.0)
    }

    fn collides(&self, w: &World, p: Vec3) -> bool {
        for dy in [0.05, 0.9, PLAYER_H - 0.05] {
            for (ox, oz) in [(-RADIUS, -RADIUS), (RADIUS, -RADIUS), (-RADIUS, RADIUS), (RADIUS, RADIUS)] {
                let x = (p.x + ox).floor() as i32;
                let y = (p.y + dy).floor() as i32;
                let z = (p.z + oz).floor() as i32;
                if w.solid(x, y, z) {
                    return true;
                }
            }
        }
        false
    }

    fn update(&mut self, w: &World, mv: Vec2, jump: bool, dt: f32) {
        let fwd = vec3(self.yaw.cos(), 0.0, self.yaw.sin());
        let right = vec3(-self.yaw.sin(), 0.0, self.yaw.cos());
        let speed = 4.5;
        let delta = (fwd * mv.y + right * mv.x) * speed * dt;

        let nx = self.pos + vec3(delta.x, 0.0, 0.0);
        if !self.collides(w, nx) {
            self.pos = nx;
        }
        let nz = self.pos + vec3(0.0, 0.0, delta.z);
        if !self.collides(w, nz) {
            self.pos = nz;
        }

        if jump && self.on_ground {
            self.vel_y = 8.0;
            self.on_ground = false;
        }
        self.vel_y -= 24.0 * dt;
        let ny = self.pos + vec3(0.0, self.vel_y * dt, 0.0);
        if self.collides(w, ny) {
            if self.vel_y < 0.0 {
                self.on_ground = true;
            }
            self.vel_y = 0.0;
        } else {
            self.pos = ny;
            self.on_ground = false;
        }
        if self.pos.y < -20.0 {
            self.pos = vec3(W as f32 / 2.0, H as f32, D as f32 / 2.0);
            self.vel_y = 0.0;
        }
    }
}

// Raio: devolve (bloco atingido, célula vazia anterior)
fn raycast(w: &World, origin: Vec3, dir: Vec3) -> Option<((i32, i32, i32), (i32, i32, i32))> {
    let mut prev = (origin.x.floor() as i32, origin.y.floor() as i32, origin.z.floor() as i32);
    let mut t = 0.0;
    while t < 6.0 {
        let p = origin + dir * t;
        let c = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if w.solid(c.0, c.1, c.2) {
            return Some((c, prev));
        }
        prev = c;
        t += 0.04;
    }
    None
}

// ---------------------------------------------------------------- toque

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Joy,
    Look,
    Button,
}

struct Track {
    role: Role,
    start: Vec2,
    last: Vec2,
    t0: f64,
    moved: f32,
}

fn in_rect(p: Vec2, r: Rect) -> bool {
    r.contains(p)
}

#[macroquad::main(conf)]
async fn main() {
    let mut world = World::new();
    let mut player = Player {
        pos: vec3(W as f32 / 2.0, H as f32, D as f32 / 2.0),
        vel_y: 0.0,
        on_ground: false,
        yaw: 0.8,
        pitch: -0.3,
    };

    let mut place_mode = false;
    let mut selected: u8 = 1;
    let mut tracks: HashMap<u64, Track> = HashMap::new();

    loop {
        let dt = get_frame_time().min(0.05);
        let sw = screen_width();
        let sh = screen_height();
        let s = sh / 720.0;

        // layout da interface
        let joy_c = vec2(170.0 * s, sh - 170.0 * s);
        let joy_r = 110.0 * s;
        let btn_jump = Rect::new(sw - 190.0 * s, sh - 190.0 * s, 150.0 * s, 150.0 * s);
        let btn_mode = Rect::new(sw - 300.0 * s, 20.0 * s, 130.0 * s, 80.0 * s);
        let btn_block = Rect::new(sw - 150.0 * s, 20.0 * s, 130.0 * s, 80.0 * s);

        let mut mv = Vec2::ZERO;
        let mut jump = false;
        let mut do_action = false;

        // ---- entrada por toque
        for t in touches() {
            match t.phase {
                TouchPhase::Started => {
                    let role = if in_rect(t.position, btn_jump) {
                        jump = true;
                        Role::Button
                    } else if in_rect(t.position, btn_mode) {
                        place_mode = !place_mode;
                        Role::Button
                    } else if in_rect(t.position, btn_block) {
                        selected = if selected >= 4 { 1 } else { selected + 1 };
                        Role::Button
                    } else if t.position.x < sw * 0.4 && t.position.y > sh * 0.35 {
                        Role::Joy
                    } else {
                        Role::Look
                    };
                    tracks.insert(
                        t.id,
                        Track { role, start: t.position, last: t.position, t0: get_time(), moved: 0.0 },
                    );
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some(tr) = tracks.get_mut(&t.id) {
                        match tr.role {
                            Role::Joy => {
                                let v = (t.position - joy_c) / joy_r;
                                let v = if v.length() > 1.0 { v.normalize() } else { v };
                                mv = vec2(v.x, -v.y);
                            }
                            Role::Look => {
                                let d = t.position - tr.last;
                                player.yaw += d.x * 0.006;
                                player.pitch = (player.pitch - d.y * 0.006).clamp(-1.5, 1.5);
                                tr.moved += d.length();
                            }
                            Role::Button => {
                                if in_rect(t.position, btn_jump) {
                                    jump = true;
                                }
                            }
                        }
                        tr.last = t.position;
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if let Some(tr) = tracks.remove(&t.id) {
                        if tr.role == Role::Look
                            && tr.moved < 15.0 * s
                            && get_time() - tr.t0 < 0.3
                            && t.phase == TouchPhase::Ended
                        {
                            do_action = true;
                        }
                    }
                }
            }
        }

        // ---- entrada de teclado (para testar no PC)
        if is_key_down(KeyCode::W) { mv.y += 1.0; }
        if is_key_down(KeyCode::S) { mv.y -= 1.0; }
        if is_key_down(KeyCode::D) { mv.x += 1.0; }
        if is_key_down(KeyCode::A) { mv.x -= 1.0; }
        if is_key_down(KeyCode::Space) { jump = true; }
        if is_key_down(KeyCode::Left) { player.yaw -= 2.0 * dt; }
        if is_key_down(KeyCode::Right) { player.yaw += 2.0 * dt; }
        if is_key_down(KeyCode::Up) { player.pitch = (player.pitch + 1.5 * dt).min(1.5); }
        if is_key_down(KeyCode::Down) { player.pitch = (player.pitch - 1.5 * dt).max(-1.5); }
        if is_key_pressed(KeyCode::Q) { place_mode = !place_mode; }
        if is_key_pressed(KeyCode::E) { selected = if selected >= 4 { 1 } else { selected + 1 }; }
        if is_key_pressed(KeyCode::Enter) { do_action = true; }
        if mv.length() > 1.0 { mv = mv.normalize(); }

        // ---- lógica
        player.update(&world, mv, jump, dt);
        let front = player.front();
        let hit = raycast(&world, player.eye(), front);

        if do_action {
            if let Some((b, prev)) = hit {
                if !place_mode {
                    world.set(b.0, b.1, b.2, 0);
                } else {
                    let px = player.pos.x.floor() as i32;
                    let pz = player.pos.z.floor() as i32;
                    let y0 = player.pos.y.floor() as i32;
                    let y1 = (player.pos.y + PLAYER_H).floor() as i32;
                    let inside = prev.0 == px && prev.2 == pz && prev.1 >= y0 && prev.1 <= y1;
                    if !inside {
                        world.set(prev.0, prev.1, prev.2, selected);
                    }
                }
            }
        }

        // ---- desenho 3D
        clear_background(Color::new(0.53, 0.78, 0.95, 1.0));
        let eye = player.eye();
        set_camera(&Camera3D {
            position: eye,
            target: eye + front,
            up: vec3(0.0, 1.0, 0.0),
            fovy: 70.0_f32.to_radians(),
            ..Default::default()
        });

        let max2 = DRAW_DIST * DRAW_DIST;
        for (p, c) in &world.visible {
            let d = *p - eye;
            if d.length_squared() > max2 || d.dot(front) < -1.5 {
                continue;
            }
            draw_cube(*p, vec3(1.0, 1.0, 1.0), None, *c);
        }
        if let Some((b, _)) = hit {
            draw_cube_wires(
                vec3(b.0 as f32 + 0.5, b.1 as f32 + 0.5, b.2 as f32 + 0.5),
                vec3(1.01, 1.01, 1.01),
                BLACK,
            );
        }

        // ---- interface 2D
        set_default_camera();
        draw_circle(joy_c.x, joy_c.y, joy_r, Color::new(1.0, 1.0, 1.0, 0.15));
        draw_circle(
            joy_c.x + mv.x * joy_r * 0.6,
            joy_c.y - mv.y * joy_r * 0.6,
            joy_r * 0.35,
            Color::new(1.0, 1.0, 1.0, 0.35),
        );
        let btn = |r: Rect, label: &str| {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, WHITE);
            let fs = 30.0 * s;
            let m = measure_text(label, None, fs as u16, 1.0);
            draw_text(label, r.x + (r.w - m.width) / 2.0, r.y + (r.h + m.height) / 2.0, fs, WHITE);
        };
        btn(btn_jump, "PULAR");
        btn(btn_mode, if place_mode { "COLOCAR" } else { "QUEBRAR" });
        btn(btn_block, "BLOCO");

        // bloco selecionado
        let sel_c = block_color(selected, 0, 0, 0);
        draw_rectangle(sw - 150.0 * s, 110.0 * s, 130.0 * s, 40.0 * s, sel_c);
        draw_rectangle_lines(sw - 150.0 * s, 110.0 * s, 130.0 * s, 40.0 * s, 3.0, WHITE);

        // mira
        let (cx, cy) = (sw / 2.0, sh / 2.0);
        draw_line(cx - 12.0, cy, cx + 12.0, cy, 2.0, WHITE);
        draw_line(cx, cy - 12.0, cx, cy + 12.0, 2.0, WHITE);

        draw_text(&format!("FPS: {}", get_fps()), 20.0, 40.0, 32.0 * s, WHITE);

        next_frame().await
    }
}
