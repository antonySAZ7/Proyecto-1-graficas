use nalgebra_glm::Vec2;

use crate::maze::{Maze, cell_at, is_wall};
use crate::player::Player;

pub struct RayHit {
    pub pos: Vec2,
    pub distance: f32,
    pub cell: char,
}

pub fn cast_ray(maze: &Maze, player: &Player, angle: f32, block_size: usize) -> RayHit {
    const STEP_SIZE: f32 = 2.0;
    const MAX_DISTANCE: f32 = 1200.0;

    let mut distance = 0.0;
    let direction_x = angle.cos();
    let direction_y = angle.sin();
    let mut pos = player.pos;

    while distance < MAX_DISTANCE {
        pos.x = player.pos.x + direction_x * distance;
        pos.y = player.pos.y + direction_y * distance;

        match cell_at(maze, pos.x, pos.y, block_size) {
            Some(cell) if is_wall(cell) => {
                return RayHit {
                    pos,
                    distance,
                    cell,
                };
            }
            Some(_) => {}
            None => {
                return RayHit {
                    pos,
                    distance,
                    cell: '#',
                };
            }
        }

        distance += STEP_SIZE;
    }

    RayHit {
        pos,
        distance: MAX_DISTANCE,
        cell: '#',
    }
}
