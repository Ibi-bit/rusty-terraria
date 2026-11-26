//! Oracle replay of the Golem (`NPC type 245`, `aiStyle 45`), its head
//! (`246`, `aiStyle 46`) and fists (`247`/`248`, `aiStyle 47`).
//!
//! The Golem body spawns the head and both fists on its first update, so the
//! recording also exercises the spawn order and the slot indices. The Old Man
//! and Guide share the `UpdateNPCs` stream and are simulated alongside.
//!
//! The recording's arrows damage the left fist at ticks 53 and 95. Projectile
//! collision is outside this module, so each NPC's life is taken from the
//! current dump before the update: this feeds the external hit while keeping
//! the NPC's own life changes under test.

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

fn npc_from_record(record: &NpcState) -> Npc {
	let position = Vec2::new(record.position[0], record.position[1]);
	let mut npc = match record.npc_type {
		npc_ids::OLD_MAN => Npc::old_man(position),
		npc_ids::GUIDE => Npc::guide(position),
		npc_ids::GOLEM => Npc::golem(position),
		npc_ids::GOLEM_HEAD => Npc::golem_head(position),
		npc_ids::GOLEM_FIST_LEFT => Npc::golem_fist_left(position),
		npc_ids::GOLEM_FIST_RIGHT => Npc::golem_fist_right(position),
		other => panic!("unexpected NPC type {other}"),
	};
	npc.velocity = Vec2::new(record.velocity[0], record.velocity[1]);
	npc.life = record.life;
	npc.ai = record.ai;
	npc.target = record.target;
	npc.active = record.active;
	npc
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut usize) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick}: {field}: expected {expected}, got {actual}");
		*mismatches += 1;
	}
}

#[test]
fn golem_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc245-a".to_owned());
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

	let mut world = World::new(tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start.header.net_mode;
	world.player_dead = player.dead;
	world.player_zone_jungle = false;
	world.player_zone_lizard_temple = false;
	world.expert_mode = start.header.game_mode == 1;
	world.get_good_world = false;
	world.rng = UnifiedRandom::new(UPDATE_NPCS_RNG_SEED);

	// Preserve the recorded slot indices; the body is slot 199 and the head
	// and fists claim 2-4 when the body spawns them.
	world.npcs = (0..terraria_dump::MAX_NPCS)
		.map(|_| Npc::inactive_slot())
		.collect();
	for record in &start.npcs {
		let index = record.index as usize;
		world.npcs[index] = npc_from_record(record);
	}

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
			// Feed the arrows' external damage to the Golem pieces; the
			// Guide's own damage comes from the simulated fist collision.
			for record in &dump.npcs {
				if record.active && (npc_ids::GOLEM..=npc_ids::GOLEM_FIST_RIGHT).contains(&record.npc_type) {
					world.npcs[record.index as usize].life = record.life;
				}
			}
			world.update_npcs();
		}

		let expected_records: Vec<_> =
			dump.npcs.iter().filter(|record| record.active).collect();
		let simulated_active = world.npcs.iter().filter(|npc| npc.active).count();
		if expected_records.len() != simulated_active {
			println!(
				"tick {tick}: dump has {} active NPCs, simulation has {simulated_active}",
				expected_records.len()
			);
			mismatches += 1;
		}
		for expected in expected_records {
			let index = expected.index as usize;
			let npc = world
				.npcs
				.get(index)
				.unwrap_or_else(|| panic!("tick {tick}: missing slot {index}"));
			assert_eq!(
				expected.active, npc.active,
				"tick {tick} npc {index} active"
			);
			assert_eq!(
				expected.npc_type, npc.npc_type,
				"tick {tick} npc {index} type"
			);
			assert_close(
				tick,
				&format!("npc {index} position.x"),
				expected.position[0],
				npc.position.x,
				&mut mismatches,
			);
			assert_close(
				tick,
				&format!("npc {index} position.y"),
				expected.position[1],
				npc.position.y,
				&mut mismatches,
			);
			assert_close(
				tick,
				&format!("npc {index} velocity.x"),
				expected.velocity[0],
				npc.velocity.x,
				&mut mismatches,
			);
			assert_close(
				tick,
				&format!("npc {index} velocity.y"),
				expected.velocity[1],
				npc.velocity.y,
				&mut mismatches,
			);
			if expected.life != npc.life {
				println!(
					"tick {tick} npc {index} life: expected {}, actual {}",
					expected.life, npc.life
				);
				mismatches += 1;
			}
			for (slot, want) in expected.ai.iter().enumerate() {
				assert_close(
					tick,
					&format!("npc {index} ai[{slot}]"),
					*want,
					npc.ai[slot],
					&mut mismatches,
				);
			}
		}
	}

	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}
