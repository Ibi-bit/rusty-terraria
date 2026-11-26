//! Oracle replay of Skeletron Prime (`NPC type 127`, `aiStyle 32`) and the
//! four limbs it spawns (`types 128-131`, `aiStyle 35/33/34/36`).
//!
//! The recording starts with the Old Man, the Guide and the head. On its first
//! update the head spawns the cannon, saw, vice and laser. Every active record
//! on every tick is compared, so the town NPCs and all limbs are replayed too.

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

fn npc_from_record(record: &NpcState) -> Npc {
	let position = Vec2::new(record.position[0], record.position[1]);
	let mut npc = match record.npc_type {
		npc::OLD_MAN => Npc::old_man(position),
		npc::GUIDE => Npc::guide(position),
		npc::SKELETRON_PRIME => Npc::skeletron_prime(position),
		other => panic!("tick 0 has unported NPC type {other}"),
	};
	npc.velocity = Vec2::new(record.velocity[0], record.velocity[1]);
	npc.life = record.life;
	npc.ai = record.ai;
	npc.target = record.target;
	npc.active = record.active;
	npc
}

#[test]
fn skeletron_prime_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc127-a".to_owned());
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
	world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);

	for record in &start_dump.npcs {
		while world.npcs.len() < record.index as usize {
			world.npcs.push(Npc::reserved_slot());
		}
		if record.active {
			world.npcs.push(npc_from_record(record));
		} else {
			world.npcs.push(Npc::reserved_slot());
		}
	}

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

		let expected_count = dump.npcs.iter().filter(|record| record.active).count();
		let actual_count = world.npcs.iter().filter(|npc| npc.active).count();
		assert_eq!(
			expected_count, actual_count,
			"tick {tick}: active NPC count"
		);

		for expected in dump.npcs.iter().filter(|record| record.active) {
			let actual = world
				.npcs
				.get(expected.index as usize)
				.unwrap_or_else(|| panic!("tick {tick}: missing slot {}", expected.index));
			assert!(
				actual.active,
				"tick {tick}: slot {} (type {}) is inactive",
				expected.index, expected.npc_type
			);
			assert_eq!(
				actual.npc_type, expected.npc_type,
				"tick {tick} slot {} type",
				expected.index
			);
			assert_close(
				tick,
				expected.index,
				"position.x",
				expected.position[0],
				actual.position.x,
				&mut mismatches,
			);
			assert_close(
				tick,
				expected.index,
				"position.y",
				expected.position[1],
				actual.position.y,
				&mut mismatches,
			);
			assert_close(
				tick,
				expected.index,
				"velocity.x",
				expected.velocity[0],
				actual.velocity.x,
				&mut mismatches,
			);
			assert_close(
				tick,
				expected.index,
				"velocity.y",
				expected.velocity[1],
				actual.velocity.y,
				&mut mismatches,
			);
			for slot in 0..4 {
				assert_close(
					tick,
					expected.index,
					&format!("ai[{slot}]"),
					expected.ai[slot],
					actual.ai[slot],
					&mut mismatches,
				);
			}
			if expected.life != actual.life {
				println!(
					"tick {tick} slot {} life: expected {}, actual {}",
					expected.index, expected.life, actual.life
				);
				mismatches += 1;
			}
		}
	}

	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(
	tick: u64,
	index: i32,
	field: &str,
	expected: f32,
	actual: f32,
	mismatches: &mut u32,
) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick} slot {index} {field}: expected {expected}, actual {actual}");
		*mismatches += 1;
	}
}
