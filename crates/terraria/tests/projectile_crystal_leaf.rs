//! Oracle replay of the type 227 Crystal Leaf Shot (`aiStyle 43`).
//!
//! The recorded crystal_leaf_shot damps its velocity, fades out and dies at tick 88.

use std::fs;
use std::path::Path;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::Dump;

const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;

fn close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut usize) {
    if (expected - actual).abs() > TOLERANCE {
        println!("tick {tick} {field}: expected {expected}, actual {actual}");
        *mismatches += 1;
    }
}

#[test]
fn crystal_leaf_shot_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj227-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let load = |tick: u64| {
        let path = format!("{dumps_dir}/tick-{tick:06}.bin");
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
        Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
    };

    let initial = load(0);
    let start = initial
        .projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 227)
        .expect("tick 0 has a Crystal Leaf Shot");
    let mut body = ProjectileBody::crystal_leaf_shot(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    let mut mismatches = 0;
    for tick in 1..=LAST_TICK {
        body.step(&world);
        let dump = load(tick);
        let Some(expected) = dump
            .projectiles
            .iter()
            .find(|projectile| projectile.projectile_type == 227)
        else {
            if body.active {
                println!("tick {tick} active: expected none, actual true");
                mismatches += 1;
            }
            continue;
        };
        close(tick, "position.x", expected.position[0], body.position.x, &mut mismatches);
        close(tick, "position.y", expected.position[1], body.position.y, &mut mismatches);
        close(tick, "velocity.x", expected.velocity[0], body.velocity.x, &mut mismatches);
        close(tick, "velocity.y", expected.velocity[1], body.velocity.y, &mut mismatches);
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
