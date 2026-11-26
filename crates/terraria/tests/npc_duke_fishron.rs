//! Oracle replay of Duke Fishron (`NPC type 370`, `aiStyle 69`).
//!
//! The recording runs 100 updates. The Guide and Old Man are present but are
//! not simulated; every active record is still checked so an unexpected spawn
//! fails instead of being ignored. No projectile is spawned in this slice.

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

fn duke_record(dump: &Dump) -> &NpcState {
	let records: Vec<&NpcState> = dump
		.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc::DUKE_FISHRON)
		.collect();
	assert_eq!(records.len(), 1, "tick {} has one Duke Fishron", dump.header.tick);
	records[0]
}

#[test]
fn duke_fishron_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc370-a".to_owned());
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
	let start = duke_record(start_dump).clone();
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

	let mut duke = Npc::duke_fishron(Vec2::new(start.position[0], start.position[1]));
	duke.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	duke.life = start.life;
	duke.ai = start.ai;
	duke.target = start.target;
	duke.active = start.active;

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
			duke.update(&mut world);
		}

		// Fail loudly on unported active records rather than skipping them.
		for record in dump.npcs.iter().filter(|record| record.active) {
			assert!(
				record.npc_type == npc::DUKE_FISHRON
					|| record.npc_type == npc::GUIDE
					|| record.npc_type == npc::OLD_MAN,
				"tick {tick}: unported active NPC type {} at index {}",
				record.npc_type,
				record.index
			);
		}

		let expected = duke_record(dump);
		assert_eq!(expected.active, duke.active, "tick {tick} active");
		assert_close(
			tick,
			"position.x",
			expected.position[0],
			duke.position.x,
			&mut mismatches,
		);
		assert_close(
			tick,
			"position.y",
			expected.position[1],
			duke.position.y,
			&mut mismatches,
		);
		assert_close(
			tick,
			"velocity.x",
			expected.velocity[0],
			duke.velocity.x,
			&mut mismatches,
		);
		assert_close(
			tick,
			"velocity.y",
			expected.velocity[1],
			duke.velocity.y,
			&mut mismatches,
		);
		for slot in 0..4 {
			assert_close(
				tick,
				&format!("ai[{slot}]"),
				expected.ai[slot],
				duke.ai[slot],
				&mut mismatches,
			);
		}
		if expected.life != duke.life {
			println!(
				"tick {tick} life: expected {}, actual {}",
				expected.life, duke.life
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
