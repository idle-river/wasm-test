mod entities;
mod input;

use entities::{Bullet, Particle, Player, Zombie};
use input::AdaptiveInput;
use macroquad::prelude::*;

unsafe extern "C" {
    fn js_save_best(kills: i32);
    fn js_load_best() -> i32;
    fn js_play_sfx(id: i32);
}

fn is_rect_tapped(rect: Rect) -> bool {
    for t in touches() {
        if t.phase == TouchPhase::Started && rect.contains(t.position) {
            return true;
        }
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        let m: Vec2 = mouse_position().into();
        if rect.contains(m) {
            return true;
        }
    }
    false
}

#[macroquad::main("Rust Wasm Zombie Shooter")]
async fn main() {
    let mut input = AdaptiveInput::new();
    let mut player = Player::new(vec2(screen_width() * 0.5, screen_height() * 0.5));
    let mut bullets: Vec<Bullet> = Vec::new();
    let mut zombies: Vec<Zombie> = Vec::new();
    let mut particles: Vec<Particle> = Vec::new();

    let mut kills: i32 = 0;
    let mut coins: i32 = 0;
    let mut best_kills: i32 = unsafe { js_load_best() };
    let mut spawn_timer: f32 = 1.8;
    let mut game_over = false;

    loop {
        let dt = get_frame_time();
        let w = screen_width();
        let h = screen_height();

        // Define UI Button Rectangles upfront so touch controls ignore them
        let restart_rect = Rect::new(w * 0.5 - 70.0, 14.0, 140.0, 42.0);

        let upg_w = 210.0;
        let upg_h = 54.0;
        let upg_gap = 18.0;
        let total_upg_w = upg_w * 2.0 + upg_gap;
        let upg_start_x = w * 0.5 - total_upg_w * 0.5;
        let upg_y = h - upg_h - 16.0;

        let rate_rect = Rect::new(upg_start_x, upg_y, upg_w, upg_h);
        let power_rect = Rect::new(upg_start_x + upg_w + upg_gap, upg_y, upg_w, upg_h);

        let blocked_rects = [restart_rect, rate_rect, power_rect];

        // Dark arena floor with subtle grid lines
        clear_background(Color::from_rgba(22, 26, 28, 255));
        let grid_size = 60.0;
        for gx in 0..=(w / grid_size) as i32 {
            let x = gx as f32 * grid_size;
            draw_line(x, 0.0, x, h, 1.0, Color::from_rgba(35, 42, 45, 255));
        }
        for gy in 0..=(h / grid_size) as i32 {
            let y = gy as f32 * grid_size;
            draw_line(0.0, y, w, y, 1.0, Color::from_rgba(35, 42, 45, 255));
        }

        let ctrl = input.update(player.pos, &blocked_rects);

        // Upgrade Costs (scale up by +3 coins per level)
        let rate_cost = 4 + (player.fire_rate_lv - 1) * 3;
        let power_cost = 5 + (player.power_lv - 1) * 4;

        if !game_over {
            // Check Upgrade Purchases (Tap/Click OR keys 1 & 2)
            if (is_rect_tapped(rate_rect) || is_key_pressed(KeyCode::Key1)) && coins >= rate_cost {
                coins -= rate_cost;
                player.fire_rate_lv += 1;
                unsafe { js_play_sfx(0) };
            }
            if (is_rect_tapped(power_rect) || is_key_pressed(KeyCode::Key2)) && coins >= power_cost {
                coins -= power_cost;
                player.power_lv += 1;
                unsafe { js_play_sfx(0) };
            }

            // 1. Move & Aim Player
            let move_speed = 260.0;
            player.pos += ctrl.move_vec * move_speed * dt;
            player.pos.x = player.pos.x.clamp(player.radius, w - player.radius);
            player.pos.y = player.pos.y.clamp(player.radius, h - player.radius);

            if let Some(dir) = ctrl.aim_dir {
                player.aim_dir = dir;
            }

            player.fire_cooldown = (player.fire_cooldown - dt).max(0.0);
            player.hurt_timer = (player.hurt_timer - dt).max(0.0);

            // 2. Shoot Bullets (uses upgraded fire rate & power!)
            if ctrl.firing && player.fire_cooldown <= 0.0 {
                player.fire_cooldown = player.current_cooldown();
                let muzzle = player.pos + player.aim_dir * (player.radius + 8.0);
                bullets.push(Bullet {
                    pos: muzzle,
                    vel: player.aim_dir * 750.0,
                    radius: player.bullet_radius(),
                    damage: player.bullet_damage(),
                    life: 1.5,
                });
                unsafe { js_play_sfx(0) };
            }

            // 3. Lessened Enemy Spawn Rate
            spawn_timer -= dt;
            if spawn_timer <= 0.0 {
                // Starts at 2.2s per zombie and gently speeds up down to 0.65s max
                spawn_timer = (2.2 - (kills as f32 * 0.018)).max(0.65);

                let side = rand::gen_range(0, 4);
                let pos = match side {
                    0 => vec2(rand::gen_range(0.0, w), -25.0),
                    1 => vec2(rand::gen_range(0.0, w), h + 25.0),
                    2 => vec2(-25.0, rand::gen_range(0.0, h)),
                    _ => vec2(w + 25.0, rand::gen_range(0.0, h)),
                };

                let is_runner = kills >= 6 && rand::gen_range(0, 4) == 0;
                // Gradually scale zombie HP slightly as your power grows
                let bonus_hp = kills / 15;
                let base_hp = if is_runner { 2 } else { 3 } + bonus_hp;

                zombies.push(Zombie {
                    pos,
                    speed: if is_runner {
                        rand::gen_range(155.0, 195.0)
                    } else {
                        rand::gen_range(80.0, 115.0) + (kills as f32 * 0.5)
                    },
                    radius: if is_runner { 16.0 } else { 21.0 },
                    hp: base_hp,
                    max_hp: base_hp,
                    is_runner,
                });
            }

            // 4. Update Bullets & Check Zombie Hits
            for b in &mut bullets {
                b.pos += b.vel * dt;
                b.life -= dt;
            }

            for b in &mut bullets {
                if b.life <= 0.0 {
                    continue;
                }
                for z in &mut zombies {
                    if z.hp > 0 && b.pos.distance(z.pos) < b.radius + z.radius {
                        b.life = 0.0;
                        z.hp -= b.damage;
                        unsafe { js_play_sfx(1) };

                        let particle_count = if z.hp <= 0 { 16 } else { 5 };
                        for _ in 0..particle_count {
                            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
                            let spd = rand::gen_range(50.0, 220.0);
                            particles.push(Particle {
                                pos: z.pos,
                                vel: vec2(angle.cos(), angle.sin()) * spd,
                                life: 0.35,
                                max_life: 0.35,
                                color: if z.is_runner { ORANGE } else { LIME },
                                radius: rand::gen_range(3.0, 6.0),
                            });
                        }

                        if z.hp <= 0 {
                            kills += 1;
                            coins += if z.is_runner { 2 } else { 1 };
                            if kills > best_kills {
                                best_kills = kills;
                                unsafe { js_save_best(best_kills) };
                            }
                        }
                        break;
                    }
                }
            }

            bullets.retain(|b| b.life > 0.0);
            zombies.retain(|z| z.hp > 0);

            // 5. Move Zombies Toward Player & Check Player Damage
            for z in &mut zombies {
                let dir = (player.pos - z.pos).normalize_or_zero();
                z.pos += dir * z.speed * dt;

                if z.pos.distance(player.pos) < z.radius + player.radius {
                    if player.hurt_timer <= 0.0 {
                        player.hp -= 20;
                        player.hurt_timer = 0.55;
                        unsafe { js_play_sfx(2) };

                        if player.hp <= 0 {
                            player.hp = 0;
                            game_over = true;
                        }
                    }
                    z.pos -= dir * 18.0;
                }
            }
        }

        // Update particles
        for p in &mut particles {
            p.pos += p.vel * dt;
            p.vel *= 0.92;
            p.life -= dt;
        }
        particles.retain(|p| p.life > 0.0);

        // --- DRAWING ---

        // Draw Bullets (color shifts from Yellow -> Orange -> Red-Hot as Power increases!)
        let bullet_color = match player.power_lv {
            1 => YELLOW,
            2 => GOLD,
            3 => ORANGE,
            _ => Color::from_rgba(255, 90, 50, 255),
        };
        for b in &bullets {
            draw_circle(b.pos.x, b.pos.y, b.radius, bullet_color);
        }

        // Draw Zombies
        for z in &zombies {
            let color = if z.is_runner {
                Color::from_rgba(235, 120, 40, 255)
            } else {
                Color::from_rgba(70, 185, 90, 255)
            };
            draw_circle(z.pos.x, z.pos.y, z.radius, color);
            draw_circle_lines(z.pos.x, z.pos.y, z.radius, 2.0, DARKGREEN);

            if z.hp < z.max_hp {
                let bar_w = 28.0;
                let pct = (z.hp as f32 / z.max_hp as f32).max(0.0);
                draw_rectangle(z.pos.x - bar_w * 0.5, z.pos.y - z.radius - 10.0, bar_w, 4.0, RED);
                draw_rectangle(z.pos.x - bar_w * 0.5, z.pos.y - z.radius - 10.0, bar_w * pct, 4.0, LIME);
            }
        }

        // Draw Player + Gun Barrel
        if !game_over {
            let gun_thickness = (6.0 + (player.power_lv - 1) as f32 * 1.5).min(12.0);
            let gun_end = player.pos + player.aim_dir * (player.radius + 12.0);
            draw_line(player.pos.x, player.pos.y, gun_end.x, gun_end.y, gun_thickness, LIGHTGRAY);

            let body_color = if player.hurt_timer > 0.0 { RED } else { SKYBLUE };
            draw_circle(player.pos.x, player.pos.y, player.radius, body_color);
            draw_circle_lines(player.pos.x, player.pos.y, player.radius, 2.0, WHITE);
        }

        // Draw Particles
        for p in &particles {
            let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
            let mut c = p.color;
            c.a = alpha;
            draw_circle(p.pos.x, p.pos.y, p.radius * alpha, c);
        }

        if input.touch_mode && !game_over {
            input.draw_joysticks(&ctrl);
        }

        // Top-Left HUD: Health Bar, Kills, Best & Coins
        draw_rectangle(20.0, 18.0, 160.0, 18.0, Color::from_rgba(60, 20, 20, 220));
        let hp_pct = player.hp as f32 / player.max_hp as f32;
        draw_rectangle(20.0, 18.0, 160.0 * hp_pct, 18.0, LIME);
        draw_rectangle_lines(20.0, 18.0, 160.0, 18.0, 2.0, WHITE);

        draw_text(&format!("Kills: {}", kills), 20.0, 62.0, 26.0, WHITE);
        draw_text(&format!("Best:  {}", best_kills), 20.0, 88.0, 22.0, LIGHTGRAY);
        draw_text(&format!("Coins: {}", coins), 20.0, 116.0, 26.0, GOLD);

        // Control Mode Hint (Top-Right)
        let mode_str = if input.touch_mode {
            "TOUCH: Left Move | Right Shoot"
        } else {
            "PC: WASD Move | Mouse Shoot | 1-2 Upgrade"
        };
        let mode_w = measure_text(mode_str, None, 18, 1.0).width;
        draw_text(mode_str, w - mode_w - 20.0, 32.0, 18.0, LIGHTGRAY);

        // Bottom-Center Upgrade Buttons
        let can_afford_rate = coins >= rate_cost && !game_over;
        let rate_bg = if can_afford_rate {
            Color::from_rgba(30, 95, 130, 235)
        } else {
            Color::from_rgba(35, 38, 45, 200)
        };
        draw_rectangle(rate_rect.x, rate_rect.y, rate_rect.w, rate_rect.h, rate_bg);
        draw_rectangle_lines(
            rate_rect.x,
            rate_rect.y,
            rate_rect.w,
            rate_rect.h,
            2.0,
            if can_afford_rate { SKYBLUE } else { GRAY },
        );
        draw_text(
            &format!("FIRE RATE Lv.{}", player.fire_rate_lv),
            rate_rect.x + 12.0,
            rate_rect.y + 23.0,
            20.0,
            WHITE,
        );
        draw_text(
            &format!("Cost: {} Coins", rate_cost),
            rate_rect.x + 12.0,
            rate_rect.y + 44.0,
            18.0,
            if can_afford_rate { GOLD } else { GRAY },
        );

        let can_afford_power = coins >= power_cost && !game_over;
        let power_bg = if can_afford_power {
            Color::from_rgba(130, 65, 25, 235)
        } else {
            Color::from_rgba(35, 38, 45, 200)
        };
        draw_rectangle(power_rect.x, power_rect.y, power_rect.w, power_rect.h, power_bg);
        draw_rectangle_lines(
            power_rect.x,
            power_rect.y,
            power_rect.w,
            power_rect.h,
            2.0,
            if can_afford_power { ORANGE } else { GRAY },
        );
        draw_text(
            &format!("POWER Lv.{}", player.power_lv),
            power_rect.x + 12.0,
            power_rect.y + 23.0,
            20.0,
            WHITE,
        );
        draw_text(
            &format!("Cost: {} Coins", power_cost),
            power_rect.x + 12.0,
            power_rect.y + 44.0,
            18.0,
            if can_afford_power { GOLD } else { GRAY },
        );

        // Top-Center Restart Button
        let btn_color = if game_over {
            Color::from_rgba(220, 50, 70, 255)
        } else {
            Color::from_rgba(50, 55, 65, 220)
        };
        draw_rectangle(restart_rect.x, restart_rect.y, restart_rect.w, restart_rect.h, btn_color);
        draw_rectangle_lines(restart_rect.x, restart_rect.y, restart_rect.w, restart_rect.h, 2.0, WHITE);

        let btn_label = "RESTART";
        let label_dims = measure_text(btn_label, None, 24, 1.0);
        draw_text(
            btn_label,
            restart_rect.x + (restart_rect.w - label_dims.width) * 0.5,
            restart_rect.y + (restart_rect.h + label_dims.height) * 0.5 - 2.0,
            24.0,
            WHITE,
        );

        if is_rect_tapped(restart_rect) {
            player = Player::new(vec2(w * 0.5, h * 0.5));
            bullets.clear();
            zombies.clear();
            particles.clear();
            kills = 0;
            coins = 0;
            spawn_timer = 1.8;
            game_over = false;
        }

        if game_over {
            let msg = "YOU WERE OVERRUN!";
            let dims = measure_text(msg, None, 48, 1.0);
            draw_text(msg, w * 0.5 - dims.width * 0.5, h * 0.5, 48.0, RED);
        }

        next_frame().await;
    }
}
