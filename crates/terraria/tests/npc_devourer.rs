//! Oracle replay of the Devourer head/body/tail (`NPC types 7/8/9`,
//! `aiStyle 6`).
//!
//! The recording also contains two unrelated surface NPCs; their slots only
//! keep the chain's indices aligned, and they are not compared.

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

fn worm_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|record| {
			record.active
				&& matches!(
					record.npc_type,
					npc_ids::DEVOURER_HEAD
						| npc_ids::DEVOURER_BODY
						| npc_ids::DEVOURER_TAIL
				)
		})
		.collect()
}

#[test]
fn devourer_chain_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc7-a".to_owned());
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
	let start = worm_records(start_dump);
	assert_eq!(start.len(), 1, "tick 0 has one Devourer head");
	let head_state = start[0];
	assert_eq!(head_state.npc_type, npc_ids::DEVOURER_HEAD);
	let head_index = head_state.index as usize;
	let player = start_dump.players.first().expect("tick 0 has a player");

	let mut world = World::new(world_tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start_dump.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start_dump.header.net_mode;
	world.player_dead = player.dead;

	// Keep the head at the dump's slot; NewNPC scans forward from the parent's
	// slot, so the two pre-existing NPC slots must remain occupied.
	world.npcs = (0..head_index).map(|_| Npc::reserved_slot()).collect();
	let mut head = Npc::devourer_head(Vec2::new(head_state.position[0], head_state.position[1]));
	head.velocity = Vec2::new(head_state.velocity[0], head_state.velocity[1]);
	head.life = head_state.life;
	head.ai = head_state.ai;
	head.target = head_state.target;
	head.active = head_state.active;
	world.npcs.push(head);

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		if tick > FIRST_TICK {
			let dump = &dumps[tick as usize];
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_dead = player.dead;
			}
			world.day_time = dump.header.day_time;
			world.update_npcs();
		}

		let dump_active = dumps[tick as usize]
			.npcs
			.iter()
			.filter(|record| record.active)
			.count();
		let world_active = world.npcs.iter().filter(|npc| npc.active).count();
		if dump_active != world_active {
			println!(
				"tick {tick}: dump has {dump_active} active NPCs, simulation has {world_active}"
			);
			mismatches += 1;
		}

		let expected_records = worm_records(&dumps[tick as usize]);
		let actual_count = world
			.npcs
			.iter()
			.filter(|npc| {
				npc.active
					&& matches!(
						npc.npc_type,
						npc_ids::DEVOURER_HEAD
							| npc_ids::DEVOURER_BODY
							| npc_ids::DEVOURER_TAIL
					)
			})
			.count();
		if expected_records.len() != actual_count {
			println!(
				"tick {tick}: dump has {} Devourer records, simulation has {actual_count}",
				expected_records.len()
			);
			mismatches += 1;
			continue;
		}
		for expected in expected_records {
			let actual = &world.npcs[expected.index as usize];
			assert_eq!(actual.npc_type, expected.npc_type, "tick {tick} slot {}", expected.index);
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
					"tick {tick} slot {} life: expected {}, actual {}",
					expected.index, expected.life, actual.life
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
