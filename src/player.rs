use minifb::{Key, Window};
use nalgebra_glm::Vec2;
use std::f32::consts::PI;

use crate::maze::{Maze, is_blocked_at};

pub struct Player {
    pub pos: Vec2,
    pub a: f32,
}

pub fn process_events(
    window: &Window,
    player: &mut Player,
    maze: &Maze,
    block_size: usize,
    mouse_delta_x: f32,
) {
    const MOVE_SPEED: f32 = 6.0;
    const ROTATION_SPEED: f32 = PI / 40.0;
    const MOUSE_SENSITIVITY: f32 = 0.004;

    player.a += mouse_delta_x * MOUSE_SENSITIVITY;

    if window.is_key_down(Key::A) {
        player.a -= ROTATION_SPEED;
    }

    if window.is_key_down(Key::D) {
        player.a += ROTATION_SPEED;
    }

    if window.is_key_down(Key::W) {
        try_move(player, maze, block_size, MOVE_SPEED);
    }

    if window.is_key_down(Key::S) {
        try_move(player, maze, block_size, -MOVE_SPEED);
    }
}

fn try_move(player: &mut Player, maze: &Maze, block_size: usize, speed: f32) {
    let next_x = player.pos.x + speed * player.a.cos();
    let next_y = player.pos.y + speed * player.a.sin();

    if can_stand_at(maze, next_x, next_y, block_size) {
        player.pos.x = next_x;
        player.pos.y = next_y;
    }
}

fn can_stand_at(maze: &Maze, x: f32, y: f32, block_size: usize) -> bool {
    const PLAYER_RADIUS: f32 = 12.0;

    !is_blocked_at(maze, x - PLAYER_RADIUS, y - PLAYER_RADIUS, block_size)
        && !is_blocked_at(maze, x + PLAYER_RADIUS, y - PLAYER_RADIUS, block_size)
        && !is_blocked_at(maze, x - PLAYER_RADIUS, y + PLAYER_RADIUS, block_size)
        && !is_blocked_at(maze, x + PLAYER_RADIUS, y + PLAYER_RADIUS, block_size)
}
