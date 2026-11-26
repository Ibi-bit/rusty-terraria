//! Minimal player body: gravity, falling and vertical tile collision.
//!
//! This is the dry, input-free slice of `Player.Update`: per tick the oracle
//! adds gravity, clamps the fall speed, then moves the body and resolves it
//! against solid tiles. Only the vertical path is ported; horizontal movement,
//! slopes, platforms, half bricks and step-up/down are absent.
//!
//! shortcut: solidity is the small `Main.tileSolid` subset in `is_solid`, and
//! tiles are full-size blocks; upgrade when `Tile` carries slopes, half bricks
//! and actuation.

use crate::world::TileGrid;

/// `Player.defaultGravity`.
const GRAVITY: f32 = 0.4;
/// `Player.Update` sets `maxFallSpeed = 10f` then adds `0.01f`.
const MAX_FALL_SPEED: f32 = 10.0 + 0.01;
/// Tile size in pixels.
const TILE: i32 = 16;

/// A two-dimensional `f32` vector, matching XNA's `Vector2` field layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// The part of `Player` that moves through the world.
#[derive(Clone, Debug)]
pub struct PlayerBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub width: i32,
    pub height: i32,
}

impl PlayerBody {
    #[must_use]
    pub fn new(position: Vec2, velocity: Vec2) -> Self {
        Self {
            position,
            velocity,
            // `Player.ResetEffects`: width = 20, height = 42.
            width: 20,
            height: 42,
        }
    }

    /// One oracle `Player.Update` tick for a dry player with no input.
    pub fn step(&mut self, world: &TileGrid) {
        self.velocity.y += GRAVITY;
        if self.velocity.y > MAX_FALL_SPEED {
            self.velocity.y = MAX_FALL_SPEED;
        }

        // `DryCollision` takes its direct path while speed stays under the
        // 16 px substep limit, which the 10.01 px fall cap always satisfies.
        self.velocity.y = vertical_collision(
            world,
            self.position,
            self.velocity.y,
            self.width,
            self.height,
        );
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
    }
}

/// `Main.tileSolid` for the tile types this fall recording touches.
///
/// shortcut: only the decorative non-solid types in this recording's column
/// are known (plants and item piles); upgrade to the full `Main.tileSolid`
/// table once other recordings need it.
fn is_solid(tile: &crate::world::Tile) -> bool {
    tile.active && !matches!(tile.tile_type, 3 | 185 | 186 | 187)
}

/// Vertical part of `Collision.TileCollision` for full solid tiles.
fn vertical_collision(
    world: &TileGrid,
    position: Vec2,
    velocity_y: f32,
    width: i32,
    height: i32,
) -> f32 {
    let mut result = velocity_y;
    let target_y = position.y + velocity_y;

    let start_x = ((position.x / TILE as f32) as i32 - 1).clamp(0, world.width - 1);
    let end_x = (((position.x + width as f32) / TILE as f32) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / TILE as f32) as i32 - 1).clamp(0, world.height - 40);
    let end_y =
        (((position.y + height as f32) / TILE as f32) as i32 + 2).clamp(0, world.height - 40);

    // The oracle scans from below and keeps the highest (smallest y) hit.
    let mut floor_y = (end_y + 3) as f32 * TILE as f32;

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            if !is_solid(tile) {
                continue;
            }

            let tile_x = (x * TILE) as f32;
            let tile_y = (y * TILE) as f32;
            if !(position.x + width as f32 > tile_x
                && position.x < tile_x + TILE as f32
                && target_y + height as f32 > tile_y
                && target_y < tile_y + TILE as f32)
            {
                continue;
            }

            if position.y + height as f32 <= tile_y && floor_y > tile_y {
                // Landing from above.
                result = tile_y - (position.y + height as f32);
                floor_y = tile_y;
            } else if position.y >= tile_y + TILE as f32 {
                // Hitting a ceiling from below (`gravDir == 1` adds 0.01).
                result = tile_y + TILE as f32 - position.y + 0.01;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a TRTL fixture with one solid row at `floor_y`.
    fn grid(width: i32, height: i32, floor_y: i32) -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for _ in 0..width {
            for y in 0..height {
                bytes.extend_from_slice(&1u16.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(y == floor_y));
            }
        }
        TileGrid::from_trtl(&bytes).expect("valid test grid")
    }

    #[test]
    fn falls_and_lands_on_a_solid_row() {
        let world = grid(4, 100, 50);
        let mut body = PlayerBody::new(Vec2::ZERO, Vec2::ZERO);
        for _ in 0..100 {
            body.step(&world);
        }

        assert_eq!(body.position.y, 50.0 * TILE as f32 - body.height as f32);
        assert_eq!(body.velocity.y, 0.0);
    }
}
