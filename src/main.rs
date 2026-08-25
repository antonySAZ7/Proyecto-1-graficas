mod audio;
mod caster;
mod framebuffer;
mod maze;
mod player;

use minifb::{Key, MouseMode, Window, WindowOptions};
use nalgebra_glm::Vec2;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

use crate::audio::Audio;
use crate::caster::{RayHit, cast_ray};
use crate::framebuffer::Framebuffer;
use crate::maze::{Maze, cell_at, is_blocked_at, load_maze, normalize_angle};
use crate::player::{Player, process_events};

const BLOCK_SIZE: usize = 64;
const SCREEN_WIDTH: usize = 900;
const SCREEN_HEIGHT: usize = 600;
const FOV: f32 = PI / 3.0;
const NUM_RAYS: usize = SCREEN_WIDTH;
const MINIMAP_SCALE: usize = 6;
const LEVELS: [&str; 3] = [
    "levels/level1.txt",
    "levels/level2.txt",
    "levels/level3.txt",
];

#[derive(Clone, Copy)]
enum GameState {
    Welcome,
    Playing,
    Success,
    GameOver,
}

#[derive(Clone, Copy)]
struct Enemy {
    pos: Vec2,
}

fn main() {
    let mut selected_level = 0;
    let (mut maze, mut player, mut enemy, mut total_notes) = load_selected_level(selected_level);
    let mut framebuffer = Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT);
    framebuffer.set_background_color(0x303040);

    let mut window = Window::new(
        "Raycasting - Primera persona",
        SCREEN_WIDTH,
        SCREEN_HEIGHT,
        WindowOptions::default(),
    )
    .expect("No se pudo abrir la ventana");

    let frame_delay = Duration::from_millis(66);
    let mut goal_reached = false;
    let mut notes_found = 0;
    let mut frame_count = 0;
    let mut current_fps = 0;
    let mut fps_timer = Instant::now();
    let mut game_state = GameState::Welcome;
    let audio = Audio::new();
    let game_timer = Instant::now();
    let mut last_mouse_x = window
        .get_mouse_pos(MouseMode::Clamp)
        .map_or(SCREEN_WIDTH as f32 / 2.0, |pos| pos.0);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let mouse_x = window
            .get_mouse_pos(MouseMode::Clamp)
            .map_or(last_mouse_x, |pos| pos.0);
        let mouse_delta_x = mouse_x - last_mouse_x;
        last_mouse_x = mouse_x;

        match game_state {
            GameState::Welcome => {
                if window.is_key_down(Key::Key1) {
                    selected_level = 0;
                    let level = load_selected_level(selected_level);
                    maze = level.0;
                    player = level.1;
                    enemy = level.2;
                    total_notes = level.3;
                    notes_found = 0;
                    goal_reached = false;
                }
                if window.is_key_down(Key::Key2) {
                    selected_level = 1;
                    let level = load_selected_level(selected_level);
                    maze = level.0;
                    player = level.1;
                    enemy = level.2;
                    total_notes = level.3;
                    notes_found = 0;
                    goal_reached = false;
                }
                if window.is_key_down(Key::Key3) {
                    selected_level = 2;
                    let level = load_selected_level(selected_level);
                    maze = level.0;
                    player = level.1;
                    enemy = level.2;
                    total_notes = level.3;
                    notes_found = 0;
                    goal_reached = false;
                }
                if window.is_key_down(Key::Enter) {
                    let level = load_selected_level(selected_level);
                    maze = level.0;
                    player = level.1;
                    enemy = level.2;
                    total_notes = level.3;
                    notes_found = 0;
                    goal_reached = false;

                    if let Some(audio) = &audio {
                        audio.start_background();
                    }
                    game_state = GameState::Playing;
                }

                framebuffer.clear();
                render_welcome_screen(&mut framebuffer, selected_level);
                window.set_title("Night Notes - Selecciona nivel");
            }
            GameState::Playing => {
                process_events(&window, &mut player, &maze, BLOCK_SIZE, mouse_delta_x);
                player.a = normalize_angle(player.a);
                update_enemy(&mut enemy, &maze, &player, notes_found);
                if collect_note(&mut maze, &player, &mut notes_found) {
                    if let Some(audio) = &audio {
                        audio.play_note_sound();
                    }
                }

                if !goal_reached && notes_found == total_notes && reached_goal(&maze, &player) {
                    println!("Encontraste todas las notas y escapaste.");
                    goal_reached = true;
                    if let Some(audio) = &audio {
                        audio.play_success_sound();
                    }
                    game_state = GameState::Success;
                }

                if enemy_caught_player(&enemy, &player) {
                    println!("La sombra te encontro.");
                    if let Some(audio) = &audio {
                        audio.play_fail_sound();
                    }
                    game_state = GameState::GameOver;
                }

                framebuffer.clear();
                render_first_person(&mut framebuffer, &maze, &player);
                render_note_sprites(
                    &mut framebuffer,
                    &maze,
                    &player,
                    game_timer.elapsed().as_secs_f32(),
                );
                render_enemy_sprite(&mut framebuffer, &maze, &player, &enemy, notes_found);
                render_minimap(&mut framebuffer, &maze, &player, &enemy);

                window.set_title(&format!(
                    "Night Notes - Nivel {} - FPS: {} - Notas: {}/{}",
                    selected_level + 1,
                    current_fps,
                    notes_found,
                    total_notes
                ));
            }
            GameState::Success => {
                framebuffer.clear();
                render_success_screen(&mut framebuffer, selected_level, notes_found, total_notes);
                window.set_title("Night Notes - Escapaste");
            }
            GameState::GameOver => {
                if window.is_key_down(Key::Enter) {
                    let level = load_selected_level(selected_level);
                    maze = level.0;
                    player = level.1;
                    enemy = level.2;
                    total_notes = level.3;
                    notes_found = 0;
                    goal_reached = false;
                    game_state = GameState::Playing;
                }

                framebuffer.clear();
                render_game_over_screen(&mut framebuffer);
                window.set_title("Night Notes - Te encontro");
            }
        }

        window
            .update_with_buffer(&framebuffer.buffer, SCREEN_WIDTH, SCREEN_HEIGHT)
            .expect("No se pudo actualizar el framebuffer");

        frame_count += 1;
        if fps_timer.elapsed() >= Duration::from_secs(1) {
            current_fps = frame_count;
            frame_count = 0;
            fps_timer = Instant::now();
        }

        std::thread::sleep(frame_delay);
    }
}

fn load_selected_level(level_index: usize) -> (Maze, Player, Enemy, usize) {
    let (mut maze, player) = load_maze(LEVELS[level_index], BLOCK_SIZE);
    let enemy = extract_enemy(&mut maze);
    let total_notes = count_notes(&maze);

    (maze, player, enemy, total_notes)
}

fn extract_enemy(maze: &mut Maze) -> Enemy {
    for (row, line) in maze.iter_mut().enumerate() {
        for (col, cell) in line.iter_mut().enumerate() {
            if *cell == 'e' || *cell == 'E' {
                *cell = ' ';
                return Enemy {
                    pos: Vec2::new(
                        (col * BLOCK_SIZE + BLOCK_SIZE / 2) as f32,
                        (row * BLOCK_SIZE + BLOCK_SIZE / 2) as f32,
                    ),
                };
            }
        }
    }

    Enemy {
        pos: Vec2::new(BLOCK_SIZE as f32 * 2.0, BLOCK_SIZE as f32 * 2.0),
    }
}

fn reached_goal(maze: &Maze, player: &Player) -> bool {
    cell_at(maze, player.pos.x, player.pos.y, BLOCK_SIZE)
        .is_some_and(|cell| cell == 'g' || cell == 'G')
}

fn update_enemy(enemy: &mut Enemy, maze: &Maze, player: &Player, notes_found: usize) {
    let dx = player.pos.x - enemy.pos.x;
    let dy = player.pos.y - enemy.pos.y;
    let distance = (dx * dx + dy * dy).sqrt();

    if distance < 1.0 {
        return;
    }

    let speed = 1.2 + notes_found as f32 * 0.25;
    let next_x = enemy.pos.x + dx / distance * speed;
    let next_y = enemy.pos.y + dy / distance * speed;

    if enemy_can_stand_at(maze, next_x, enemy.pos.y) {
        enemy.pos.x = next_x;
    }
    if enemy_can_stand_at(maze, enemy.pos.x, next_y) {
        enemy.pos.y = next_y;
    }
}

fn enemy_can_stand_at(maze: &Maze, x: f32, y: f32) -> bool {
    const ENEMY_RADIUS: f32 = 10.0;

    !is_blocked_at(maze, x - ENEMY_RADIUS, y - ENEMY_RADIUS, BLOCK_SIZE)
        && !is_blocked_at(maze, x + ENEMY_RADIUS, y - ENEMY_RADIUS, BLOCK_SIZE)
        && !is_blocked_at(maze, x - ENEMY_RADIUS, y + ENEMY_RADIUS, BLOCK_SIZE)
        && !is_blocked_at(maze, x + ENEMY_RADIUS, y + ENEMY_RADIUS, BLOCK_SIZE)
}

fn enemy_caught_player(enemy: &Enemy, player: &Player) -> bool {
    let dx = player.pos.x - enemy.pos.x;
    let dy = player.pos.y - enemy.pos.y;

    (dx * dx + dy * dy).sqrt() < 28.0
}

fn count_notes(maze: &Maze) -> usize {
    maze.iter().flatten().filter(|&&cell| cell == 'n').count()
}

fn collect_note(maze: &mut Maze, player: &Player, notes_found: &mut usize) -> bool {
    let col = player.pos.x as usize / BLOCK_SIZE;
    let row = player.pos.y as usize / BLOCK_SIZE;

    if maze.get(row).and_then(|line| line.get(col)) == Some(&'n') {
        maze[row][col] = ' ';
        *notes_found += 1;
        println!("Nota encontrada: {}", notes_found);
        return true;
    }

    false
}

fn render_first_person(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player) {
    draw_background(framebuffer);

    for column in 0..NUM_RAYS {
        let fraction = column as f32 / (NUM_RAYS - 1) as f32;
        let angle = player.a - FOV / 2.0 + FOV * fraction;
        let hit = cast_ray(maze, player, angle, BLOCK_SIZE);

        let corrected_distance = hit.distance * (angle - player.a).cos();
        let wall_height = (BLOCK_SIZE as f32 * SCREEN_HEIGHT as f32 / corrected_distance.max(1.0))
            .min(SCREEN_HEIGHT as f32) as usize;
        let y_start = SCREEN_HEIGHT / 2 - wall_height / 2;
        let y_end = (SCREEN_HEIGHT / 2 + wall_height / 2).min(SCREEN_HEIGHT - 1);

        framebuffer.set_current_color(wall_color(&hit));
        framebuffer.vertical_line(column, y_start, y_end);
    }
}

fn draw_background(framebuffer: &mut Framebuffer) {
    framebuffer.set_current_color(0x16151F);
    framebuffer.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT / 2);

    framebuffer.set_current_color(0x10100D);
    framebuffer.fill_rect(0, SCREEN_HEIGHT / 2, SCREEN_WIDTH, SCREEN_HEIGHT / 2);
}

fn wall_color(hit: &RayHit) -> u32 {
    match hit.cell {
        'R' => 0x733030,
        'B' => 0x29324F,
        'M' => 0x4B3656,
        'T' => 0x3D4A36,
        'g' | 'G' => 0x0E7A35,
        _ => 0xC8C3B8,
    }
}

fn render_note_sprites(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player, time: f32) {
    for (row, line) in maze.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell != 'n' {
                continue;
            }

            let note_x = (col * BLOCK_SIZE + BLOCK_SIZE / 2) as f32;
            let note_y = (row * BLOCK_SIZE + BLOCK_SIZE / 2) as f32;
            let dx = note_x - player.pos.x;
            let dy = note_y - player.pos.y;
            let distance = (dx * dx + dy * dy).sqrt();
            let angle_to_note = dy.atan2(dx);
            let angle_delta = angle_difference(angle_to_note, player.a);

            if angle_delta.abs() > FOV / 2.0 {
                continue;
            }

            let wall_hit = cast_ray(maze, player, angle_to_note, BLOCK_SIZE);
            if wall_hit.distance + 8.0 < distance {
                continue;
            }

            draw_note_sprite(framebuffer, angle_delta, distance, time);
        }
    }
}

fn angle_difference(a: f32, b: f32) -> f32 {
    (a - b + PI).rem_euclid(2.0 * PI) - PI
}

fn draw_note_sprite(framebuffer: &mut Framebuffer, angle_delta: f32, distance: f32, time: f32) {
    let screen_x = ((angle_delta + FOV / 2.0) / FOV * SCREEN_WIDTH as f32) as isize;
    let pulse = ((time * 5.0).sin() + 1.0) * 0.5;
    let sprite_height = (BLOCK_SIZE as f32 * SCREEN_HEIGHT as f32 / distance.max(1.0) * 0.55)
        .min(SCREEN_HEIGHT as f32 * 0.75) as usize;
    let sprite_width = (sprite_height / 3).max(8);
    let y_start = SCREEN_HEIGHT as isize / 2 - sprite_height as isize / 2;
    let x_start = screen_x - sprite_width as isize / 2;
    let paper_color = if pulse > 0.5 { 0xC8B8A0 } else { 0x8A0F0F };

    fill_rect_safe(
        framebuffer,
        x_start,
        y_start,
        sprite_width,
        sprite_height,
        paper_color,
    );
    fill_rect_safe(
        framebuffer,
        x_start + sprite_width as isize / 3,
        y_start + sprite_height as isize / 4,
        (sprite_width / 3).max(2),
        (sprite_height / 2).max(4),
        0x3A0808,
    );
}

fn render_enemy_sprite(
    framebuffer: &mut Framebuffer,
    maze: &Maze,
    player: &Player,
    enemy: &Enemy,
    notes_found: usize,
) {
    let dx = enemy.pos.x - player.pos.x;
    let dy = enemy.pos.y - player.pos.y;
    let distance = (dx * dx + dy * dy).sqrt();
    let angle_to_enemy = dy.atan2(dx);
    let angle_delta = angle_difference(angle_to_enemy, player.a);

    if angle_delta.abs() > FOV / 2.0 {
        return;
    }

    let wall_hit = cast_ray(maze, player, angle_to_enemy, BLOCK_SIZE);
    if wall_hit.distance + 10.0 < distance {
        return;
    }

    draw_shadow_sprite(framebuffer, angle_delta, distance, notes_found);
}

fn draw_shadow_sprite(
    framebuffer: &mut Framebuffer,
    angle_delta: f32,
    distance: f32,
    notes_found: usize,
) {
    let screen_x = ((angle_delta + FOV / 2.0) / FOV * SCREEN_WIDTH as f32) as isize;
    let sprite_height = (BLOCK_SIZE as f32 * SCREEN_HEIGHT as f32 / distance.max(1.0) * 0.9)
        .min(SCREEN_HEIGHT as f32 * 0.9) as usize;
    let sprite_width = (sprite_height / 3).max(10);
    let y_start = SCREEN_HEIGHT as isize / 2 - sprite_height as isize / 2;
    let x_start = screen_x - sprite_width as isize / 2;

    fill_rect_safe(
        framebuffer,
        x_start,
        y_start,
        sprite_width,
        sprite_height,
        0x050505,
    );
    fill_rect_safe(
        framebuffer,
        x_start + sprite_width as isize / 4,
        y_start + sprite_height as isize / 5,
        (sprite_width / 6).max(2),
        (sprite_height / 12).max(2),
        0x9A0000,
    );
    fill_rect_safe(
        framebuffer,
        x_start + sprite_width as isize * 3 / 5,
        y_start + sprite_height as isize / 5,
        (sprite_width / 6).max(2),
        (sprite_height / 12).max(2),
        0x9A0000,
    );

    if notes_found > 2 {
        fill_rect_safe(
            framebuffer,
            x_start - 4,
            y_start + sprite_height as isize / 2,
            sprite_width + 8,
            4,
            0x240000,
        );
    }
}

fn fill_rect_safe(
    framebuffer: &mut Framebuffer,
    x: isize,
    y: isize,
    width: usize,
    height: usize,
    color: u32,
) {
    framebuffer.set_current_color(color);

    for py in y..y + height as isize {
        for px in x..x + width as isize {
            if px >= 0 && py >= 0 {
                framebuffer.point(px as usize, py as usize);
            }
        }
    }
}

fn render_minimap(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player, enemy: &Enemy) {
    let block = BLOCK_SIZE / MINIMAP_SCALE;
    let padding = 10;

    for (row, line) in maze.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            framebuffer.set_current_color(map_color(cell));
            framebuffer.fill_rect(padding + col * block, padding + row * block, block, block);
        }
    }

    framebuffer.set_current_color(0xFFDD00);
    let px = padding + (player.pos.x as usize / MINIMAP_SCALE);
    let py = padding + (player.pos.y as usize / MINIMAP_SCALE);
    framebuffer.fill_rect(px.saturating_sub(2), py.saturating_sub(2), 5, 5);

    framebuffer.set_current_color(0xAA0000);
    let ex = padding + (enemy.pos.x as usize / MINIMAP_SCALE);
    let ey = padding + (enemy.pos.y as usize / MINIMAP_SCALE);
    framebuffer.fill_rect(ex.saturating_sub(2), ey.saturating_sub(2), 5, 5);

    framebuffer.set_current_color(0xFFDD00);
    for i in 0..5 {
        let fraction = i as f32 / 4.0;
        let angle = player.a - FOV / 2.0 + FOV * fraction;
        let hit = cast_ray(maze, player, angle, BLOCK_SIZE);
        let hx = padding + (hit.pos.x as usize / MINIMAP_SCALE);
        let hy = padding + (hit.pos.y as usize / MINIMAP_SCALE);
        framebuffer.line(px, py, hx, hy);
    }
}

fn map_color(cell: char) -> u32 {
    match cell {
        '#' => 0x1D1D1D,
        'R' => 0x5A2424,
        'B' => 0x202846,
        'M' => 0x3A2845,
        'T' => 0x2F3D2B,
        'g' | 'G' => 0x0E7A35,
        'n' => 0x8A0F0F,
        _ => 0xB9B6AC,
    }
}

fn render_welcome_screen(framebuffer: &mut Framebuffer, selected_level: usize) {
    framebuffer.set_current_color(0x09090D);
    framebuffer.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);

    framebuffer.set_current_color(0x16151F);
    framebuffer.fill_rect(100, 90, SCREEN_WIDTH - 200, SCREEN_HEIGHT - 180);

    draw_text(framebuffer, "NIGHT NOTES", 250, 150, 8, 0xC8C3B8);
    draw_text(
        framebuffer,
        &format!("NIVEL {}", selected_level + 1),
        360,
        230,
        5,
        0x8A0F0F,
    );
    draw_text(
        framebuffer,
        "BUSCA LAS NOTAS Y ESCAPA",
        170,
        270,
        4,
        0xA8A095,
    );
    draw_text(
        framebuffer,
        "WASD MOVER   MOUSE GIRAR",
        180,
        330,
        4,
        0x7E7A72,
    );
    draw_text(framebuffer, "1 2 3 CAMBIAR NIVEL", 225, 380, 4, 0x7E7A72);
    draw_text(framebuffer, "ENTER PARA INICIAR", 245, 410, 5, 0x8A0F0F);
}

fn render_success_screen(
    framebuffer: &mut Framebuffer,
    selected_level: usize,
    notes_found: usize,
    total_notes: usize,
) {
    framebuffer.set_current_color(0x071009);
    framebuffer.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);

    framebuffer.set_current_color(0x102016);
    framebuffer.fill_rect(110, 110, SCREEN_WIDTH - 220, SCREEN_HEIGHT - 220);

    draw_text(framebuffer, "ESCAPASTE", 300, 190, 8, 0xD0D0C8);
    draw_text(
        framebuffer,
        &format!("NIVEL {}", selected_level + 1),
        360,
        270,
        5,
        0x0E7A35,
    );
    draw_text(
        framebuffer,
        &format!("NOTAS {}/{}", notes_found, total_notes),
        330,
        340,
        5,
        0xC8C3B8,
    );
    draw_text(framebuffer, "ESC PARA SALIR", 300, 410, 4, 0x7E7A72);
}

fn render_game_over_screen(framebuffer: &mut Framebuffer) {
    framebuffer.set_current_color(0x0B0303);
    framebuffer.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);

    framebuffer.set_current_color(0x190707);
    framebuffer.fill_rect(120, 120, SCREEN_WIDTH - 240, SCREEN_HEIGHT - 240);

    draw_text(framebuffer, "TE ENCONTRO", 260, 190, 8, 0x9A0000);
    draw_text(framebuffer, "ENTER REINTENTAR", 260, 330, 5, 0xC8C3B8);
    draw_text(framebuffer, "ESC PARA SALIR", 300, 410, 4, 0x7E7A72);
}

fn draw_text(
    framebuffer: &mut Framebuffer,
    text: &str,
    x: usize,
    y: usize,
    scale: usize,
    color: u32,
) {
    let mut cursor_x = x;

    for character in text.chars() {
        if character == ' ' {
            cursor_x += 4 * scale;
            continue;
        }

        draw_char(framebuffer, character, cursor_x, y, scale, color);
        cursor_x += 4 * scale;
    }
}

fn draw_char(
    framebuffer: &mut Framebuffer,
    character: char,
    x: usize,
    y: usize,
    scale: usize,
    color: u32,
) {
    let glyph = glyph(character);
    framebuffer.set_current_color(color);

    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..3 {
            if bits & (1 << (2 - col)) != 0 {
                framebuffer.fill_rect(x + col * scale, y + row * scale, scale, scale);
            }
        }
    }
}

fn glyph(character: char) -> [u8; 5] {
    match character.to_ascii_uppercase() {
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b111, 0b111, 0b101],
        'O' => [0b010, 0b101, 0b101, 0b101, 0b010],
        'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'Q' => [0b010, 0b101, 0b101, 0b111, 0b011],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b110, 0b001, 0b010, 0b100, 0b111],
        '3' => [0b110, 0b001, 0b010, 0b001, 0b110],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b110, 0b001, 0b110],
        '6' => [0b011, 0b100, 0b110, 0b101, 0b010],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b010, 0b101, 0b010, 0b101, 0b010],
        '9' => [0b010, 0b101, 0b011, 0b001, 0b110],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        _ => [0b000, 0b000, 0b000, 0b000, 0b000],
    }
}
