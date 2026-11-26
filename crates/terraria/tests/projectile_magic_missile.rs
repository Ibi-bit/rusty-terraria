//! Oracle replay of the type 7 magic missile (`aiStyle 4`).
//!
//! The dump records the whole spawned chain; this test follows slot 0, the
//! original projectile, from spawn until `AI_004` fades it out.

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

fn slot_zero(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.index == 0)
}

#[test]
fn magic_missile_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj7-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = slot_zero(&dumps[FIRST_TICK as usize])
        .expect("tick 0 has the original magic missile in slot 0");
    assert_eq!(start.projectile_type, 7);
    assert_eq!(start.ai_style, 4);
    let mut body = ProjectileBody::magic_missile(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match slot_zero(expected) {
            Some(want) => {
                let position_error = (body.position.x - want.position[0])
                    .abs()
                    .max((body.position.y - want.position[1]).abs());
                let velocity_error = (body.velocity.x - want.velocity[0])
                    .abs()
                    .max((body.velocity.y - want.velocity[1]).abs());
                assert!(
                    position_error <= TOLERANCE
                        && velocity_error <= TOLERANCE
                        && body.time_left == want.life
                        && body.active == want.active,
                    "tick {tick}: expected pos=({}, {}) vel=({}, {}) life={} active={}, \
                     actual pos=({}, {}) vel=({}, {}) life={} active={} \
                     (position error {position_error}, velocity error {velocity_error})",
                    want.position[0],
                    want.position[1],
                    want.velocity[0],
                    want.velocity[1],
                    want.life,
                    want.active,
                    body.position.x,
                    body.position.y,
                    body.velocity.x,
                    body.velocity.y,
                    body.time_left,
                    body.active,
                );
            }
            None => assert!(
                !body.active,
                "tick {tick}: slot 0 is gone from the dump but the model is still active"
            ),
        }
    }

    // The oracle kills the original missile on tick 57; it stays where the
    // single AI_004 `position += velocity` left it.
    assert!(!body.active, "magic missile should be inactive at tick 100");
    assert!(
        (body.position.x - 33_510.0).abs() <= TOLERANCE
            && (body.position.y - 3_760.0).abs() <= TOLERANCE,
        "final position ({}, {}) should be (33510, 3760)",
        body.position.x,
        body.position.y
    );
}
