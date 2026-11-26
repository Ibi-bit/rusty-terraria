//! Projectile physics, ported from `Projectile.Update` and `AI_001`.
//!
//! Only the wooden arrow (type 1, aiStyle 1) is ported: generic arrow gravity
//! after 15 ticks, terminal fall speed, world-bounds despawn, lifetime and
//! `Collision.TileCollision` against full solid tiles. Rotation is not dumped,
//! so it is not modelled.

use crate::world::{tile_traits, TileGrid};

/// `Main.tile` edge in pixels.
const TILE_SIZE: i32 = 16;

/// A 2D vector with the same float semantics as `Microsoft.Xna.Framework.Vector2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// The mutable state of one projectile (`Projectile` fields in the oracle).
#[derive(Clone, Debug)]
pub struct ProjectileBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub width: i32,
    pub height: i32,
    pub time_left: i32,
    pub active: bool,
    /// `Projectile.ai[0]`, incremented every tick by the generic arrow branch.
    ai0: f32,
}

impl ProjectileBody {
    /// `Projectile.SetDefaults` for `ProjectileID.WoodenArrowFriendly`.
    #[must_use]
    pub fn wooden_arrow(position: Vec2, velocity: Vec2) -> Self {
        Self {
            position,
            velocity,
            width: 10,
            height: 10,
            time_left: 1200,
            active: true,
            ai0: 0.0,
        }
    }

    /// One `Projectile.Update` tick: `AI_001`, movement, then lifetime.
    pub fn step(&mut self, world: &TileGrid) {
        if !self.active {
            return;
        }

        // Update despawns a projectile that leaves the world before its AI runs.
        let right = (world.width * 16) as f32;
        let bottom = (world.height * 16) as f32;
        if self.position.x <= 0.0
            || self.position.x + self.width as f32 >= right
            || self.position.y <= 0.0
            || self.position.y + self.height as f32 >= bottom
        {
            self.active = false;
            return;
        }

        // AI_001: `flag3` is true for type 1, so `ai[0]++` each tick. Gravity
        // starts once it reaches 15 and the counter is pinned there.
        self.ai0 += 1.0;
        if self.ai0 >= 15.0 {
            self.ai0 = 15.0;
            self.velocity.y += 0.1;
        }
        // AI_001 tail: only the downward terminal velocity is clamped for type 1.
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        // HandleMovement: `tileCollide` is true and the arrow is dry, so it
        // takes the direct (non-substepped) `Collision.TileCollision` path.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let collided = self.velocity != last_velocity;

        if collided {
            // `aiStyle == 1` falls through to HandleMovement's final else:
            // move into the tile, then kill. HandleMovement still runs
            // UpdatePosition, which adds the resolved velocity once more
            // before Update returns on the now-inactive projectile.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }
}

/// `Main.tileSolid` plus top-only platforms (`frameY == 0`).
fn is_solid(tile: &crate::world::Tile) -> bool {
    if !tile.active {
        return false;
    }
    let tile_type = tile.tile_type as usize;
    tile_traits::SOLID.get(tile_type).copied().unwrap_or(false)
        || tile_traits::SOLID_TOP
            .get(tile_type)
            .copied()
            .unwrap_or(false)
}

/// `Collision.TileCollision` for full solid tiles with no slopes or half
/// bricks. This covers the recorded arrow's landing.
///
/// shortcut: slopes, half bricks, actuation, doors and the high-speed
/// substep path in `HandleMovement` are not ported; add them when a recorded
/// case reaches them.
fn tile_collision(
    world: &TileGrid,
    position: Vec2,
    velocity: Vec2,
    width: i32,
    height: i32,
) -> Vec2 {
    let mut result = velocity;
    let target = Vec2::new(position.x + velocity.x, position.y + velocity.y);

    let start_x = ((position.x / TILE_SIZE as f32) as i32 - 1).clamp(0, world.width - 1);
    let end_x =
        (((position.x + width as f32) / TILE_SIZE as f32) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / TILE_SIZE as f32) as i32 - 1).clamp(0, world.height - 40);
    let end_y =
        (((position.y + height as f32) / TILE_SIZE as f32) as i32 + 2).clamp(0, world.height - 40);

    let mut left_hit_x = -1;
    let mut left_hit_y = -1;
    let mut vertical_hit_x = -1;
    let mut vertical_hit_y = -1;
    // The oracle scans from below and keeps the highest (smallest y) floor.
    let mut floor_y = (end_y + 3) as f32 * TILE_SIZE as f32;

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            if !is_solid(tile) {
                continue;
            }
            let solid_top = tile_traits::SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false);

            let tile_x = (x * TILE_SIZE) as f32;
            let tile_y = (y * TILE_SIZE) as f32;
            let tile_height = TILE_SIZE as f32;

            if !(target.x + width as f32 > tile_x
                && target.x < tile_x + TILE_SIZE as f32
                && target.y + height as f32 > tile_y
                && target.y < tile_y + tile_height)
            {
                continue;
            }

            if position.y + height as f32 <= tile_y {
                // Landing from above.
                if floor_y > tile_y {
                    vertical_hit_x = x;
                    vertical_hit_y = y;
                    if vertical_hit_x != left_hit_x {
                        result.y = tile_y - (position.y + height as f32);
                        floor_y = tile_y;
                    }
                }
            } else if position.x + width as f32 <= tile_x && !solid_top {
                left_hit_x = x;
                left_hit_y = y;
                if left_hit_y != vertical_hit_y {
                    result.x = tile_x - (position.x + width as f32);
                }
                if vertical_hit_x == left_hit_x {
                    result.y = velocity.y;
                }
            } else if position.x >= tile_x + TILE_SIZE as f32 && !solid_top {
                left_hit_x = x;
                left_hit_y = y;
                if left_hit_y != vertical_hit_y {
                    result.x = tile_x + TILE_SIZE as f32 - position.x;
                }
                if vertical_hit_x == left_hit_x {
                    result.y = velocity.y;
                }
            } else if position.y >= tile_y + tile_height && !solid_top {
                vertical_hit_x = x;
                vertical_hit_y = y;
                result.y = tile_y + tile_height - position.y + 0.01;
                if vertical_hit_y == left_hit_y {
                    result.x = velocity.x;
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a TRTL fixture with `solid` tiles at the listed coordinates.
    fn grid(width: i32, height: i32, solid: &[(i32, i32)]) -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for x in 0..width {
            for y in 0..height {
                let active = solid.contains(&(x, y));
                bytes.extend_from_slice(&1u16.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(active));
            }
        }
        TileGrid::from_trtl(&bytes).expect("valid test grid")
    }

    #[test]
    fn tile_collision_lands_on_floor() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        // Above the floor and moving into it: the result is the remaining
        // downward distance to the tile top.
        let result = tile_collision(&world, Vec2::new(10.0, 305.0), Vec2::new(2.0, 6.0), 10, 10);
        assert_eq!(result, Vec2::new(2.0, 5.0));
    }

    #[test]
    fn tile_collision_ignores_non_solid_tiles() {
        // Tile type 3 (`PLANTS`) is active but not solid.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&4i32.to_le_bytes());
        bytes.extend_from_slice(&100i32.to_le_bytes());
        for _ in 0..4 {
            for y in 0..100 {
                bytes.extend_from_slice(&3u16.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(y == 20));
            }
        }
        let world = TileGrid::from_trtl(&bytes).expect("valid test grid");
        let velocity = Vec2::new(2.0, 6.0);
        let result = tile_collision(&world, Vec2::new(10.0, 305.0), velocity, 10, 10);
        assert_eq!(result, velocity);
    }

    #[test]
    fn tile_collision_hits_ceiling() {
        let world = grid(4, 100, &[(0, 10), (1, 10), (2, 10), (3, 10)]);
        // Below the ceiling and moving up into it (`gravDir == 1` adds 0.01).
        let result = tile_collision(
            &world,
            Vec2::new(10.0, 180.0),
            Vec2::new(0.0, -10.0),
            10,
            10,
        );
        assert_eq!(result, Vec2::new(0.0, -3.99));
    }

    #[test]
    fn tile_collision_hits_left_side_of_wall() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let result = tile_collision(
            &world,
            Vec2::new(180.0, 100.0),
            Vec2::new(-10.0, 0.0),
            10,
            10,
        );
        assert_eq!(result, Vec2::new(-4.0, 0.0));
    }

    #[test]
    fn tile_collision_hits_right_side_of_wall() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let result = tile_collision(
            &world,
            Vec2::new(140.0, 100.0),
            Vec2::new(11.0, 0.0),
            10,
            10,
        );
        assert_eq!(result, Vec2::new(10.0, 0.0));
    }

    fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
        if (expected - actual).abs() > 1e-4 {
            println!("tick {tick} {field}: expected {expected}, actual {actual}");
            *mismatches += 1;
        }
    }

    #[test]
    fn wooden_arrow_matches_oracle() {
        let Ok(dumps) = std::env::var("ORACLE_DUMPS") else {
            return;
        };
        let tiles_path =
            std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
        let tiles = std::fs::read(&tiles_path).expect("read ORACLE_TILES");
        let world = TileGrid::from_trtl(&tiles).expect("parse ORACLE_TILES");

        let load = |tick: u64| {
            let path = format!("{dumps}/tick-{tick:06}.bin");
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let dump = terraria_dump::Dump::decode(&bytes).expect("decode dump");
            let projectile = dump
                .projectiles
                .iter()
                .find(|p| p.projectile_type == 1)
                .expect("wooden arrow in dump")
                .clone();
            (dump.header.tick, projectile)
        };

        let (tick, initial) = load(0);
        assert_eq!(tick, 0);
        let mut body = ProjectileBody::wooden_arrow(
            Vec2::new(initial.position[0], initial.position[1]),
            Vec2::new(initial.velocity[0], initial.velocity[1]),
        );
        body.time_left = initial.life;
        body.active = initial.active;

        let mut mismatches = 0;
        for tick in 1..=100 {
            body.step(&world);
            let (dump_tick, expected) = load(tick);
            assert_eq!(dump_tick, tick);
            assert_close(
                tick,
                "position.x",
                expected.position[0],
                body.position.x,
                &mut mismatches,
            );
            assert_close(
                tick,
                "position.y",
                expected.position[1],
                body.position.y,
                &mut mismatches,
            );
            assert_close(
                tick,
                "velocity.x",
                expected.velocity[0],
                body.velocity.x,
                &mut mismatches,
            );
            assert_close(
                tick,
                "velocity.y",
                expected.velocity[1],
                body.velocity.y,
                &mut mismatches,
            );
            if expected.life != body.time_left {
                println!(
                    "tick {tick} life: expected {}, actual {}",
                    expected.life, body.time_left
                );
                mismatches += 1;
            }
            if expected.active != body.active {
                println!(
                    "tick {tick} active: expected {}, actual {}",
                    expected.active, body.active
                );
                mismatches += 1;
            }
        }
        assert_eq!(mismatches, 0, "{mismatches} field mismatches");
    }
}
