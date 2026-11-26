//! Oracle replay of the Brain of Cthulhu (`NPC type 266`, `aiStyle 54`) and the
//! creepers it spawns (`NPC type 267`, `aiStyle 55`).
//!
//! The recording has four NPC types: the Old Man, the Guide, the Brain and the
//! twenty creepers the Brain spawns on tick 0. All four are simulated so the
//! shared `"UpdateNPCs"` RNG stream and the dump order line up; every active
//! record is compared.

use std::fs;
use std::path::Path;

use terraria::ids::npc;
use terraria::npc::{Npc, World};
use terraria::projectile::Vec2;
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

fn recorded_npc(state: &NpcState) -> Npc {
	let mut npc = match state.npc_type {
		npc::OLD_MAN => Npc::old_man(Vec2::new(state.position[0], state.position[1])),
		npc::GUIDE => Npc::guide(Vec2::new(state.position[0], state.position[1])),
		npc::BRAINOF_CTHULHU => {
			Npc::brain_of_cthulhu(Vec2::new(state.position[0], state.position[1]))
		}
		npc::CREEPER => Npc::creeper(Vec2::new(state.position[0], state.position[1])),
		other => panic!("tick 0 has unported NPC type {other}"),
	};
	npc.velocity = Vec2::new(state.velocity[0], state.velocity[1]);
	npc.life = state.life;
	npc.ai = state.ai;
	npc.target = state.target;
	npc.active = state.active;
	npc
}

/// Active records in dump (slot) order.
fn active_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs.iter().filter(|record| record.active).collect()
}

#[test]
fn brain_of_cthulhu_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc266-a".to_owned());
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
	world.get_good_world = false;
	// The Brain sits in the Crimson, but the recorded player does not, so the
	// boss takes its sink/despawn branch every tick.
	world.player_zone_crimson = false;
	world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);

	let start_records = active_records(start_dump);
	assert!(
		start_records.iter().any(|record| record.npc_type == npc::BRAINOF_CTHULHU),
		"tick 0 has no Brain of Cthulhu"
	);
	world.npcs = start_records.iter().map(|record| recorded_npc(record)).collect();

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		let dump = &dumps[tick as usize];
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump has the player
			// state the AI actually saw.
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			world.day_time = dump.header.day_time;
			world.update_npcs();
		}

		let expected_records = active_records(dump);
		let actual: Vec<&Npc> = world.npcs.iter().filter(|npc| npc.active).collect();
		if expected_records.len() != actual.len() {
			println!(
				"tick {tick}: dump has {} active records, simulation has {}",
				expected_records.len(),
				actual.len()
			);
			mismatches += 1;
			continue;
		}
		for (expected, actual) in expected_records.iter().zip(&actual) {
			if expected.npc_type != actual.npc_type {
				println!(
					"tick {tick}: expected type {}, actual {}",
					expected.npc_type, actual.npc_type
				);
				mismatches += 1;
				continue;
			}
			assert_close(
				tick,
				"position.x",
				expected.position[0],
				actual.position.x,
				&mut mismatches,
			);
			assert_close(
				tick,
				"position.y",
				expected.position[1],
				actual.position.y,
				&mut mismatches,
			);
			assert_close(
				tick,
				"velocity.x",
				expected.velocity[0],
				actual.velocity.x,
				&mut mismatches,
			);
			assert_close(
				tick,
				"velocity.y",
				expected.velocity[1],
				actual.velocity.y,
				&mut mismatches,
			);
			for slot in 0..4 {
				assert_close(
					tick,
					&format!("ai[{slot}]"),
					expected.ai[slot],
					actual.ai[slot],
					&mut mismatches,
				);
			}
			if expected.life != actual.life {
				println!(
					"tick {tick} type {} life: expected {}, actual {}",
					expected.npc_type, expected.life, actual.life
				);
				mismatches += 1;
			}
			if expected.active != actual.active {
				println!(
					"tick {tick} type {} active: expected {}, actual {}",
					expected.npc_type, expected.active, actual.active
				);
				mismatches += 1;
			}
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
