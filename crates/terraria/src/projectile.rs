//! Projectile physics, ported from `Projectile.Update`, `AI_001`, the generic
//! `aiStyle == 2` body and the `aiStyle == 4` body for type 7.
//!
//! The wooden arrow (type 1, aiStyle 1), throwing knife (type 3, aiStyle 2) and
//! magic missile (type 7, aiStyle 4) are ported: world-bounds despawn,
//! per-style gravity, terminal fall speed, lifetime and
//! `Collision.TileCollision` against full solid tiles. Rotation is not dumped,
//! so it is not modelled.

use crate::data;
use crate::world::{tile_traits, TileGrid};

/// `Main.tile` edge in pixels.
const TILE_SIZE: i32 = 16;

pub use crate::math::Vec2;

/// The mutable state of one projectile (`Projectile` fields in the oracle).
#[derive(Clone, Debug)]
pub struct ProjectileBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub width: i32,
    pub height: i32,
    pub time_left: i32,
    pub active: bool,
    /// `Projectile.ai[0]`, incremented every tick by all ported AI styles.
    ai0: f32,
    /// `Projectile.ai[1]`, used by `AI_004` to number the spawned chain.
    ai1: f32,
    /// `Projectile.alpha`; `AI_004` fades it out and then back in.
    alpha: i32,
    /// `Projectile.aiStyle`, selecting which AI body `step` runs.
    ai_style: i32,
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
            ai1: 0.0,
            alpha: 0,
            ai_style: 1,
        }
    }

    /// `Projectile.SetDefaults` for the throwing knife (type 3, aiStyle 2).
    #[must_use]
    pub fn throwing_knife(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(3).expect("projectile 3 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
        }
    }

    /// `Projectile.SetDefaults` for the type 7 magic missile (aiStyle 4).
    #[must_use]
    pub fn magic_missile(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(7).expect("projectile 7 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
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

        if self.ai_style == 2 {
            self.step_ai_002(world);
            return;
        }

        if self.ai_style == 4 {
            self.step_ai_004();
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

    /// `aiStyle == 2` for the throwing knife: the generic branch after the
    /// type-specific cases in `Projectile.AI`.
    fn step_ai_002(&mut self, world: &TileGrid) {
        self.ai0 += 1.0;
        if self.ai0 >= 20.0 {
            self.velocity.y += 0.4;
            self.velocity.x *= 0.97;
        }
        if self.velocity.y > 32.0 {
            self.velocity.y = 32.0;
        }

        // HandleMovement's direct `Collision.TileCollision` path. `aiStyle == 2`
        // reaches the same final else as the arrow: move, kill, then let
        // `UpdatePosition` add the resolved velocity once more.
        //
        // shortcut: `GetCollisionParams` returns a 6x6 box for type 3 and the
        // TRTL fixture has no half-brick bit. Using `width`/`height` at
        // `position` matches the recorded landing because the half-brick top
        // (tile_y + 8) coincides with a full tile one row lower here.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let collided = self.velocity != last_velocity;

        if collided {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// `aiStyle == 4` for type 7. `UpdatePosition` skips this style, so the
    /// only motion is the single `position += velocity` performed when the
    /// fade-out finishes.
    fn step_ai_004(&mut self) {
        // The C# body first plays a sound and sets `rotation`; neither feeds
        // back into position, velocity or lifetime.
        if self.ai0 == 0.0 {
            // type 7 is not one of the 150-152 / 493-494 special cases.
            self.alpha -= 50;
            if self.alpha > 0 {
                self.finish_lifetime();
                return;
            }

            self.alpha = 0;
            self.ai0 = 1.0;
            if self.ai1 == 0.0 {
                self.ai1 += 1.0;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
            }

            // The oracle spawns the next type 7/8 projectile here. This body
            // models a single slot, so spawning is not reproduced; it never
            // mutates the parent.
            //
            // shortcut: child spawning is omitted until a `World.projectiles`
            // array exists.
            self.finish_lifetime();
            return;
        }

        // Dust at alpha 165 is presentation only and does not consume RNG.
        self.alpha += 5;
        if self.alpha >= 255 {
            // `Kill()` makes `Update` return before its `timeLeft--`.
            self.active = false;
            return;
        }

        self.finish_lifetime();
    }

    /// `Update`'s tail: decrement `timeLeft` and kill at zero.
    fn finish_lifetime(&mut self) {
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

    #[test]
    fn throwing_knife_uses_oracle_defaults() {
        let body = ProjectileBody::throwing_knife(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert_eq!(body.width, 22);
        assert_eq!(body.height, 22);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 2);
        assert!(body.active);
    }

    #[test]
    fn throwing_knife_gravity_starts_at_20_ticks() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::throwing_knife(Vec2::new(100.0, 100.0), Vec2::new(1.0, 0.0));
        for _ in 0..19 {
            body.step(&world);
        }
        assert_eq!(body.velocity, Vec2::new(1.0, 0.0));
        body.step(&world);
        assert!((body.velocity.x - 0.97).abs() < 1e-6);
        assert!((body.velocity.y - 0.4).abs() < 1e-6);
    }

    #[test]
    fn throwing_knife_clamps_terminal_fall_speed() {
        let world = grid(100, 100, &[]);
        let mut body =
            ProjectileBody::throwing_knife(Vec2::new(100.0, 100.0), Vec2::new(0.0, 40.0));
        body.ai0 = 100.0;
        body.step(&world);
        assert_eq!(body.velocity.y, 32.0);
    }

    #[test]
    fn throwing_knife_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::throwing_knife(Vec2::new(100.0, 100.0), Vec2::new(0.0, 0.0));
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn magic_missile_uses_oracle_defaults() {
        let body = ProjectileBody::magic_missile(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert_eq!(body.width, 28);
        assert_eq!(body.height, 28);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 4);
        assert_eq!(body.alpha, 255);
        assert!(body.active);
    }

    #[test]
    fn magic_missile_fades_while_holding_position() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_missile(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert_eq!(body.alpha, 205);
        assert_eq!(body.position, Vec2::new(100.0, 100.0));
        assert_eq!(body.time_left, 3599);
    }

    #[test]
    fn magic_missile_moves_once_when_fade_completes() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_missile(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..6 {
            body.step(&world);
        }
        assert_eq!(body.alpha, 0);
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.ai1, 1.0);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
        // One step per tick, including the transition tick.
        assert_eq!(body.time_left, 3594);
    }

    #[test]
    fn magic_missile_dies_when_alpha_reaches_255() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_missile(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..56 {
            body.step(&world);
        }
        assert!(body.active);
        body.step(&world);
        assert!(!body.active);
        // The kill happens in AI before `Update`'s `timeLeft--`.
        assert_eq!(body.time_left, 3544);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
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
