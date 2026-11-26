//! Oracle replay of Retinazer (`NPC type 125`, `aiStyle 30`).
//!
//! The recording is daytime for all 101 ticks, so only the `aiStyle == 30`
//! drift branch runs and no projectile is spawned. The world also holds the
//! Guide and Old Man; their town-NPC AI draws from the per-phase
//! `"UpdateNPCs"` stream, which the dump does not carry, so only Retinazer is
//! simulated. Every active record is still checked so an unexpected spawn
//! fails instead of being ignored.

use std::fs;
use std::path::Path;

use terraria::ids::npc;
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

/// Every active Retinazer record, in dump order.
fn retinazer_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc::RETINAZER)
		.collect()
}

#[test]
fn retinazer_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc125-a".to_owned());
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
	let start_records = retinazer_records(start_dump);
	assert_eq!(start_records.len(), 1, "tick 0 has one active Retinazer");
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

	let mut retinazer = Npc::retinazer(Vec2::new(start.position[0], start.position[1]));
	retinazer.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	retinazer.life = start.life;
	retinazer.ai = start.ai;
	retinazer.target = start.target;
	retinazer.active = start.active;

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
			retinazer.update(&mut world);
		}

		// The dump may spawn an NPC or projectile; fail loudly rather than
		// silently skipping an unported active record.
		for record in dump.npcs.iter().filter(|record| record.active) {
			assert!(
				record.npc_type == npc::RETINAZER
					|| record.npc_type == npc::GUIDE
					|| record.npc_type == npc::OLD_MAN,
				"tick {tick}: unported active NPC type {} at index {}",
				record.npc_type,
				record.index
			);
		}

		let records = retinazer_records(dump);
		assert_eq!(
			records.len(),
			1,
			"tick {tick} has {} active Retinazer records",
			records.len()
		);
		let expected = records[0];
		assert_eq!(expected.active, retinazer.active, "tick {tick} active");
		assert_close(
			tick,
			"position.x",
			expected.position[0],
			retinazer.position.x,
			&mut mismatches,
		);
		assert_close(
			tick,
			"position.y",
			expected.position[1],
			retinazer.position.y,
			&mut mismatches,
		);
		assert_close(
			tick,
			"velocity.x",
			expected.velocity[0],
			retinazer.velocity.x,
			&mut mismatches,
		);
		assert_close(
			tick,
			"velocity.y",
			expected.velocity[1],
			retinazer.velocity.y,
			&mut mismatches,
		);
		for slot in 0..4 {
			assert_close(
				tick,
				&format!("ai[{slot}]"),
				expected.ai[slot],
				retinazer.ai[slot],
				&mut mismatches,
			);
		}
		if expected.life != retinazer.life {
			println!(
				"tick {tick} life: expected {}, actual {}",
				expected.life, retinazer.life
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
