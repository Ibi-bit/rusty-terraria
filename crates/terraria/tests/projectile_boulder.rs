//! Oracle replay of the type 99 Boulder (`aiStyle 25`).
//!
//! The recorded boulder falls onto the surface, rolls right, bounces once off
//! the ground at tick 46, and rides a slope-2 grass tile up onto a one-block
//! plateau (`y = 3969`). The dump stays active through tick 100.

use std::fs;
use std::path::Path;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::{Dump, ProjectileState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;

/// TRTL v1 does not carry `Tile.slope`. These are the nonzero slopes the
/// oracle exported for the tiles around the recorded path.
const RECORDED_SLOPES: &[(i32, i32, u8)] = &[
    (2075, 248, 1),
    (2100, 248, 1),
    (2103, 249, 1),
    (2129, 250, 2),
    (2144, 249, 2),
];

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn boulder(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 99)
}

#[test]
fn boulder_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj99-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let mut world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");
    for &(x, y, slope) in RECORDED_SLOPES {
        world.set_slope(x, y, slope);
    }

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = boulder(&dumps[FIRST_TICK as usize]).expect("tick 0 has a boulder");
    assert_eq!(start.ai_style, 25);
    let mut body = ProjectileBody::boulder(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match boulder(expected) {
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
                "tick {tick}: projectile is gone from the dump but the model is still active"
            ),
        }
    }

    // The recorded run is still rolling on the plateau at the end.
    assert!(body.active, "boulder should still be active at tick 100");
    assert!(
        (body.position.x - 34_084.68).abs() <= TOLERANCE
            && (body.position.y - 3_969.0).abs() <= TOLERANCE,
        "final position ({}, {}) should be (34084.68, 3969)",
        body.position.x,
        body.position.y
    );
}
