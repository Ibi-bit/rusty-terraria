//! Oracle replay of Deerclops (`NPC type 668`, `aiStyle 123`).
//!
//! The recording has three active NPCs: the Old Man and Guide occupy slots 0
//! and 1 and belong to the town-NPC module. They are kept as reserved slots so
//! Deerclops stays in slot 2.
//!
//! A Guide arrow hits Deerclops on tick 69 (life 7000 -> 6993). Projectiles are
//! another module, so the replay advances the recorded arrow by one tick and
//! applies the resulting hit through `Npc::strike`. Deerclops has
//! `knockBackResist = 0`, so the hit only changes life.

use std::fs;
use std::path::Path;

use terraria::data;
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
/// The Guide's arrow carries this knockback; the dump does not record
/// `Projectile.knockBack`.
const ARROW_KNOCKBACK: f32 = 2.75;

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
	let path = format!("{dumps_dir}/tick-{tick:06}.bin");
	let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
	Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

fn deerclops_record(dump: &Dump) -> &NpcState {
	let records: Vec<&NpcState> = dump
		.npcs
		.iter()
		.filter(|record| record.active && record.npc_type == npc_ids::DEERCLOPS)
		.collect();
	assert_eq!(
		records.len(),
		1,
		"tick {} has one Deerclops",
		dump.header.tick
	);
	records[0]
}

/// Applies a recorded projectile hit when the projectile leaves the active set
/// and its next-tick rectangle overlaps Deerclops. Projectiles update after
/// NPCs in `Main.DoUpdateInWorld_Inner`, so this runs after [`Npc::update`].
fn apply_projectile_hits(npc: &mut Npc, previous: &Dump, current: &Dump) {
	for projectile in &previous.projectiles {
		if !projectile.active {
			continue;
		}
		let still_active = current
			.projectiles
			.iter()
			.any(|next| next.active && next.index == projectile.index);
		if still_active {
			continue;
		}
		let Some(stats) = data::projectile(projectile.projectile_type as u16) else {
			continue;
		};
		let next_x = projectile.position[0] + projectile.velocity[0];
		let next_y = projectile.position[1] + projectile.velocity[1];
		let intersects = next_x + stats.width as f32 > npc.position.x
			&& next_x < npc.position.x + npc.width as f32
			&& next_y + stats.height as f32 > npc.position.y
			&& next_y < npc.position.y + npc.height as f32;
		if intersects {
			let hit_direction = if projectile.velocity[0] >= 0.0 { 1 } else { -1 };
			npc.strike(projectile.damage, ARROW_KNOCKBACK, hit_direction);
		}
	}
}

#[test]
fn deerclops_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc668-a".to_owned());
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
	let start = deerclops_record(start_dump).clone();
	let player = start_dump.players.first().expect("tick 0 has a player");

	let mut world = World::new(world_tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_velocity = Vec2::new(player.velocity[0], player.velocity[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start_dump.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start_dump.header.net_mode;
	world.player_dead = player.dead;
	world.player_active_buffs = player.active_buffs;
	world.expert_mode = start_dump.header.game_mode == 1;

	assert_eq!(start.index, 2, "Deerclops starts in slot 2");
	world.npcs.push(Npc::reserved_slot());
	world.npcs.push(Npc::reserved_slot());
	let mut boss = Npc::deerclops(Vec2::new(start.position[0], start.position[1]));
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
			// state the AI actually saw.
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
				world.player_velocity = Vec2::new(player.velocity[0], player.velocity[1]);
				world.player_dead = player.dead;
				world.player_active_buffs = player.active_buffs;
			}
			world.day_time = dump.header.day_time;
			world.update_npcs();
			if let Some(boss) = world.npcs.get_mut(2) {
				apply_projectile_hits(
					boss,
					&dumps[(tick - 1) as usize],
					dump,
				);
			}
		}

		// Fail loudly on unported active records rather than skipping them.
		for record in dump.npcs.iter().filter(|record| record.active) {
			assert!(
				record.npc_type == npc_ids::DEERCLOPS
					|| record.npc_type == npc_ids::GUIDE
					|| record.npc_type == npc_ids::OLD_MAN,
				"tick {tick}: unported active NPC type {} at index {}",
				record.npc_type,
				record.index
			);
		}

		let expected = deerclops_record(dump);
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
	let expected = deerclops_record(last);
	let actual = &world.npcs[2];
	assert_eq!(actual.position.x, expected.position[0]);
	assert_eq!(actual.position.y, expected.position[1]);
	assert_eq!(actual.velocity.x, expected.velocity[0]);
	assert_eq!(actual.velocity.y, expected.velocity[1]);
	assert_eq!(actual.life, 6993);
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
