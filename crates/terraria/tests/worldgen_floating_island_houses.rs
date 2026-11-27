//! Recorded `FloatingIslandHouses` (generation pass index 69) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg69-v2-a.trtl` and
//! compares with the post-pass snapshot `/tmp/wg70-v2-a.trtl`
//! (`789256249b2d3f12`). Every tile field carried by TRTL v2 is compared, and
//! the first difference is reported.
//!
//! `GenVars.numIslandHouses` and the island coordinates are written by the
//! earlier `FloatingIslands` pass, so they are recovered by replaying that
//! pass; the recorded base supplies the tile grid.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE` override the snapshots.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the pass (`/tmp/wg70-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x7892_5624_9b2d_3f12;

#[test]
fn floating_island_houses_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg70-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg69-v2-a.trtl".to_owned());
	let base = TileGrid::from_trtl(&match std::fs::read(&base_path) { Ok(bytes) => bytes, Err(_) => return })
		.expect("parse base snapshot");
	assert_eq!(
		(base.width, base.height),
		(reference.width, reference.height)
	);

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	let mut world = worldgen::generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_and_floating_islands(
		seed,
		base.width,
		base.height,
	);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::floating_island_houses::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != REFERENCE_HASH {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got.active != want.active {
					panic!(
						"active differs at ({x}, {y}): got {}, expected {}",
						got.active, want.active
					);
				}
				if got.tile_type != want.tile_type {
					panic!(
						"type differs at ({x}, {y}): got {}, expected {}",
						got.tile_type, want.tile_type
					);
				}
				if got.wall != want.wall {
					panic!(
						"wall differs at ({x}, {y}): got {}, expected {}",
						got.wall, want.wall
					);
				}
				if got.liquid != want.liquid {
					panic!(
						"liquid differs at ({x}, {y}): got {}, expected {}",
						got.liquid, want.liquid
					);
				}
				if got.liquid_type != want.liquid_type {
					panic!(
						"liquidType differs at ({x}, {y}): got {}, expected {}",
						got.liquid_type, want.liquid_type
					);
				}
				if version == 2 {
					assert_eq!(
						world.tiles.slope(x, y),
						reference.slope(x, y),
						"slope differs at ({x}, {y})"
					);
					assert_eq!(
						world.tiles.frame_x(x, y),
						reference.frame_x(x, y),
						"frameX differs at ({x}, {y})"
					);
					assert_eq!(
						world.tiles.frame_y(x, y),
						reference.frame_y(x, y),
						"frameY differs at ({x}, {y})"
					);
					assert_eq!(
						world.tiles.half_brick(x, y),
						reference.half_brick(x, y),
						"halfBrick differs at ({x}, {y})"
					);
					assert_eq!(
						world.tiles.in_active(x, y),
						reference.in_active(x, y),
						"inActive differs at ({x}, {y})"
					);
				}
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
