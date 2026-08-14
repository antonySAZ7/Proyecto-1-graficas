use nalgebra_glm::Vec2;
use std::f32::consts::PI;
use std::fs::File;
use std::io::{BufRead, BufReader};

use crate::player::Player;

pub type Maze = Vec<Vec<char>>;

pub fn load_maze(filename: &str, block_size: usize) -> (Maze, Player) {
    let file = File::open(filename).expect("No se pudo abrir el archivo del laberinto");
    let reader = BufReader::new(file);

    let mut maze = Vec::new();
    let mut player_pos = None;

    for (row, line) in reader.lines().enumerate() {
        let line = line.expect("No se pudo leer una linea del laberinto");
        let mut cells = Vec::new();

        for (col, character) in line.chars().enumerate() {
            if character == 'p' || character == 'P' {
                let x = col * block_size + block_size / 2;
                let y = row * block_size + block_size / 2;
                player_pos = Some(Vec2::new(x as f32, y as f32));
                cells.push(' ');
            } else {
                cells.push(character);
            }
        }

        maze.push(cells);
    }

    let player = Player {
        pos: player_pos.expect("El laberinto necesita una p para el jugador"),
        a: 0.0,
    };

    (maze, player)
}

pub fn is_wall(cell: char) -> bool {
    matches!(cell, '#' | '+' | '-' | '|' | 'R' | 'B' | 'M' | 'T')
}

pub fn cell_at(maze: &Maze, x: f32, y: f32, block_size: usize) -> Option<char> {
    if x < 0.0 || y < 0.0 {
        return None;
    }

    let col = x as usize / block_size;
    let row = y as usize / block_size;

    maze.get(row).and_then(|line| line.get(col)).copied()
}

pub fn is_blocked_at(maze: &Maze, x: f32, y: f32, block_size: usize) -> bool {
    cell_at(maze, x, y, block_size).is_none_or(is_wall)
}

pub fn normalize_angle(angle: f32) -> f32 {
    angle.rem_euclid(2.0 * PI)
}
