//! Oracle replay of the type 575 Nebula Sphere (`aiStyle 107`).
//!
//! The recorded sphere is pushed around by the descending player for the whole
//! 102-tick dump; its 420-tick lifetime leaves it active at tick 101.

use std::fs;
use std::path::Path;

use terraria::npc::World;
use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::{Dump, ProjectileState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 101;
const TOLERANCE: f32 = 1e-4;
/// `Player.defaultWidth` / `Player.defaultHeight`; the dump omits them.
const PLAYER_WIDTH: i32 = 20;
const PLAYER_HEIGHT: i32 = 42;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn nebula_sphere(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 575)
}

#[test]
fn nebula_sphere_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj575-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let grid = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");
    let mut world = World::new(grid);

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = nebula_sphere(&dumps[FIRST_TICK as usize]).expect("tick 0 has a Nebula Sphere");
    assert_eq!(start.ai_style, 107);
    let mut body = ProjectileBody::nebula_sphere(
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
        let player = expected
            .players
            .first()
            .expect("dump carries the tracked player");
        world.player_position = Vec2::new(player.position[0], player.position[1]);
        world.player_width = PLAYER_WIDTH;
        world.player_height = PLAYER_HEIGHT;
        world.player_dead = player.dead;

        body.step_with_npcs(&mut world);
        match nebula_sphere(expected) {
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
        "Nebula Sphere should still be active at tick {LAST_TICK}"
    );
}
