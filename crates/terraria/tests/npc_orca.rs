//! Oracle replay of the Orca (`NPC type 692`, `aiStyle 16`).
//!
//! The recording also carries the Old Man and Guide, whose `aiStyle 7` runs
//! from the same `UpdateNPCs` stream; they are simulated alongside so every
//! active NPC record is compared. The Orca spawns mid-air over dry land,
//! free-falls onto the surface and beaches there; it never touches liquid, so
//! the dump only reaches the dry branch of the swimmer AI. Projectiles are not
//! simulated.

use std::fs;
use std::path::Path;

use terraria::ids::npc as npc_ids;
use terraria::npc::{Npc, World};
use terraria::projectile::Vec2;
use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria_dump::{Dump, NpcState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
/// TRTL v1 does not carry `Tile.slope`. This is the grass staircase tile the
/// recorded Guide walks down at the end of the dump (the same spot the
/// Unicorn recording replays, see `npc_unicorn.rs`).
const RECORDED_SLOPES: &[(i32, i32, u8)] = &[(2100, 248, 1)];
/// `Main.worldSurface` from the oracle's `.wld` header.
const ORACLE_WORLD_SURFACE: f64 = 337.0;
/// `_sessionRngSeed ^ "UpdateNPCs".GetHashCode()` in the Mono oracle.
const UPDATE_NPCS_RNG_SEED: i32 = -1_298_494_174;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
    let path = format!("{dumps_dir}/tick-{tick:06}.bin");
    let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn npc_from_record(record: &NpcState) -> Npc {
    let position = Vec2::new(record.position[0], record.position[1]);
    let mut npc = match record.npc_type {
        npc_ids::OLD_MAN => Npc::old_man(position),
        npc_ids::GUIDE => Npc::guide(position),
        npc_ids::ORCA => Npc::orca(position),
        other => panic!("unexpected NPC type {other}"),
    };
    npc.velocity = Vec2::new(record.velocity[0], record.velocity[1]);
    npc.life = record.life;
    npc.ai = record.ai;
    npc.target = record.target;
    npc.active = record.active;
    npc
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut usize) {
    if (expected - actual).abs() > TOLERANCE {
        println!("tick {tick}: {field}: expected {expected}, got {actual}");
        *mismatches += 1;
    }
}

#[test]
fn orca_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc692-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let mut tiles = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");
    for &(x, y, slope) in RECORDED_SLOPES {
        tiles.set_slope(x, y, slope);
    }

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = &dumps[FIRST_TICK as usize];
    let player = start.players.first().expect("tick 0 has a player");

    let mut world = World::new(tiles);
    world.player_position = Vec2::new(player.position[0], player.position[1]);
    world.player_velocity = Vec2::new(player.velocity[0], player.velocity[1]);
    world.player_width = 20;
    world.player_height = 42;
    world.day_time = start.header.day_time;
    world.world_surface = ORACLE_WORLD_SURFACE;
    world.net_mode = start.header.net_mode;
    world.player_dead = player.dead;
    world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);

    // Preserve the recorded slot indices.
    world.npcs = (0..terraria_dump::MAX_NPCS)
        .map(|_| Npc::inactive_slot())
        .collect();
    for record in &start.npcs {
        world.npcs[record.index as usize] = npc_from_record(record);
    }

    let mut mismatches = 0;
    for tick in FIRST_TICK..=LAST_TICK {
        let dump = &dumps[tick as usize];
        if tick > FIRST_TICK {
            // Players update before NPCs, so this tick's dump has the player
            // state the NPC AI actually saw.
            if let Some(player) = dump.players.first() {
                world.player_position = Vec2::new(player.position[0], player.position[1]);
                world.player_velocity = Vec2::new(player.velocity[0], player.velocity[1]);
                world.player_dead = player.dead;
            }
            world.day_time = dump.header.day_time;
            world.update_npcs();
        }

        let expected_records: Vec<_> = dump.npcs.iter().filter(|record| record.active).collect();
        let simulated_active = world.npcs.iter().filter(|npc| npc.active).count();
        if expected_records.len() != simulated_active {
            println!(
                "tick {tick}: dump has {} active NPCs, simulation has {simulated_active}",
                expected_records.len()
            );
            mismatches += 1;
        }
        for expected in expected_records {
            let index = expected.index as usize;
            let npc = world
                .npcs
                .get(index)
                .unwrap_or_else(|| panic!("tick {tick}: missing slot {index}"));
            assert_eq!(
                expected.active, npc.active,
                "tick {tick} npc {index} active"
            );
            assert_eq!(
                expected.npc_type, npc.npc_type,
                "tick {tick} npc {index} type"
            );
            assert_close(
                tick,
                &format!("npc {index} position.x"),
                expected.position[0],
                npc.position.x,
                &mut mismatches,
            );
            assert_close(
                tick,
                &format!("npc {index} position.y"),
                expected.position[1],
                npc.position.y,
                &mut mismatches,
            );
            assert_close(
                tick,
                &format!("npc {index} velocity.x"),
                expected.velocity[0],
                npc.velocity.x,
                &mut mismatches,
            );
            assert_close(
                tick,
                &format!("npc {index} velocity.y"),
                expected.velocity[1],
                npc.velocity.y,
                &mut mismatches,
            );
            if expected.life != npc.life {
                println!(
                    "tick {tick} npc {index} life: expected {}, actual {}",
                    expected.life, npc.life
                );
                mismatches += 1;
            }
            for (slot, want) in expected.ai.iter().enumerate() {
                assert_close(
                    tick,
                    &format!("npc {index} ai[{slot}]"),
                    *want,
                    npc.ai[slot],
                    &mut mismatches,
                );
            }
        }
    }

    assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}
