//! Oracle replay of the Eye of Cthulhu (`NPC type 4`, `aiStyle 4`).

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
/// `Main.worldSurface` from the oracle's `/tmp/oracle-oracle-1.wld` header.
const ORACLE_WORLD_SURFACE: f64 = 337.0;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
	let path = format!("{dumps_dir}/tick-{tick:06}.bin");
	let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
	Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

/// Every active Eye of Cthulhu or Servant of Cthulhu slot, in dump order.
///
/// The oracle may spawn servants mid-recording, so the replay must not assume
/// the boss stays at NPC index 0.
fn eye_records(dump: &Dump) -> Vec<NpcState> {
	dump.npcs
		.iter()
		.filter(|record| {
			record.active
				&& (record.npc_type == npc::EYEOF_CTHULHU
					|| record.npc_type == npc::SERVANTOF_CTHULHU)
		})
		.cloned()
		.collect()
}

#[test]
fn eye_of_cthulhu_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc4-a".to_owned());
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
	let start = eye_records(start_dump);
	assert!(!start.is_empty(), "tick {FIRST_TICK} has no Eye of Cthulhu");

	let player = start_dump.players.first().expect("tick 0 has a player");

	let mut world = World::new(world_tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start_dump.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start_dump.header.net_mode;
	world.player_dead = player.dead;

	let mut npcs: Vec<Npc> = start
		.iter()
		.map(|state| {
			assert_eq!(
				state.npc_type,
				npc::EYEOF_CTHULHU,
				"a Servant of Cthulhu before tick 0 is not replayable"
			);
			let mut eye = Npc::eye_of_cthulhu(Vec2::new(state.position[0], state.position[1]));
			eye.velocity = Vec2::new(state.velocity[0], state.velocity[1]);
			eye.life = state.life;
			eye.ai = state.ai;
			eye.target = state.target;
			eye.active = state.active;
			eye
		})
		.collect();

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump has the player
			// position the NPC AI actually saw.
			if let Some(player) = dumps[tick as usize].players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			for eye in &mut npcs {
				eye.update(&mut world);
			}
		}

		let expected_records = eye_records(&dumps[tick as usize]);
		if expected_records.len() != npcs.len() {
			println!(
				"tick {tick}: dump has {} Eye/Servant records, simulation has {}",
				expected_records.len(),
				npcs.len()
			);
			mismatches += 1;
			continue;
		}
		for (expected, actual) in expected_records.iter().zip(&npcs) {
			assert_close(tick, "position.x", expected.position[0], actual.position.x, &mut mismatches);
			assert_close(tick, "position.y", expected.position[1], actual.position.y, &mut mismatches);
			assert_close(tick, "velocity.x", expected.velocity[0], actual.velocity.x, &mut mismatches);
			assert_close(tick, "velocity.y", expected.velocity[1], actual.velocity.y, &mut mismatches);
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
	}

	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick} {field}: expected {expected}, actual {actual}");
		*mismatches += 1;
	}
}
