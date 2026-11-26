//! Oracle replay of the type 23 Harpoon (`aiStyle 13`).
//!
//! The oracle spawns it with owner 255, whose dummy player is far outside the
//! 2000 px leash, so the first `Update` kills it. `HandleMovement` still moves
//! the body once, to (33522, 3772), and no later dump lists it.

use std::fs;
use std::path::Path;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::{Dump, ProjectileState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn harpoon(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 23)
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
    if (expected - actual).abs() > TOLERANCE {
        println!("tick {tick} {field}: expected {expected}, actual {actual}");
        *mismatches += 1;
    }
}

#[test]
fn harpoon_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj23-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = harpoon(&dumps[FIRST_TICK as usize]).expect("tick 0 has a Harpoon");
    assert_eq!(start.ai_style, 13);
    let mut body = ProjectileBody::harpoon(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    // Tick 0 itself must already match the recorded initial state.
    assert_eq!(
        body.position,
        Vec2::new(start.position[0], start.position[1])
    );
    assert_eq!(
        body.velocity,
        Vec2::new(start.velocity[0], start.velocity[1])
    );
    assert_eq!(body.time_left, start.life);
    assert_eq!(body.active, start.active);

    let mut mismatches = 0;
    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match harpoon(expected) {
            Some(want) => {
                assert_close(
                    tick as u64,
                    "position.x",
                    want.position[0],
                    body.position.x,
                    &mut mismatches,
                );
                assert_close(
                    tick as u64,
                    "position.y",
                    want.position[1],
                    body.position.y,
                    &mut mismatches,
                );
                assert_close(
                    tick as u64,
                    "velocity.x",
                    want.velocity[0],
                    body.velocity.x,
                    &mut mismatches,
                );
                assert_close(
                    tick as u64,
                    "velocity.y",
                    want.velocity[1],
                    body.velocity.y,
                    &mut mismatches,
                );
                if want.life != body.time_left {
                    println!(
                        "tick {tick} life: expected {}, actual {}",
                        want.life, body.time_left
                    );
                    mismatches += 1;
                }
                if want.active != body.active {
                    println!(
                        "tick {tick} active: expected {}, actual {}",
                        want.active, body.active
                    );
                    mismatches += 1;
                }
            }
            None => assert!(
                !body.active,
                "tick {tick}: projectile is gone from the dump but the model is still active"
            ),
        }
    }
    assert_eq!(mismatches, 0, "{mismatches} field mismatches");

    // The oracle harness reports the inactive body at (33522, 3772).
    assert!(!body.active, "Harpoon should be inactive at tick 100");
    assert!(
        (body.position.x - 33_522.0).abs() <= TOLERANCE
            && (body.position.y - 3_772.0).abs() <= TOLERANCE,
        "final position ({}, {}) should be (33522, 3772)",
        body.position.x,
        body.position.y
    );
}
