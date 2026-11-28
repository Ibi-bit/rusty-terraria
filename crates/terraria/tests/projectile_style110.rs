//! Oracle replay of the type 584 Nurse Syringe Heal (`aiStyle 110`).
//!
//! The syringe homes on NPC slot 0, the Old Man, for all 102 dumped ticks.
//! It never reaches him, so it is still active at tick 101.

use std::fs;
use std::path::Path;

use terraria::data;
use terraria::npc::{Npc, World};
use terraria::projectile::{ProjectileBody, Vec2};
use terraria::world::TileGrid;
use terraria_dump::{Dump, NpcState, ProjectileState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 101;
const TOLERANCE: f32 = 1e-4;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn nurse_syringe_heal(dump: &Dump) -> Option<&ProjectileState> {
    dump.projectiles
        .iter()
        .find(|projectile| projectile.projectile_type == 584)
}

fn npc_from_record(record: &NpcState) -> Npc {
    let mut npc = Npc::reserved_slot();
    let stats = data::npc(record.npc_type as u16).expect("npc stats exist");
    npc.npc_type = record.npc_type;
    npc.ai_style = record.ai_style;
    npc.width = stats.width;
    npc.height = stats.height;
    npc.position = Vec2::new(record.position[0], record.position[1]);
    npc.velocity = Vec2::new(record.velocity[0], record.velocity[1]);
    npc.life = record.life;
    npc.life_max = stats.life_max;
    npc.ai = record.ai;
    npc.target = record.target;
    npc.active = record.active;
    npc
}

#[test]
fn nurse_syringe_heal_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/proj584-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world_tiles = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = nurse_syringe_heal(&dumps[FIRST_TICK as usize])
        .expect("tick 0 has a Nurse Syringe Heal");
    assert_eq!(start.ai_style, 110);
    let mut body = ProjectileBody::nurse_syringe_heal(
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

    let mut world = World::new(world_tiles);

    for (tick, expected) in dumps.iter().enumerate().skip(1) {
        // The projectile update reads `Main.npc` after this tick's NPC pass.
        world.npcs = expected.npcs.iter().map(npc_from_record).collect();
        body.step_with_npcs(&mut world);
        match nurse_syringe_heal(expected) {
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
        "Nurse Syringe Heal should still be active at tick 101"
    );
}
