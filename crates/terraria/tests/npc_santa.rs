//! Oracle replay of Santa-NK1 (`NPC type 346`, `aiStyle 61`).
//!
//! The recording runs 101 daytime updates with `Main.netMode == 2`, so the AI
//! takes the daytime drift branch but still runs its native-server projectile
//! timer block. The Old Man and Guide are present but belong to the town-NPC
//! module and are kept as reserved slots. Every active record is type-checked
//! so an unexpected spawn fails instead of being ignored.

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
/// `Main.worldSurface` from the oracle's `.wld` header.
const ORACLE_WORLD_SURFACE: f64 = 337.0;
/// `_sessionRngSeed ^ "UpdateNPCs".GetHashCode()` in the Mono oracle.
const UPDATE_NPCS_RNG_SEED: i32 = -1_298_494_174;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
	let path = format!("{dumps_dir}/tick-{tick:06}.bin");
	let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
	Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn santa_record(dump: &Dump) -> &NpcState {
	let records: Vec<&NpcState> = dump
		.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc_ids::SANTA_NK1)
		.collect();
	assert_eq!(
		records.len(),
		1,
		"tick {} has one Santa-NK1",
		dump.header.tick
	);
	records[0]
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut usize) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick}: {field}: expected {expected}, got {actual}");
		*mismatches += 1;
	}
}

#[test]
fn santa_nk1_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc346-a".to_owned());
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
	let start_santa = santa_record(start);
	assert_eq!(start_santa.index, 2, "Santa-NK1 starts in slot 2");

	let mut world = World::new(tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start.header.net_mode;
	world.player_dead = player.dead;
	world.expert_mode = start.header.game_mode == 1;
	world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);

	// Slots 0 and 1 hold the Old Man and Guide, which this module does not
	// simulate; Santa-NK1 is slot 2.
	world.npcs.push(Npc::reserved_slot());
	world.npcs.push(Npc::reserved_slot());
	let mut santa = Npc::santa_nk1(Vec2::new(
		start_santa.position[0],
		start_santa.position[1],
	));
	santa.velocity = Vec2::new(start_santa.velocity[0], start_santa.velocity[1]);
	santa.life = start_santa.life;
	santa.ai = start_santa.ai;
	santa.target = start_santa.target;
	santa.active = start_santa.active;
	world.npcs.push(santa);

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		let dump = &dumps[tick as usize];
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump has the player
			// state the NPC AI actually saw.
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			world.day_time = dump.header.day_time;
			world.update_npcs();
		}

		// The recording has no live projectiles and the recorded RNG stream
		// never rolls one of Santa-NK1's timer projectiles in these 101 ticks.
		assert!(
			dump.projectiles.is_empty(),
			"tick {tick}: unexpected oracle projectile"
		);
		assert!(
			world.spawned_projectiles.is_empty(),
			"tick {tick}: simulation spawned an unrecorded projectile"
		);

		// Fail loudly on unported active records rather than skipping them.
		for record in dump.npcs.iter().filter(|record| record.active) {
			assert!(
				record.npc_type == npc_ids::SANTA_NK1
					|| record.npc_type == npc_ids::GUIDE
					|| record.npc_type == npc_ids::OLD_MAN,
				"tick {tick}: unported active NPC type {} at index {}",
				record.npc_type,
				record.index
			);
		}

		let expected = santa_record(dump);
		let actual = world
			.npcs
			.get(expected.index as usize)
			.unwrap_or_else(|| panic!("tick {tick}: missing slot {}", expected.index));
		assert_eq!(actual.npc_type, expected.npc_type, "tick {tick}: type");
		assert_eq!(
			actual.active, expected.active,
			"tick {tick}: slot {} active",
			expected.index
		);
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
				"tick {tick} life: expected {}, actual {}",
				expected.life, actual.life
			);
			mismatches += 1;
		}
	}

	let last = &dumps[LAST_TICK as usize];
	let expected = santa_record(last);
	let actual = &world.npcs[2];
	assert_eq!(actual.position.x, expected.position[0]);
	assert_eq!(actual.position.y, expected.position[1]);
	assert_eq!(actual.velocity.x, expected.velocity[0]);
	assert_eq!(actual.velocity.y, expected.velocity[1]);
	assert_eq!(actual.life, 18000);
	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}
