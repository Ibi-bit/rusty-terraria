//! Oracle replay of the Unicorn (`NPC type 86`, `aiStyle 26`).
//!
//! The recording drops one Unicorn near the Guide, who eventually hits it with
//! an arrow. The projectile is not part of this module, so the replay advances
//! the recorded projectile by one tick from the previous dump and applies the
//! resulting hit through `Npc::strike`. Every active type-86 record in each
//! dump is compared.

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
/// The Guide's Wooden Bow arrow carries this knockback; the dump does not
/// record `Projectile.knockBack`.
const ARROW_KNOCKBACK: f32 = 2.75;
/// TRTL v1 does not carry `Tile.slope`. These are the nonzero slopes the
/// oracle exported for the tiles along the recorded path.
const RECORDED_SLOPES: &[(i32, i32, u8)] = &[(2100, 248, 1), (2103, 249, 1)];
/// TRTL v1 does not carry the half-block bit either; this is the half block
/// the Unicorn climbs first.
const RECORDED_HALF_BRICKS: &[(i32, i32)] = &[(2105, 250)];

fn load_dump(dumps_dir: &str, tick: u64) -> Dump {
	let path = format!("{dumps_dir}/tick-{tick:06}.bin");
	let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
	Dump::decode(&bytes).unwrap_or_else(|error| panic!("decode {path}: {error}"))
}

/// Every active record of the ported type.
fn unicorn_records(dump: &Dump) -> Vec<&NpcState> {
	dump.npcs
		.iter()
		.filter(|npc| npc.active && npc.npc_type == npc_ids::UNICORN)
		.collect()
}

/// Advances every projectile from `previous` by one tick (the arrows in this
/// recording move by their velocity only) and applies a hit when the resulting
/// rectangle overlaps the NPC. This runs after the NPC update, matching
/// `Projectiles` updating after `NPCs` in `Main.DoUpdateInWorld_Inner`.
fn apply_projectile_hits(npc: &mut Npc, previous: &Dump) {
	for projectile in &previous.projectiles {
		if !projectile.active {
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
fn unicorn_matches_oracle() {
	let tiles_path =
		std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
	let dumps_dir =
		std::env::var("ORACLE_DUMPS").unwrap_or_else(|_| "/tmp/npc86-a".to_owned());
	if !Path::new(&tiles_path).exists() || !Path::new(&dumps_dir).exists() {
		return;
	}

	let bytes = fs::read(&tiles_path).expect("read ORACLE_TILES");
	let mut world_tiles = TileGrid::from_trtl(&bytes).expect("parse ORACLE_TILES");
	for &(x, y, slope) in RECORDED_SLOPES {
		world_tiles.set_slope(x, y, slope);
	}

	let mut dumps = Vec::new();
	for tick in FIRST_TICK..=LAST_TICK {
		dumps.push(load_dump(&dumps_dir, tick));
	}

	let start_dump = &dumps[FIRST_TICK as usize];
	let start_records = unicorn_records(start_dump);
	assert_eq!(start_records.len(), 1, "tick 0 has one active Unicorn");
	let start = start_records[0].clone();
	let player = start_dump.players.first().expect("tick 0 has a player");

	let mut world = World::new(world_tiles);
	world.player_position = Vec2::new(player.position[0], player.position[1]);
	world.player_width = 20;
	world.player_height = 42;
	world.day_time = start_dump.header.day_time;
	world.world_surface = ORACLE_WORLD_SURFACE;
	world.net_mode = start_dump.header.net_mode;
	for &(x, y) in RECORDED_HALF_BRICKS {
		world.half_bricks.insert((x, y));
	}

	let mut npc = Npc::unicorn(Vec2::new(start.position[0], start.position[1]));
	npc.velocity = Vec2::new(start.velocity[0], start.velocity[1]);
	npc.life = start.life;
	npc.ai = start.ai;
	npc.target = start.target;
	npc.active = start.active;

	let mut mismatches = 0;
	for tick in FIRST_TICK..=LAST_TICK {
		let dump = &dumps[tick as usize];
		if tick > FIRST_TICK {
			// Players update before NPCs, so this tick's dump carries the
			// player position the NPC AI actually saw.
			if let Some(player) = dump.players.first() {
				world.player_position = Vec2::new(player.position[0], player.position[1]);
			}
			world.day_time = dump.header.day_time;
			world.net_mode = dump.header.net_mode;
			npc.update(&mut world);
			apply_projectile_hits(&mut npc, &dumps[(tick - 1) as usize]);
		}

		let records = unicorn_records(dump);
		assert_eq!(
			records.len(),
			1,
			"tick {tick} has one active Unicorn, got {}",
			records.len()
		);
		let expected = records[0];
		assert_eq!(expected.active, npc.active, "tick {tick} active");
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
	}

	assert_eq!(mismatches, 0, "{mismatches} field mismatches");
}

fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
	if (expected - actual).abs() > TOLERANCE {
		println!("tick {tick} {field}: expected {expected}, actual {actual}");
		*mismatches += 1;
	}
}
