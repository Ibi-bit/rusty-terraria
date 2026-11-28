//! Oracle replay of the type 293 Lost Soul Hostile (`aiStyle 51`).
//!
//! The recorded hostile chases the falling player while they are within
//! 200 px, then flies straight. `extraUpdates` is 1, so each tick runs two
//! sub-updates and spends two lifetime ticks.

use std::fs;
use std::path::Path;

use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::{Dump, ProjectileState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
/// `Player.defaultWidth` / `Player.defaultHeight`; the dump omits them.
const PLAYER_WIDTH: f32 = 20.0;
const PLAYER_HEIGHT: f32 = 42.0;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn lost_soul_hostile(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 293)
}

fn player_center(dump: &Dump) -> Option<Vec2> {
    dump.players
        .iter()
        .find(|player| !player.dead)
        .map(|player| {
            Vec2::new(
                player.position[0] + PLAYER_WIDTH * 0.5,
                player.position[1] + PLAYER_HEIGHT * 0.5,
            )
        })
}

#[test]
fn lost_soul_hostile_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj293-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = lost_soul_hostile(&dumps[FIRST_TICK as usize])
        .expect("tick 0 has a Lost Soul Hostile");
    assert_eq!(start.ai_style, 51);
    let mut body = ProjectileBody::lost_soul_hostile(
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

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        if let Some(center) = player_center(expected) {
            body.step_with_player(&world, center);
        } else {
            body.step(&world);
        }
        match lost_soul_hostile(expected) {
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

    // The recorded run is still alive at the end of the dump.
    assert!(
        body.active,
        "Lost Soul Hostile should still be active at tick 100"
    );
}
