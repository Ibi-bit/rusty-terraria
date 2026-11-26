//! Oracle replay of the Flower Petal (type 221, `aiStyle 41`).
//!
//! The petal keeps its launch velocity (`tileCollide` is false and the AI
//! only spins the sprite), runs three sub-updates per tick, and dies on tick
//! 40 when its 120-tick lifetime — three decrements per tick — runs out. The
//! dump stops listing the projectile from tick 40, so the recorded end
//! position comes from the oracle's own end-of-run log: (33988, 3524).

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

fn flower_petal(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 221)
}

#[test]
fn flower_petal_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj221-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = flower_petal(&dumps[FIRST_TICK as usize]).expect("tick 0 has a flower petal");
    assert_eq!(start.ai_style, 41);
    let mut body = ProjectileBody::flower_petal(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    let mut matched_until = FIRST_TICK;
    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match flower_petal(expected) {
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

    // The last dumped tick that lists the petal is 39; it dies on tick 40.
    assert_eq!(matched_until, 39);
    assert!(!body.active);
    assert!(
        (body.position.x - 33_988.0).abs() <= TOLERANCE
            && (body.position.y - 3_524.0).abs() <= TOLERANCE,
        "final position ({}, {}) should be (33988, 3524)",
        body.position.x,
        body.position.y
    );
}
