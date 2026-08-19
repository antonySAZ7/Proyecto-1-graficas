mod audio;
mod caster;
mod framebuffer;
mod maze;
mod player;

use minifb::{Key, MouseMode, Window, WindowOptions};
use std::f32::consts::PI;
use std::time::{Duration, Instant};

use crate::audio::Audio;
use crate::caster::{RayHit, cast_ray};
use crate::framebuffer::Framebuffer;
use crate::maze::{Maze, cell_at, load_maze, normalize_angle};
use crate::player::{Player, process_events};

const BLOCK_SIZE: usize = 64;
const SCREEN_WIDTH: usize = 900;
const SCREEN_HEIGHT: usize = 600;
const FOV: f32 = PI / 3.0;
const NUM_RAYS: usize = SCREEN_WIDTH;
const MINIMAP_SCALE: usize = 6;

#[derive(Clone, Copy)]
enum GameState {
    Welcome,
    Playing,
    Success,
}

fn main() {
    let (mut maze, mut player) = load_maze("./maze.txt", BLOCK_SIZE);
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
    let total_notes = count_notes(&maze);
    let mut notes_found = 0;
    let mut frame_count = 0;
    let mut current_fps = 0;
    let mut fps_timer = Instant::now();
    let mut game_state = GameState::Welcome;
    let audio = Audio::new();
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
                if window.is_key_down(Key::Enter) {
                    if let Some(audio) = &audio {
                        audio.start_background();
                    }
                    game_state = GameState::Playing;
                }

                framebuffer.clear();
                render_welcome_screen(&mut framebuffer);
                window.set_title("Night Notes - Presiona Enter");
            }
            GameState::Playing => {
                process_events(&window, &mut player, &maze, BLOCK_SIZE, mouse_delta_x);
                player.a = normalize_angle(player.a);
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

                framebuffer.clear();
                render_first_person(&mut framebuffer, &maze, &player);
                render_minimap(&mut framebuffer, &maze, &player);

                window.set_title(&format!(
                    "Night Notes - FPS: {} - Notas: {}/{}",
                    current_fps, notes_found, total_notes
                ));
            }
            GameState::Success => {
                framebuffer.clear();
                render_success_screen(&mut framebuffer, notes_found, total_notes);
                window.set_title("Night Notes - Escapaste");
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

fn reached_goal(maze: &Maze, player: &Player) -> bool {
    cell_at(maze, player.pos.x, player.pos.y, BLOCK_SIZE)
        .is_some_and(|cell| cell == 'g' || cell == 'G')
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

fn render_minimap(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player) {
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

fn render_welcome_screen(framebuffer: &mut Framebuffer) {
    framebuffer.set_current_color(0x09090D);
    framebuffer.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);

    framebuffer.set_current_color(0x16151F);
    framebuffer.fill_rect(100, 90, SCREEN_WIDTH - 200, SCREEN_HEIGHT - 180);

    draw_text(framebuffer, "NIGHT NOTES", 250, 150, 8, 0xC8C3B8);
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
    draw_text(framebuffer, "ENTER PARA INICIAR", 245, 410, 5, 0x8A0F0F);
}

fn render_success_screen(framebuffer: &mut Framebuffer, notes_found: usize, total_notes: usize) {
    framebuffer.set_current_color(0x071009);
    framebuffer.fill_rect(0, 0, SCREEN_WIDTH, SCREEN_HEIGHT);

    framebuffer.set_current_color(0x102016);
    framebuffer.fill_rect(110, 110, SCREEN_WIDTH - 220, SCREEN_HEIGHT - 220);

    draw_text(framebuffer, "ESCAPASTE", 300, 190, 8, 0xD0D0C8);
    draw_text(
        framebuffer,
        &format!("NOTAS {}/{}", notes_found, total_notes),
        330,
        310,
        5,
        0xC8C3B8,
    );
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
