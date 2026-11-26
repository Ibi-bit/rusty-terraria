//! Oracle replay of Spazmatism (`NPC type 126`, `aiStyle 31`).
//!
//! The recording runs in daylight, so every tick takes the `Main.IsItDay()`
//! rise-and-despawn branch. The boss spawns no projectiles; Guide and Old Man
//! share the NPC array but are not simulated here.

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

/// Every active Spazmatism record, in dump order.
fn spazmatism_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc::SPAZMATISM)
		.collect()
}

#[test]
fn spazmatism_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc126-a".to_owned());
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
	let start_records = spazmatism_records(start_dump);
	assert_eq!(start_records.len(), 1, "tick 0 has one active Spazmatism");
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

	let mut npc = Npc::spazmatism(Vec2::new(start.position[0], start.position[1]));
	npc.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	npc.life = start.life;
	npc.ai = start.ai;
	npc.target = start.target;
	npc.active = start.active;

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
			npc.update(&mut world);
		}

		let records = spazmatism_records(dump);
		assert_eq!(
			records.len(),
			1,
			"tick {tick} has {} active Spazmatism records",
			records.len()
		);
		let expected = records[0];
		assert_eq!(expected.index, start.index, "tick {tick} slot");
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

		// The recording has no projectile-spawned NPC; fail loudly if a new
		// active type appears instead of silently ignoring it.
		for record in dump.npcs.iter().filter(|record| record.active) {
			assert!(
				record.npc_type == npc::SPAZMATISM
					|| record.npc_type == npc::GUIDE
					|| record.npc_type == npc::OLD_MAN,
				"tick {tick}: unported active NPC type {}",
				record.npc_type
			);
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
