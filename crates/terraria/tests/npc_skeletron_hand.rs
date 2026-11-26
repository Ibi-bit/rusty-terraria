//! Oracle replay of the Skeletron Hand (`NPC type 36`, `aiStyle 12`).
//!
//! The recording spawns the hand without a live Skeletron head, so it takes
//! the orphaned-hand despawn path: `ai[2]` counts up by 10 per tick and the
//! hand dies once it passes 50. Every active type-36 record is compared and
//! the replay stops when the hand is inactive.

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

/// Every active Skeletron Hand record, in dump order.
fn hand_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc_ids::SKELETRON_HAND)
		.collect()
}

#[test]
fn skeletron_hand_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc36-a".to_owned());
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
	let start_records = hand_records(start_dump);
	assert_eq!(start_records.len(), 1, "tick 0 has one active Skeletron Hand");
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

	let mut npc = Npc::skeletron_hand(Vec2::new(start.position[0], start.position[1]));
	npc.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	npc.life = start.life;
	npc.ai = start.ai;
	npc.target = start.target;
	npc.active = start.active;

	let mut mismatches = 0;
	let mut compared = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		let dump = &dumps[tick as usize];
		if tick > FIRST_TICK {
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			npc.update(&mut world);
		}

		let expected_records = hand_records(dump);
		if !npc.active {
			assert!(
				expected_records.is_empty(),
				"tick {tick}: port is inactive but the dump has {} active records",
				expected_records.len()
			);
			break;
		}
		assert_eq!(
			expected_records.len(),
			1,
			"tick {tick} has {} active type-36 records",
			expected_records.len()
		);
		let expected = expected_records[0];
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
		compared += 1;
	}

	assert!(compared > 1, "compared only {compared} active ticks");
	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick} {field}: expected {expected}, actual {actual}");
		*mismatches += 1;
	}
}
