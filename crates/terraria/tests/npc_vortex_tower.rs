//! Oracle replay of the Lunar Tower Vortex (`NPC type 422`, `aiStyle 94`).
//!
//! The recording also carries the Old Man and Guide in earlier slots; their
//! `UpdateNPCs` draws advance the same RNG stream, so all three are stepped.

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

/// Every active record of the ported type.
fn lunar_tower_vortex_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|npc| npc.active && npc.npc_type == npc_ids::LUNAR_TOWER_VORTEX)
		.collect()
}

fn npc_from_record(record: &NpcState) -> Npc {
	let position = Vec2::new(record.position[0], record.position[1]);
	let mut npc = match record.npc_type {
		npc_ids::OLD_MAN => Npc::old_man(position),
		npc_ids::GUIDE => Npc::guide(position),
		npc_ids::LUNAR_TOWER_VORTEX => Npc::lunar_tower_vortex(position),
		other => panic!("unexpected NPC type {other}"),
	};
	npc.velocity = Vec2::new(record.velocity[0], record.velocity[1]);
	npc.life = record.life;
	npc.ai = record.ai;
	npc.target = record.target;
	npc.active = record.active;
	npc
}

#[test]
fn lunar_tower_vortex_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc422-a".to_owned());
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
	let start_records = lunar_tower_vortex_records(start_dump);
	assert_eq!(
		start_records.len(),
		1,
		"tick 0 has one active Lunar Tower Vortex"
	);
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
	world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);

	for record in &start_dump.npcs {
		assert_eq!(record.index as usize, world.npcs.len(), "slot order");
		world.npcs.push(npc_from_record(record));
	}

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump has the player
			// position the NPC AI actually saw.
			if let Some(player) = dumps[tick as usize].players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			world.day_time = dumps[tick as usize].header.day_time;
			world.update_npcs();
		}

		let records = lunar_tower_vortex_records(&dumps[tick as usize]);
		assert_eq!(
			records.len(),
			1,
			"tick {tick} has {} active type-422 records",
			records.len()
		);
		let expected = records[0];
		let actual = world
			.npcs
			.iter()
			.find(|npc| npc.npc_type == npc_ids::LUNAR_TOWER_VORTEX)
			.expect("vortex slot");
		assert_eq!(expected.active, actual.active, "tick {tick} active");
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

	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick} {field}: expected {expected}, actual {actual}");
		*mismatches += 1;
	}
}
