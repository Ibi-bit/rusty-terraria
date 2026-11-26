//! Oracle replay of the Possessed Hatchet (type 182, aiStyle 3).
//!
//! The recorded hatchet is ownerless (owner 255), so its return target is the
//! default player at the origin: once `ai[0]` flips to 1 the owner is farther
//! than 3000 px away, `Kill()` runs and the dump stops listing it.

use std::fs;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::Dump;

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
/// The oracle's post-run log position, printed with round-trip precision.
const FINAL_POSITION: Vec2 = Vec2::new(33_738.35, 3_588.45);

#[test]
fn possessed_hatchet_matches_oracle() {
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

    let start = dumps[FIRST_TICK as usize]
        .projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 182)
        .expect("tick 0 has a possessed hatchet");
    let mut body = ProjectileBody::possessed_hatchet(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match expected
            .projectiles
            .iter()
            .find(|projectile| projectile.projectile_type == 182)
        {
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

    assert!(!body.active, "hatchet should be inactive once it returns");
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
