//! Oracle replay of the Dd2 Lightning Bug T3 (`NPC type 578`, `aiStyle 111`).
//!
//! The recording drops a Dd2 Lightning Bug T3 to the right of a falling player; it
//! locks on and chases left through the air for the whole recording. Every
//! active type-578 record in each dump is compared.

use std::fs;
use std::path::Path;

use terraria::ids::npc as npc_ids;
use terraria::npc::{Npc, World};
use terraria::projectile::Vec2;
use terraria::world::TileGrid;
use terraria_dump::{Dump, NpcState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
/// `Main.worldSurface` from the oracle's `.wld` header.
const ORACLE_WORLD_SURFACE: f64 = 337.0;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

/// Every active record of the ported type.
fn dd2_lightning_bug_t3_records(dump: &Dump) -> Vec<&NpcState> {
    dump.npcs
        .iter()
        .filter(|npc| npc.active && npc.npc_type == npc_ids::DD2_LIGHTNING_BUG_T3)
        .collect()
}

#[test]
fn dd2_lightning_bug_t3_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc578-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let world_tiles = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start_dump = &dumps[FIRST_TICK as usize];
    let start_records = dd2_lightning_bug_t3_records(start_dump);
    assert_eq!(
        start_records.len(),
        1,
        "tick 0 has one active Dd2 Lightning Bug T3"
    );
    let start = start_records[0].clone();
    let player = start_dump.players.first().expect("tick 0 has a player");

    let mut world = World::new(world_tiles);
    world.player_position = Vec2::new(player.position[0], player.position[1]);
    world.player_width = 20;
    world.player_height = 42;
    world.day_time = start_dump.header.day_time;
    world.world_surface = ORACLE_WORLD_SURFACE;
    world.net_mode = start_dump.header.net_mode;
    world.player_dead = player.dead;
    world.expert_mode = start_dump.header.game_mode == 1;

    let mut npc = Npc::dd2_lightning_bug_t3(Vec2::new(start.position[0], start.position[1]));
    npc.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
    npc.life = start.life;
    npc.ai = start.ai;
    npc.target = start.target;
    npc.active = start.active;

    let mut mismatches = 0;
    for tick in FIRST_TICK..=LAST_TICK {
        if tick > FIRST_TICK {
            // Players update before NPCs, so this tick's dump has the player
            // position the NPC AI actually saw.
            if let Some(player) = dumps[tick as usize].players.first() {
                world.player_position = Vec2::new(player.position[0], player.position[1]);
                world.player_dead = player.dead;
            }
            npc.update(&mut world);
        }

        let records = dd2_lightning_bug_t3_records(&dumps[tick as usize]);
        assert_eq!(
            records.len(),
            1,
            "tick {tick} has {} active type-578 records",
            records.len()
        );
        let expected = records[0];
        assert_eq!(expected.active, npc.active, "tick {tick} active");
        assert_close(
            tick,
            "position.x",
            expected.position[0],
            npc.position.x,
            &mut mismatches,
        );
        assert_close(
            tick,
            "position.y",
            expected.position[1],
            npc.position.y,
            &mut mismatches,
        );
        assert_close(
            tick,
            "velocity.x",
            expected.velocity[0],
            npc.velocity.x,
            &mut mismatches,
        );
        assert_close(
            tick,
            "velocity.y",
            expected.velocity[1],
            npc.velocity.y,
            &mut mismatches,
        );
        for slot in 0..4 {
            assert_close(
                tick,
                &format!("ai[{slot}]"),
                expected.ai[slot],
                npc.ai[slot],
                &mut mismatches,
            );
        }
        if expected.life != npc.life {
            println!(
                "tick {tick} life: expected {}, actual {}",
                expected.life, npc.life
            );
            mismatches += 1;
        }
    }

    assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
    if (expected - actual).abs() > TOLERANCE {
        println!("tick {tick} {field}: expected {expected}, actual {actual}");
        *mismatches += 1;
    }
}
