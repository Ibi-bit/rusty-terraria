//! Oracle replay of the Leaf Blower (type 206, aiStyle 40).
//!
//! `NewProjectile` seeds `ai[0]`/`ai[1]` from `Main.rand`, but the dump format
//! records the shared `Main.rand` state, not the projectile's `localAI` or
//! `ai` arrays. The two spawn draws are therefore recovered from the last two
//! entries of the tick-0 seed array. The projectile AI draws from the
//! per-subsystem `"UpdateProjectiles"` stream, seeded
//! `1234567 ^ "UpdateProjectiles".GetHashCode()`; Mono 6.12 gives seed
//! 561650877, whose first two draws are 22 and 43.

use std::fs;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria_dump::{Dump, DumpHeader};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
const PROJECTILE_RNG_SEED: i32 = 561_650_877;
/// The recorder's printed end position, rounded to six significant digits.
const FINAL_POSITION: Vec2 = Vec2::new(33_740.007_812_5, 3_105.25);

/// `UnifiedRandom.Sample` multiplier.
const SAMPLE_SCALE: f64 = 4.656_612_875_245_797e-10;

/// Recovers `ai[0]`/`ai[1]` from the two `Next(-100, 101)` draws that
/// `NewProjectile` made just before the tick-0 dump. Each draw overwrites one
/// seed-array entry with its result, so the previous entry holds the first
/// draw and the current `inext` entry the second.
fn spawn_ai(header: &DumpHeader) -> (f32, f32) {
    let inext = (header.rng_inext % 56) as usize;
    let previous = if inext == 0 { 55 } else { inext - 1 };
    let draw = |index: usize| {
        let sample = f64::from(header.rng_seed_array[index]) * SAMPLE_SCALE;
        ((sample * 201.0) as i32 - 100) as f32 * 0.0005
    };
    (draw(previous), draw(inext))
}

#[test]
fn leaf_blower_matches_oracle() {
    let Ok(dumps_dir) = std::env::var("ORACLE_DUMPS") else {
        return;
    };
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::with_capacity((LAST_TICK - FIRST_TICK + 1) as usize);
    for tick in FIRST_TICK..=LAST_TICK {
        let path = format!("{dumps_dir}/tick-{tick:06}.bin");
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
        dumps.push(Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}")));
    }

    let start_dump = &dumps[FIRST_TICK as usize];
    let start = start_dump
        .projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 206)
        .expect("tick 0 has a Leaf Blower");
    let (ai0, ai1) = spawn_ai(&start_dump.header);
    let mut body = ProjectileBody::leaf_blower(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
        ai0,
        ai1,
        UnifiedRandom::new(PROJECTILE_RNG_SEED),
    );
    body.time_left = start.life;
    body.active = start.active;

    let mut mismatches = 0;
    for tick in (FIRST_TICK + 1)..=LAST_TICK {
        body.step(&world);
        let want = dumps[tick as usize]
            .projectiles
            .iter()
            .find(|projectile| projectile.projectile_type == 206)
            .unwrap_or_else(|| panic!("tick {tick} has no Leaf Blower"));

        let position_error = (body.position.x - want.position[0])
            .abs()
            .max((body.position.y - want.position[1]).abs());
        let velocity_error = (body.velocity.x - want.velocity[0])
            .abs()
            .max((body.velocity.y - want.velocity[1]).abs());
        if position_error > TOLERANCE {
            println!(
                "tick {tick} position: expected ({}, {}), actual ({}, {})",
                want.position[0], want.position[1], body.position.x, body.position.y
            );
            mismatches += 1;
        }
        if velocity_error > TOLERANCE {
            println!(
                "tick {tick} velocity: expected ({}, {}), actual ({}, {})",
                want.velocity[0], want.velocity[1], body.velocity.x, body.velocity.y
            );
            mismatches += 1;
        }
        if body.time_left != want.life {
            println!(
                "tick {tick} life: expected {}, actual {}",
                want.life, body.time_left
            );
            mismatches += 1;
        }
        if body.active != want.active {
            println!(
                "tick {tick} active: expected {}, actual {}",
                want.active, body.active
            );
            mismatches += 1;
        }
    }

    assert_eq!(mismatches, 0, "{mismatches} field mismatches");
    assert!(
        body.active,
        "Leaf Blower should still be active at tick 100"
    );
    assert!(
        (body.position.x - FINAL_POSITION.x).abs() <= TOLERANCE
            && (body.position.y - FINAL_POSITION.y).abs() <= TOLERANCE,
        "final position ({}, {}) should be ({}, {})",
        body.position.x,
        body.position.y,
        FINAL_POSITION.x,
        FINAL_POSITION.y
    );
}
