//! Oracle replay of the type 22 Water Stream (`aiStyle 12`).
//!
//! The stream flies right and up, gravity turns it down, and on tick 25 one
//! sub-update lands on the underworld floor. The generic collision fallback
//! kills it there; the dump stops listing the projectile from tick 25, so the
//! recorded end position comes from the oracle's own end-of-run log.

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

fn water_stream(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 22)
}

#[test]
fn water_stream_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj22-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = water_stream(&dumps[FIRST_TICK as usize]).expect("tick 0 has a water stream");
    assert_eq!(start.ai_style, 12);
    let mut body = ProjectileBody::water_stream(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    let mut matched_until = FIRST_TICK;
    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match water_stream(expected) {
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
                matched_until = tick as u64;
            }
            None => {
                assert!(
                    !body.active,
                    "tick {tick}: projectile is gone from the dump but the model is still active"
                );
                break;
            }
        }
    }

    // The last dumped tick is 24; the model then dies on tick 25's floor hit.
    assert_eq!(matched_until, 24);
    assert!(!body.active);
    assert!(
        (body.position.x - 33_815.0).abs() <= TOLERANCE
            && (body.position.y - 4_004.25).abs() <= TOLERANCE,
        "final position ({}, {}) should be (33815, 4004.25)",
        body.position.x,
        body.position.y
    );
}
