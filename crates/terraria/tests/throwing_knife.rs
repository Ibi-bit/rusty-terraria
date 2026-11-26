//! Oracle replay of the throwing knife (type 3, aiStyle 2).
//!
//! The recorded knife flies ballistically until it lands. The oracle lands on
//! a half-brick surface; the TRTL fixture does not carry half-brick bits, but a
//! full tile one row lower resolves to the same surface height, so the test
//! supplies its own flat floor there.

use std::fs;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::Dump;

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
/// The oracle's post-run log position, printed with round-trip precision.
const FINAL_POSITION: Vec2 = Vec2::new(33_679.457, 3_998.6);

#[test]
fn throwing_knife_matches_oracle() {
    let Ok(dumps_dir) = std::env::var("ORACLE_DUMPS") else {
        return;
    };

    let mut dumps = Vec::with_capacity((LAST_TICK - FIRST_TICK + 1) as usize);
    for tick in FIRST_TICK..=LAST_TICK {
        let path = format!("{dumps_dir}/tick-{tick:06}.bin");
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
        dumps.push(Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}")));
    }

    let start = dumps[FIRST_TICK as usize]
        .projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 3)
        .expect("tick 0 has a throwing knife");
    let mut body = ProjectileBody::throwing_knife(
        Vec2::new(start.position[0], start.position[1]),
        Vec2::new(start.velocity[0], start.velocity[1]),
    );
    body.time_left = start.life;
    body.active = start.active;

    // Flat floor at tile row 251 (surface y = 4016), the oracle's resolved
    // landing height for this run.
    let world = floor_world(251);

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        body.step(&world);
        match expected
            .projectiles
            .iter()
            .find(|projectile| projectile.projectile_type == 3)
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

    assert!(
        !body.active,
        "knife should be inactive after hitting the floor"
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

/// TRTL grid with one solid stone row at `floor_y`.
fn floor_world(floor_y: i32) -> TileGrid {
    let width: i32 = 4200;
    let height: i32 = 300;
    let mut bytes = Vec::with_capacity(14 + width as usize * height as usize * 6);
    bytes.extend_from_slice(b"TRTL");
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&width.to_le_bytes());
    bytes.extend_from_slice(&height.to_le_bytes());
    for _x in 0..width {
        for y in 0..height {
            let active = y == floor_y;
            bytes.extend_from_slice(&u16::from(active).to_le_bytes());
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.push(0);
            bytes.push(u8::from(active));
        }
    }
    TileGrid::from_trtl(&bytes).expect("valid floor grid")
}
