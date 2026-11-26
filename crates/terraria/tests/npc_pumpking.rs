//! Oracle replay of Pumpking (`NPC type 327`, `aiStyle 58`) and the two
//! Pumpking Blades (`NPC type 328`, `aiStyle 59`) it spawns on the first tick.
//!
//! The recording also carries a Guide and an Old Man (both `aiStyle 7`); they
//! belong to another module and are kept as reserved slots. Every active
//! type-327/type-328 record in each dump is compared, including the blades the
//! boss appends to the NPC array.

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

/// Every active record of the Pumpking or one of its blades, in dump order.
fn pumpking_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|npc| {
			npc.active
				&& (npc.npc_type == npc_ids::PUMPKING
					|| npc.npc_type == npc_ids::PUMPKING_BLADE)
		})
		.collect()
}

#[test]
fn pumpking_and_blades_match_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir = std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc327-a".to_owned());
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
	let start_records = pumpking_records(start_dump);
	assert_eq!(start_records.len(), 1, "tick 0 has one active Pumpking");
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

	// The Guide and Old Man occupy slots 0 and 1; the Pumpking is slot 2 and
	// `NewNPC(start = whoAmI)` therefore puts its blades in slots 3 and 4.
	assert_eq!(start.index, 2, "the Pumpking starts in slot 2");
	world.npcs.push(Npc::reserved_slot());
	world.npcs.push(Npc::reserved_slot());
	let mut pumpking = Npc::pumpking(Vec2::new(start.position[0], start.position[1]));
	pumpking.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	pumpking.life = start.life;
	pumpking.ai = start.ai;
	pumpking.target = start.target;
	pumpking.active = start.active;
	world.npcs.push(pumpking);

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

		let expected_records = pumpking_records(dump);
		let actual_records: Vec<_> = world
			.npcs
			.iter()
			.filter(|npc| {
				npc.active
					&& (npc.npc_type == npc_ids::PUMPKING
						|| npc.npc_type == npc_ids::PUMPKING_BLADE)
			})
			.collect();
		assert_eq!(
			actual_records.len(),
			expected_records.len(),
			"tick {tick}: {} ported active records, expected {}",
			actual_records.len(),
			expected_records.len()
		);

		for expected in &expected_records {
			let actual = world
				.npcs
				.get(expected.index as usize)
				.unwrap_or_else(|| panic!("tick {tick}: missing slot {}", expected.index));
			assert_eq!(
				actual.npc_type, expected.npc_type,
				"tick {tick}: slot {} type",
				expected.index
			);
			assert_eq!(
				actual.active, expected.active,
				"tick {tick}: slot {} active",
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
			if expected.target != actual.target {
				println!(
					"tick {tick} slot {} target: expected {}, actual {}",
					expected.index, expected.target, actual.target
				);
				mismatches += 1;
			}
		}
	}

	let last = &dumps[LAST_TICK as usize];
	let pumpking = pumpking_records(last)
		.into_iter()
		.find(|npc| npc.npc_type == npc_ids::PUMPKING)
		.expect("last tick has a Pumpking");
	assert_eq!(pumpking.position[0], 33790.0);
	assert_eq!(pumpking.position[1], 5191.0005);
	assert_eq!(pumpking.life, 26000);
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
