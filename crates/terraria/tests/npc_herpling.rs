//! Oracle replay of the Herpling (`NPC type 174`, `aiStyle 41`), with the two
//! town NPCs that share its `UpdateNPCs` RNG stream: the Old Man (index 0) and
//! the Guide (index 1). The Guide's bow also fires a wooden arrow at the
//! Herpling; the test steps that arrow and applies its hit.

use std::fs;
use std::path::Path;

use terraria::ids::npc as npc_ids;
use terraria::npc::{Npc, World};
use terraria::projectile::{ProjectileBody, Vec2};
use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria_dump::{Dump, NpcState};

const FIRST_TICK: u64 = 0;
const LAST_TICK: u64 = 100;
const TOLERANCE: f32 = 1e-4;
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
        npc_ids::HERPLING => Npc::herpling(position),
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
fn herpling_matches_oracle() {
    let tiles_path =
        std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
    let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc174-a".to_owned());
    if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
        return;
    }

    let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
    let tiles = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");

    let mut dumps = Vec::new();
    for tick in FIRST_TICK..=LAST_TICK {
        dumps.push(load_dump(&dumps_dir, tick));
    }

    let start = &dumps[FIRST_TICK as usize];
    let player = start.players.first().expect("tick 0 has a player");

    let mut world = World::new(tiles);
    world.player_position = Vec2::new(player.position[0], player.position[1]);
    world.player_width = 20;
    world.player_height = 42;
    world.day_time = start.header.day_time;
    world.world_surface = ORACLE_WORLD_SURFACE;
    world.net_mode = start.header.net_mode;
    world.player_dead = player.dead;
    world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);
    // The TRTL fixture drops the tile header's half-block bit. The Herpling's
    // jump clips the top half of this tile, which the oracle world records as a
    // half block.
    world.half_bricks.insert((2105, 250));
    world.half_bricks.insert((2103, 249));

    for record in &start.npcs {
        assert_eq!(record.index as usize, world.npcs.len(), "slot order");
        world.npcs.push(npc_from_record(record));
    }

    // `Main.projectile` is not part of `World`; the replay owns the arrows the
    // Guide spawns and the projectile-phase damage they deal.
    let mut arrows: Vec<(ProjectileBody, i32, f32)> = Vec::new();

    let mut mismatches = 0;
    for tick in FIRST_TICK..=LAST_TICK {
        if tick > FIRST_TICK {
            // Players update before NPCs, so this tick's dump has the player
            // position the NPC AI actually saw.
            if let Some(player) = dumps[tick as usize].players.first() {
                world.player_position = Vec2::new(player.position[0], player.position[1]);
                world.player_dead = player.dead;
            }
            world.day_time = dumps[tick as usize].header.day_time;

            world.update_npcs();

            // Newly spawned arrows get their first projectile update in the
            // same tick, after the NPCs.
            for spawn in world.spawned_projectiles.drain(..) {
                let mut body = ProjectileBody::wooden_arrow(spawn.position, spawn.velocity);
                body.time_left = 1200;
                arrows.push((body, spawn.damage, spawn.knock_back));
            }
            for (body, damage, knock_back) in &mut arrows {
                body.step(&world.tiles);
                if !body.active {
                    continue;
                }
                let ax = body.position.x as i32;
                let ay = body.position.y as i32;
                for npc in &mut world.npcs {
                    if !npc.active || npc.npc_type != npc_ids::HERPLING {
                        continue;
                    }
                    let nx = npc.position.x as i32;
                    let ny = npc.position.y as i32;
                    let overlaps = ax < nx + npc.width
                        && nx < ax + body.width
                        && ay < ny + npc.height
                        && ny < ay + body.height;
                    if overlaps {
                        let hit_direction = if body.velocity.x > 0.0 { 1 } else { -1 };
                        npc.strike(*damage, *knock_back, hit_direction);
                        body.active = false;
                        break;
                    }
                }
            }
            arrows.retain(|(body, _, _)| body.active);
        }

        let records = &dumps[tick as usize].npcs;
        assert_eq!(records.len(), world.npcs.len(), "tick {tick} active NPC count");
        for (index, expected) in records.iter().enumerate() {
            assert_eq!(expected.index as usize, index, "tick {tick} slot order");
            let npc = &world.npcs[index];
            assert_eq!(expected.active, npc.active, "tick {tick} npc {index} active");
            assert_eq!(expected.life, npc.life, "tick {tick} npc {index} life");
            assert_close(tick, &format!("npc {index} position.x"), expected.position[0], npc.position.x, &mut mismatches);
            assert_close(tick, &format!("npc {index} position.y"), expected.position[1], npc.position.y, &mut mismatches);
            assert_close(tick, &format!("npc {index} velocity.x"), expected.velocity[0], npc.velocity.x, &mut mismatches);
            assert_close(tick, &format!("npc {index} velocity.y"), expected.velocity[1], npc.velocity.y, &mut mismatches);
            for (slot, want) in expected.ai.iter().enumerate() {
                assert_close(tick, &format!("npc {index} ai[{slot}]"), *want, npc.ai[slot], &mut mismatches);
            }
        }
    }

    assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}
