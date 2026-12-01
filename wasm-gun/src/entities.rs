use macroquad::prelude::*;

pub struct Player {
    pub pos: Vec2,
    pub aim_dir: Vec2,
    pub radius: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub fire_cooldown: f32,
    pub hurt_timer: f32,
    pub fire_rate_lv: i32,
    pub power_lv: i32,
}

impl Player {
    pub fn new(pos: Vec2) -> Self {
        Self {
            pos,
            aim_dir: vec2(1.0, 0.0),
            radius: 20.0,
            hp: 100,
            max_hp: 100,
            fire_cooldown: 0.0,
            hurt_timer: 0.0,
            fire_rate_lv: 1,
            power_lv: 1,
        }
    }

    pub fn current_cooldown(&self) -> f32 {
        // Starts at 0.24s and gets faster each level (down to 0.06s)
        (0.24 * 0.82_f32.powi(self.fire_rate_lv - 1)).max(0.06)
    }

    pub fn bullet_damage(&self) -> i32 {
        self.power_lv
    }

    pub fn bullet_radius(&self) -> f32 {
        (4.5 + (self.power_lv - 1) as f32 * 1.2).min(11.0)
    }
}

pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub damage: i32,
    pub life: f32,
}

pub struct Zombie {
    pub pos: Vec2,
    pub speed: f32,
    pub radius: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub is_runner: bool,
}

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
    pub radius: f32,
}
