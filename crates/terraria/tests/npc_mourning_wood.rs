//! Oracle replay of Mourning Wood (`NPC type 325`, `aiStyle 57`).
//!
//! The recording runs 101 updates, all in `Main.dayTime`, so the boss stays in
//! the daytime descent and ground-probe branch and spawns no projectiles. A
//! Guide and an Old Man share the world but belong to the town-NPC module and
//! are kept as reserved slots. Every active record is checked so an
//! unexpected spawn fails instead of being ignored.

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

fn mourning_wood_record(dump: &Dump) -> &NpcState {
	let records: Vec<&NpcState> = dump
		.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc::MOURNING_WOOD)
		.collect();
	assert_eq!(
		records.len(),
		1,
		"tick {} has one Mourning Wood",
		dump.header.tick
	);
	records[0]
}

#[test]
fn mourning_wood_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc325-a".to_owned());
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
	let start = mourning_wood_record(start_dump).clone();
	let player = start_dump.players.first().expect("tick 0 has a player");

	let mut world = World::new(world_tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start_dump.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start_dump.header.net_mode;
	world.player_dead = player.dead;

	// The Old Man and Guide occupy slots 0 and 1; the Mourning Wood is slot 2.
	assert_eq!(start.index, 2, "the Mourning Wood starts in slot 2");
	world.npcs.push(Npc::reserved_slot());
	world.npcs.push(Npc::reserved_slot());
	let mut boss = Npc::mourning_wood(Vec2::new(start.position[0], start.position[1]));
	boss.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	boss.life = start.life;
	boss.ai = start.ai;
	boss.target = start.target;
	boss.active = start.active;
	world.npcs.push(boss);

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		let dump = &dumps[tick as usize];
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump has the player
			// position the NPC AI actually saw.
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			world.day_time = dump.header.day_time;
			world.update_npcs();
		}

		// Fail loudly on unported active records rather than skipping them.
		for record in dump.npcs.iter().filter(|record| record.active) {
			assert!(
				record.npc_type == npc::MOURNING_WOOD
					|| record.npc_type == npc::GUIDE
					|| record.npc_type == npc::OLD_MAN,
				"tick {tick}: unported active NPC type {} at index {}",
				record.npc_type,
				record.index
			);
		}
		assert_eq!(
			world.npcs.iter().filter(|npc| npc.active).count(),
			dump.npcs.iter().filter(|npc| npc.active).count(),
			"tick {tick}: active NPC count"
		);

		let expected = mourning_wood_record(dump);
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
	let expected = mourning_wood_record(last);
	let actual = &world.npcs[2];
	assert_eq!(actual.position.x, expected.position[0]);
	assert_eq!(actual.position.y, expected.position[1]);
	assert_eq!(actual.velocity.x, expected.velocity[0]);
	assert_eq!(actual.velocity.y, expected.velocity[1]);
	assert_eq!(actual.position.x, 33758.0);
	assert!((actual.position.y - 3862.002).abs() < 1e-3);
	assert_eq!(actual.life, 14000);
	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(
	tick: u64,
	field: &str,
	expected: f32,
	actual: f32,
	mismatches: &mut u32,
) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick} {field}: expected {expected}, actual {actual}");
		*mismatches += 1;
	}
}
