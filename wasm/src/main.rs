use macroquad::prelude::*;

// Connect to our tiny JavaScript localStorage functions in index.html
unsafe extern "C" {
    fn js_save_best(score: f32);
    fn js_load_best() -> f32;
}

struct Enemy {
    pos: Vec2,
    vel: Vec2,
    radius: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    color: Color,
    radius: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum PowerUpKind {
    Shield,
    Shrink,
    SlowMo,
}

struct PowerUp {
    pos: Vec2,
    kind: PowerUpKind,
    life: f32,
}

#[macroquad::main("Rust GPU Dodge")]
async fn main() {
    let mut player_pos = vec2(screen_width() / 2.0, screen_height() / 2.0);
    let base_radius = 22.0;

    let mut enemies: Vec<Enemy> = Vec::new();
    let mut particles: Vec<Particle> = Vec::new();
    let mut trail: Vec<(Vec2, f32)> = Vec::new();
    let mut powerups: Vec<PowerUp> = Vec::new();

    // Active power-up states
    let mut has_shield = false;
    let mut shrink_timer = 0.0_f32;
    let mut slowmo_timer = 0.0_f32;

    let mut spawn_timer = 0.5_f32;
    let mut powerup_timer = 4.0_f32;
    let mut trail_timer = 0.0_f32;

    let mut score = 0.0_f32;
    let mut best_score = unsafe { js_load_best() };
    let mut game_over = false;

    loop {
        let dt = get_frame_time();
        clear_background(Color::from_rgba(18, 18, 26, 255));

        // Update power-up countdowns
        shrink_timer = (shrink_timer - dt).max(0.0);
        slowmo_timer = (slowmo_timer - dt).max(0.0);
        let player_radius = if shrink_timer > 0.0 {
            base_radius * 0.55
        } else {
            base_radius
        };

        if !game_over {
            score += dt;
            if score > best_score {
                best_score = score;
            }

            // 1. Touch & Mouse Dragging
            let mut target: Option<Vec2> = None;
            if !touches().is_empty() {
                target = Some(touches()[0].position);
            } else if is_mouse_button_down(MouseButton::Left) {
                target = Some(mouse_position().into());
            }

            if let Some(finger) = target {
                draw_line(
                    player_pos.x,
                    player_pos.y,
                    finger.x,
                    finger.y,
                    2.0,
                    Color::from_rgba(255, 215, 0, 60),
                );
                let diff = finger - player_pos;
                player_pos += diff * 7.5 * dt;
            }

            player_pos.x = player_pos.x.clamp(player_radius, screen_width() - player_radius);
            player_pos.y = player_pos.y.clamp(player_radius, screen_height() - player_radius);

            // Record motion trail points
            trail_timer -= dt;
            if trail_timer <= 0.0 {
                trail_timer = 0.016;
                trail.push((player_pos, 1.0));
            }

            // 2. Spawn Power-Ups periodically
            powerup_timer -= dt;
            if powerup_timer <= 0.0 {
                powerup_timer = rand::gen_range(6.0, 10.0);
                let kind = match rand::gen_range(0, 3) {
                    0 => PowerUpKind::Shield,
                    1 => PowerUpKind::Shrink,
                    _ => PowerUpKind::SlowMo,
                };
                powerups.push(PowerUp {
                    pos: vec2(
                        rand::gen_range(60.0, screen_width() - 60.0),
                        rand::gen_range(100.0, screen_height() - 60.0),
                    ),
                    kind,
                    life: 8.0,
                });
            }

            // Update & collect Power-Ups
            for p in &mut powerups {
                p.life -= dt;
            }
            powerups.retain(|p| {
                if player_pos.distance(p.pos) < player_radius + 16.0 {
                    let burst_color = match p.kind {
                        PowerUpKind::Shield => {
                            has_shield = true;
                            SKYBLUE
                        }
                        PowerUpKind::Shrink => {
                            shrink_timer = 6.0;
                            LIME
                        }
                        PowerUpKind::SlowMo => {
                            slowmo_timer = 5.0;
                            VIOLET
                        }
                    };
                    // Burst particles when grabbing a power-up
                    for _ in 0..18 {
                        let angle = rand::gen_range(0.0, std::f32::consts::TAU);
                        let speed = rand::gen_range(60.0, 220.0);
                        particles.push(Particle {
                            pos: p.pos,
                            vel: vec2(angle.cos(), angle.sin()) * speed,
                            life: 0.45,
                            max_life: 0.45,
                            color: burst_color,
                            radius: rand::gen_range(3.0, 6.0),
                        });
                    }
                    false
                } else {
                    p.life > 0.0
                }
            });

            // 3. Spawn Enemies
            spawn_timer -= dt;
            if spawn_timer <= 0.0 {
                spawn_timer = (0.8 - score * 0.015).max(0.18);
                let side = rand::gen_range(0, 4);
                let pos = match side {
                    0 => vec2(rand::gen_range(0.0, screen_width()), -20.0),
                    1 => vec2(rand::gen_range(0.0, screen_width()), screen_height() + 20.0),
                    2 => vec2(-20.0, rand::gen_range(0.0, screen_height())),
                    _ => vec2(screen_width() + 20.0, rand::gen_range(0.0, screen_height())),
                };
                let aim_offset = vec2(rand::gen_range(-80.0, 80.0), rand::gen_range(-80.0, 80.0));
                let dir = ((player_pos + aim_offset) - pos).normalize_or_zero();
                let speed = rand::gen_range(180.0, 320.0) + score * 4.0;

                enemies.push(Enemy {
                    pos,
                    vel: dir * speed,
                    radius: rand::gen_range(12.0, 22.0),
                });
            }

            // 4. Move Enemies & Check Collisions
            let enemy_time_scale = if slowmo_timer > 0.0 { 0.4 } else { 1.0 };
            let mut shield_broke = false;

            for enemy in &mut enemies {
                enemy.pos += enemy.vel * dt * enemy_time_scale;

                if player_pos.distance(enemy.pos) < player_radius + enemy.radius - 3.0 {
                    if has_shield {
                        has_shield = false;
                        shield_broke = true;
                        // Shatter particles for shield break
                        for _ in 0..30 {
                            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
                            let speed = rand::gen_range(100.0, 350.0);
                            particles.push(Particle {
                                pos: player_pos,
                                vel: vec2(angle.cos(), angle.sin()) * speed,
                                life: 0.5,
                                max_life: 0.5,
                                color: SKYBLUE,
                                radius: rand::gen_range(3.0, 7.0),
                            });
                        }
                        break;
                    } else {
                        game_over = true;
                        unsafe { js_save_best(best_score) };
                        // Big explosion on death
                        for _ in 0..55 {
                            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
                            let speed = rand::gen_range(80.0, 420.0);
                            let color = if rand::gen_range(0, 2) == 0 { GOLD } else { RED };
                            particles.push(Particle {
                                pos: player_pos,
                                vel: vec2(angle.cos(), angle.sin()) * speed,
                                life: rand::gen_range(0.4, 0.9),
                                max_life: 0.9,
                                color,
                                radius: rand::gen_range(3.0, 8.0),
                            });
                        }
                        break;
                    }
                }
            }

            // If shield absorbed a hit, clear nearby enemies so you don't instantly die
            if shield_broke {
                enemies.retain(|e| e.pos.distance(player_pos) > 160.0);
            }

            enemies.retain(|e| {
                e.pos.x > -100.0
                    && e.pos.x < screen_width() + 100.0
                    && e.pos.y > -100.0
                    && e.pos.y < screen_height() + 100.0
            });
        }

        // Update trail & particles even during Game Over
        for t in &mut trail {
            t.1 -= dt * 3.5;
        }
        trail.retain(|t| t.1 > 0.0);

        for p in &mut particles {
            p.pos += p.vel * dt;
            p.vel *= 0.95; // friction
            p.life -= dt;
        }
        particles.retain(|p| p.life > 0.0);

        // --- DRAWING ---

        // Draw subtle purple tint when Slow-Mo is active
        if slowmo_timer > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::from_rgba(130, 60, 220, 25),
            );
        }

        // Draw Power-Ups
        for p in &powerups {
            let (color, label) = match p.kind {
                PowerUpKind::Shield => (SKYBLUE, "S"),
                PowerUpKind::Shrink => (LIME, "-"),
                PowerUpKind::SlowMo => (VIOLET, "~"),
            };
            let pulse = (get_time() as f32 * 6.0).sin() * 2.5;
            draw_circle(p.pos.x, p.pos.y, 16.0 + pulse, color);
            draw_text(label, p.pos.x - 6.0, p.pos.y + 6.0, 22.0, BLACK);
        }

        // Draw Player Trail
        for (pos, alpha) in &trail {
            draw_circle(
                pos.x,
                pos.y,
                player_radius * alpha * 0.85,
                Color::from_rgba(255, 215, 0, (alpha * 110.0) as u8),
            );
        }

        // Draw Player (hide when exploded)
        if !game_over {
            draw_circle(player_pos.x, player_pos.y, player_radius, GOLD);
            if has_shield {
                draw_circle_lines(player_pos.x, player_pos.y, player_radius + 7.0, 3.0, SKYBLUE);
            }
        }

        // Draw Enemies
        for enemy in &enemies {
            draw_circle(enemy.pos.x, enemy.pos.y, enemy.radius, RED);
        }

        // Draw Particles
        for p in &particles {
            let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
            let mut c = p.color;
            c.a = alpha;
            draw_circle(p.pos.x, p.pos.y, p.radius * alpha, c);
        }

        // Top-Left HUD: Score & Best Score
        draw_text(&format!("Score: {:.1}s", score), 20.0, 38.0, 30.0, WHITE);
        draw_text(
            &format!("Best:  {:.1}s", best_score),
            20.0,
            70.0,
            24.0,
            GOLD,
        );

        // Top-Center Restart Button
        let btn_w = 140.0;
        let btn_h = 42.0;
        let btn_x = screen_width() / 2.0 - btn_w / 2.0;
        let btn_y = 14.0;
        let btn_rect = Rect::new(btn_x, btn_y, btn_w, btn_h);

        // Check tap or click inside the button
        let mut clicked_restart = false;
        for touch in touches() {
            if touch.phase == TouchPhase::Started && btn_rect.contains(touch.position) {
                clicked_restart = true;
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let m: Vec2 = mouse_position().into();
            if btn_rect.contains(m) {
                clicked_restart = true;
            }
        }

        let btn_color = if game_over {
            Color::from_rgba(220, 50, 70, 255)
        } else {
            Color::from_rgba(55, 55, 75, 220)
        };
        draw_rectangle(btn_x, btn_y, btn_w, btn_h, btn_color);
        draw_rectangle_lines(btn_x, btn_y, btn_w, btn_h, 2.0, WHITE);

        let btn_label = "RESTART";
        let label_dims = measure_text(btn_label, None, 24, 1.0);
        draw_text(
            btn_label,
            btn_x + (btn_w - label_dims.width) / 2.0,
            btn_y + (btn_h + label_dims.height) / 2.0 - 2.0,
            24.0,
            WHITE,
        );

        if clicked_restart {
            enemies.clear();
            particles.clear();
            trail.clear();
            powerups.clear();
            player_pos = vec2(screen_width() / 2.0, screen_height() / 2.0);
            has_shield = false;
            shrink_timer = 0.0;
            slowmo_timer = 0.0;
            score = 0.0;
            spawn_timer = 0.5;
            powerup_timer = 4.0;
            game_over = false;
        }

        if game_over {
            let msg = "GAME OVER!";
            let dims = measure_text(msg, None, 48, 1.0);
            draw_text(
                msg,
                screen_width() / 2.0 - dims.width / 2.0,
                screen_height() / 2.0,
                48.0,
                WHITE,
            );
        }

        next_frame().await;
    }
}
