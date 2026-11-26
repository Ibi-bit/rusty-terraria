//! Oracle replay of the Mimic (`NPC type 85`, `aiStyle 25`).
//!
//! The recording drops one Mimic on the surface; it falls, lands, and starts
//! the crouch/jump cycle. Every active type-85 record in each dump is
//! compared, along with the `ai` array, life, position and velocity.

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
/// `Main.UnderworldLayer`; well below the recorded surface position, so
/// `ai[3]` takes the surface branch either way.
const ORACLE_UNDERWORLD_LAYER: f64 = 1200.0;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
	let path = format!("{dumps_dir}/tick-{tick:06}.bin");
	let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
	Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

/// Every active record of the ported type.
fn mimic_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|npc| npc.active && npc.npc_type == npc_ids::MIMIC)
		.collect()
}

#[test]
fn mimic_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc85-a".to_owned());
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
	let start_records = mimic_records(start_dump);
	assert_eq!(start_records.len(), 1, "tick 0 has one active Mimic");
	let start = start_records[0].clone();
	let player = start_dump.players.first().expect("tick 0 has a player");

	let mut world = World::new(world_tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start_dump.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.underworld_layer = ORACLE_UNDERWORLD_LAYER;
	world.net_mode = start_dump.header.net_mode;

	let mut npc = Npc::mimic(Vec2::new(start.position[0], start.position[1]));
	npc.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	npc.life = start.life;
	npc.ai = start.ai;
	npc.target = start.target;
	npc.active = start.active;

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		let dump = &dumps[tick as usize];
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump carries the
			// player position the NPC AI actually saw.
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
			}
			world.day_time = dump.header.day_time;
			world.net_mode = dump.header.net_mode;
			npc.update(&mut world);
		}

		let records = mimic_records(dump);
		assert_eq!(
			records.len(),
			1,
			"tick {tick} has one active Mimic, got {}",
			records.len()
		);
		let expected = records[0];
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
