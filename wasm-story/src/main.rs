use macroquad::prelude::*;

struct Choice {
    text: &'static str,
    next_node: usize,
    /// Optional item required to see/pick this choice
    requires_item: Option<&'static str>,
    /// Optional item granted when choosing this option
    gives_item: Option<&'static str>,
}

struct StoryNode {
    location: &'static str,
    speaker: &'static str,
    text: &'static str,
    scene_id: u8,
    choices: &'static [Choice],
}

// --- THE STORY SCRIPT ---
const STORY: &[StoryNode] = &[
    // Node 0: Intro
    StoryNode {
        location: "OBSERVATION DECK - ORBITAL STATION 9",
        speaker: "SHIP AI (NOVA)",
        text: "Alert: Micrometeorite impact detected in Sector 4. Oxygen reserves dropping. Main thrusters are offline.",
        scene_id: 0,
        choices: &[
            Choice {
                text: "Check the emergency locker nearby",
                next_node: 1,
                requires_item: None,
                gives_item: Some("Plasma Cutter"),
            },
            Choice {
                text: "Sprint straight to the Reactor Core",
                next_node: 2,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
    // Node 1: Locker
    StoryNode {
        location: "OBSERVATION DECK - LOCKER BAY",
        speaker: "YOU",
        text: "You pry open the jammed supply locker and grab a portable Plasma Cutter. Its battery is at 100%.",
        scene_id: 0,
        choices: &[
            Choice {
                text: "Head to the Reactor Core",
                next_node: 2,
                requires_item: None,
                gives_item: None,
            },
            Choice {
                text: "Check the Escape Pod Hangar first",
                next_node: 3,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
    // Node 2: Reactor Core
    StoryNode {
        location: "MAIN REACTOR CORE",
        speaker: "NOVA",
        text: "Warning: Coolant pipe ruptured. Radiation rising. A heavy blast door blocks the manual override console.",
        scene_id: 1,
        choices: &[
            Choice {
                text: "[Use Plasma Cutter] Slice through the blast door",
                next_node: 4,
                requires_item: Some("Plasma Cutter"),
                gives_item: None,
            },
            Choice {
                text: "Try to reroute power from the terminal",
                next_node: 5,
                requires_item: None,
                gives_item: None,
            },
            Choice {
                text: "Abandon the reactor and run to Escape Pods",
                next_node: 3,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
    // Node 3: Escape Pod Hangar
    StoryNode {
        location: "ESCAPE POD HANGAR",
        speaker: "NOVA",
        text: "Pod 1 is launched. Pod 2's hatch is welded shut from outside damage. Alarm klaxons echo down the hall.",
        scene_id: 2,
        choices: &[
            Choice {
                text: "[Use Plasma Cutter] Cut Pod 2's hatch free",
                next_node: 6,
                requires_item: Some("Plasma Cutter"),
                gives_item: None,
            },
            Choice {
                text: "Run back to the Reactor Core!",
                next_node: 2,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
    // Node 4: Secret Hero Ending
    StoryNode {
        location: "REACTOR OVERRIDE CHAMBER",
        speaker: "NOVA",
        text: "Sparks fly as the Plasma Cutter melts the lock! You pull the manual coolant lever. Thrusters stabilized. Station saved!",
        scene_id: 1,
        choices: &[
            Choice {
                text: "ENDING 1/3: STATION SAVIOR - Play Again",
                next_node: 0,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
    // Node 5: Terminal Ending
    StoryNode {
        location: "MAIN REACTOR CORE",
        speaker: "NOVA",
        text: "Power rerouted to emergency life support! You can't steer the station, but rescue ships have locked onto your beacon.",
        scene_id: 1,
        choices: &[
            Choice {
                text: "ENDING 2/3: ADRIFT BUT ALIVE - Play Again",
                next_node: 0,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
    // Node 6: Escape Ending
    StoryNode {
        location: "DEEP SPACE - ESCAPE POD 2",
        speaker: "YOU",
        text: "The hatch blows open just in time. You strap in and eject as Orbital Station 9 drifts safely into high orbit behind you.",
        scene_id: 2,
        choices: &[
            Choice {
                text: "ENDING 3/3: CLEAN ESCAPE - Play Again",
                next_node: 0,
                requires_item: None,
                gives_item: None,
            },
        ],
    },
];

/// Wraps long dialogue lines cleanly to fit any screen width (iPad portrait or landscape)
fn wrap_text(text: &str, max_width: f32, font_size: u16) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        let test_line = if current_line.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current_line, word)
        };

        if measure_text(&test_line, None, font_size, 1.0).width > max_width && !current_line.is_empty() {
            lines.push(current_line);
            current_line = word.to_string();
        } else {
            current_line = test_line;
        }
    }
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    lines
}

/// Draws custom GPU artwork for each story scene
fn draw_scene_art(scene_id: u8, w: f32, h: f32, time: f32) {
    match scene_id {
        0 => {
            // Observation Deck: Deep space + twinkling stars + planet horizon
            clear_background(Color::from_rgba(10, 12, 24, 255));
            for i in 0..45 {
                let sx = ((i * 197) % 1000) as f32 / 1000.0 * w;
                let sy = ((i * 353) % 1000) as f32 / 1000.0 * (h * 0.65);
                let twinkle = ((time * 3.0 + i as f32).sin() * 0.5 + 0.5) * 180.0 + 75.0;
                draw_circle(sx, sy, 2.0, Color::from_rgba(255, 255, 255, twinkle as u8));
            }
            // Glowing blue planet curve
            draw_circle(w * 0.75, h * 0.55, w * 0.28, Color::from_rgba(25, 95, 190, 255));
            draw_circle_lines(w * 0.75, h * 0.55, w * 0.28 + 4.0, 3.0, Color::from_rgba(100, 180, 255, 120));
        }
        1 => {
            // Reactor Core: Pulsing red/orange warning glow + energy core
            let pulse = (time * 4.0).sin() * 15.0;
            clear_background(Color::from_rgba((35.0 + pulse) as u8, 12, 16, 255));
            let cx = w * 0.5;
            let cy = h * 0.28;
            draw_circle(cx, cy, 75.0 + pulse * 0.5, Color::from_rgba(255, 90, 20, 60));
            draw_circle(cx, cy, 42.0, Color::from_rgba(255, 160, 40, 220));
            draw_rectangle(cx - 12.0, 0.0, 24.0, h * 0.55, Color::from_rgba(255, 200, 100, 90));
        }
        _ => {
            // Escape Pod Hangar: Industrial steel blue + beacon light
            clear_background(Color::from_rgba(16, 24, 34, 255));
            draw_rectangle(w * 0.15, h * 0.12, w * 0.7, h * 0.4, Color::from_rgba(30, 42, 58, 255));
            draw_rectangle_lines(w * 0.15, h * 0.12, w * 0.7, h * 0.4, 3.0, SKYBLUE);
            let blink = if (time * 3.0).sin() > 0.0 { 255 } else { 60 };
            draw_circle(w * 0.5, h * 0.12, 10.0, Color::from_rgba(255, 60, 60, blink));
        }
    }
}

#[macroquad::main("Starship 9 - Wasm Story")]
async fn main() {
    let mut current_node_idx: usize = 0;
    let mut inventory: Vec<&'static str> = Vec::new();
    let mut visible_chars: f32 = 0.0;

    loop {
        let dt = get_frame_time();
        let w = screen_width();
        let h = screen_height();
        let node = &STORY[current_node_idx];

        // 1. Draw the GPU background illustration
        draw_scene_art(node.scene_id, w, h, get_time() as f32);

        // 2. Typewriter effect (45 chars per second)
        let total_chars = node.text.chars().count() as f32;
        visible_chars = (visible_chars + dt * 45.0).min(total_chars);

        // Detect tap or click
        let mut tap_pos: Option<Vec2> = None;
        for touch in touches() {
            if touch.phase == TouchPhase::Started {
                tap_pos = Some(touch.position);
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            tap_pos = Some(mouse_position().into());
        }

        // If user taps while text is still typing, instantly finish the text!
        let mut consumed_tap_for_skip = false;
        if tap_pos.is_some() && visible_chars < total_chars {
            visible_chars = total_chars;
            consumed_tap_for_skip = true;
        }

        // 3. Top Header Bar (Location + Inventory)
        draw_rectangle(0.0, 0.0, w, 46.0, Color::from_rgba(0, 0, 0, 180));
        draw_text(node.location, 18.0, 30.0, 22.0, SKYBLUE);

        if !inventory.is_empty() {
            let inv_text = format!("ITEMS: {}", inventory.join(", "));
            let inv_w = measure_text(&inv_text, None, 20, 1.0).width;
            draw_text(&inv_text, w - inv_w - 18.0, 30.0, 20.0, GOLD);
        }

        // 4. Dialogue Box (Bottom Half of Screen)
        let box_margin = 20.0;
        let box_w = w - box_margin * 2.0;
        let box_h = h * 0.52;
        let box_y = h - box_h - box_margin;

        draw_rectangle(box_margin, box_y, box_w, box_h, Color::from_rgba(12, 14, 22, 235));
        draw_rectangle_lines(box_margin, box_y, box_w, box_h, 2.0, Color::from_rgba(100, 140, 200, 200));

        // Speaker Name Badge
        draw_text(node.speaker, box_margin + 20.0, box_y + 34.0, 26.0, GOLD);

        // Wrapped Typewriter Dialogue
        let shown_str: String = node.text.chars().take(visible_chars as usize).collect();
        let lines = wrap_text(&shown_str, box_w - 40.0, 24);
        for (i, line) in lines.iter().enumerate() {
            draw_text(
                line,
                box_margin + 20.0,
                box_y + 70.0 + (i as f32 * 30.0),
                24.0,
                WHITE,
            );
        }

        // 5. Render Choice Buttons once text finishes typing
        if visible_chars >= total_chars {
            // Filter choices to only those the player has items for
            let available_choices: Vec<&Choice> = node
                .choices
                .iter()
                .filter(|c| match c.requires_item {
                    Some(item) => inventory.contains(&item),
                    None => true,
                })
                .collect();

            let btn_h = 48.0;
            let btn_gap = 12.0;
            let total_btns_h = available_choices.len() as f32 * (btn_h + btn_gap);
            let start_y = (box_y + box_h) - total_btns_h - 14.0;

            for (idx, choice) in available_choices.iter().enumerate() {
                let bx = box_margin + 20.0;
                let by = start_y + idx as f32 * (btn_h + btn_gap);
                let bw = box_w - 40.0;
                let rect = Rect::new(bx, by, bw, btn_h);

                // Highlight special item choices in gold/green tint
                let is_item_choice = choice.requires_item.is_some();
                let bg_color = if is_item_choice {
                    Color::from_rgba(35, 85, 65, 240)
                } else {
                    Color::from_rgba(35, 45, 70, 240)
                };
                let border_color = if is_item_choice { LIME } else { SKYBLUE };

                draw_rectangle(bx, by, bw, btn_h, bg_color);
                draw_rectangle_lines(bx, by, bw, btn_h, 2.0, border_color);
                draw_text(choice.text, bx + 16.0, by + 31.0, 22.0, WHITE);

                // Check if player tapped this button
                if !consumed_tap_for_skip {
                    if let Some(tap) = tap_pos {
                        if rect.contains(tap) {
                            // Reset inventory if restarting from an ending
                            if choice.next_node == 0 {
                                inventory.clear();
                            }
                            if let Some(new_item) = choice.gives_item {
                                if !inventory.contains(&new_item) {
                                    inventory.push(new_item);
                                }
                            }
                            current_node_idx = choice.next_node;
                            visible_chars = 0.0;
                            break;
                        }
                    }
                }
            }
        }

        next_frame().await;
    }
}
