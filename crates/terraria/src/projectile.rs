//! Projectile physics, ported from `Projectile.Update` and `AI_001`.
//!
//! Only the wooden arrow (type 1, aiStyle 1) is ported: generic arrow gravity
//! after 15 ticks, terminal fall speed, world-bounds despawn and lifetime.
//! Rotation is not dumped, so it is not modelled.

use crate::world::TileGrid;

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

        // HandleMovement → UpdatePosition. The recorded arrow stays airborne;
        // shortcut: tile collision is not ported, add it with the collision port.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
