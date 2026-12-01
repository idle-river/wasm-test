use macroquad::prelude::*;

pub struct ControlState {
    pub move_vec: Vec2,
    pub aim_dir: Option<Vec2>,
    pub firing: bool,
    pub left_stick: Option<(Vec2, Vec2)>,
    pub right_stick: Option<(Vec2, Vec2)>,
}

pub struct AdaptiveInput {
    pub touch_mode: bool,
    left_touch_id: Option<u64>,
    left_origin: Vec2,
    right_touch_id: Option<u64>,
    right_origin: Vec2,
}

impl AdaptiveInput {
    pub fn new() -> Self {
        Self {
            touch_mode: false,
            left_touch_id: None,
            left_origin: Vec2::ZERO,
            right_touch_id: None,
            right_origin: Vec2::ZERO,
        }
    }

    pub fn update(&mut self, player_pos: Vec2, blocked_rects: &[Rect]) -> ControlState {
        let active_touches = touches();

        if !active_touches.is_empty() {
            self.touch_mode = true;
        } else if get_last_key_pressed().is_some() || is_mouse_button_down(MouseButton::Left) {
            self.touch_mode = false;
        }

        if self.touch_mode {
            self.update_touch(&active_touches, blocked_rects)
        } else {
            self.update_pc(player_pos, blocked_rects)
        }
    }

    fn update_pc(&self, player_pos: Vec2, blocked_rects: &[Rect]) -> ControlState {
        let mut move_vec = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            move_vec.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            move_vec.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            move_vec.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            move_vec.x += 1.0;
        }

        let mouse: Vec2 = mouse_position().into();
        let on_ui = blocked_rects.iter().any(|r| r.contains(mouse));

        let to_mouse = mouse - player_pos;
        let aim_dir = if to_mouse.length_squared() > 1.0 {
            Some(to_mouse.normalize())
        } else {
            None
        };

        let firing = (!on_ui && is_mouse_button_down(MouseButton::Left)) || is_key_down(KeyCode::Space);

        ControlState {
            move_vec: move_vec.normalize_or_zero(),
            aim_dir,
            firing,
            left_stick: None,
            right_stick: None,
        }
    }

    fn update_touch(&mut self, active_touches: &[Touch], blocked_rects: &[Rect]) -> ControlState {
        let half_w = screen_width() * 0.5;
        let max_radius = 65.0;

        if let Some(id) = self.left_touch_id {
            if !active_touches.iter().any(|t| t.id == id && t.phase != TouchPhase::Ended && t.phase != TouchPhase::Cancelled) {
                self.left_touch_id = None;
            }
        }
        if let Some(id) = self.right_touch_id {
            if !active_touches.iter().any(|t| t.id == id && t.phase != TouchPhase::Ended && t.phase != TouchPhase::Cancelled) {
                self.right_touch_id = None;
            }
        }

        for t in active_touches {
            if t.phase == TouchPhase::Started {
                // Ignore touches that tapped a UI button
                if blocked_rects.iter().any(|r| r.contains(t.position)) {
                    continue;
                }
                if t.position.x < half_w && self.left_touch_id.is_none() {
                    self.left_touch_id = Some(t.id);
                    self.left_origin = t.position;
                } else if t.position.x >= half_w && self.right_touch_id.is_none() {
                    self.right_touch_id = Some(t.id);
                    self.right_origin = t.position;
                }
            }
        }

        let mut move_vec = Vec2::ZERO;
        let mut left_stick = None;
        if let Some(id) = self.left_touch_id {
            if let Some(t) = active_touches.iter().find(|t| t.id == id) {
                let delta = t.position - self.left_origin;
                let clamped = delta.clamp_length_max(max_radius);
                move_vec = clamped / max_radius;
                left_stick = Some((self.left_origin, self.left_origin + clamped));
            }
        }

        let mut aim_dir = None;
        let mut firing = false;
        let mut right_stick = None;
        if let Some(id) = self.right_touch_id {
            if let Some(t) = active_touches.iter().find(|t| t.id == id) {
                let delta = t.position - self.right_origin;
                let clamped = delta.clamp_length_max(max_radius);
                if delta.length() > 12.0 {
                    aim_dir = Some(delta.normalize());
                    firing = true;
                }
                right_stick = Some((self.right_origin, self.right_origin + clamped));
            }
        }

        ControlState {
            move_vec,
            aim_dir,
            firing,
            left_stick,
            right_stick,
        }
    }

    pub fn draw_joysticks(&self, state: &ControlState) {
        if let Some((origin, knob)) = state.left_stick {
            draw_circle_lines(origin.x, origin.y, 65.0, 2.0, Color::from_rgba(255, 255, 255, 90));
            draw_circle(knob.x, knob.y, 24.0, Color::from_rgba(100, 200, 255, 140));
        }
        if let Some((origin, knob)) = state.right_stick {
            draw_circle_lines(origin.x, origin.y, 65.0, 2.0, Color::from_rgba(255, 100, 100, 110));
            draw_circle(knob.x, knob.y, 24.0, Color::from_rgba(255, 80, 80, 160));
        }
    }
}
