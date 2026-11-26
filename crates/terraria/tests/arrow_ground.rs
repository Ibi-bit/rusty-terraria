//! Oracle replay of a wooden arrow that falls onto the ground.

use std::fs;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::Dump;

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;

#[test]
fn wooden_arrow_ground_matches_oracle() {
    let (Ok(tiles_path), Ok(dumps_dir)) =
        (std::env::var("ORACLE_TILES"), std::env::var("ORACLE_DUMPS"))
    else {
        return;
    };

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        let path = format!("{dumps_dir}/tick-{tick:06}.bin");
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
        dumps.push(Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}")));
    }

    let start = dumps[FIRST_TICK as usize]
        .projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 1)
        .expect("tick 0 has a wooden arrow");
    let mut body = ProjectileBody::wooden_arrow(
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
            .find(|projectile| projectile.projectile_type == 1)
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

    // The oracle's post-run log: the in-slot arrow came to rest here when it
    // was killed, before the dump stopped listing inactive projectiles.
    assert!(
        !body.active,
        "arrow should be inactive after hitting the ground"
    );
    assert!(
        (body.position.x - 33_631.0).abs() <= TOLERANCE
            && (body.position.y - 3_974.7).abs() <= TOLERANCE,
        "final position ({}, {}) should be (33631, 3974.7)",
        body.position.x,
        body.position.y
    );
}
