//! Recorded pass-31 comparison: the first thirty-two passes, ending with
//! `StoneToIceAndSiltPlusMudIntoSlush`.
//!
//! `/tmp/wg32-a.trtl` was recorded with `-worldgen-seed oracle-1 -worldgen-stop 32`.
//! The seed is CRC32("oracle-1") = 1144809147 and the reference tile hash is
//! `883e13cc1a289e44`. Set `ORACLE_WORLDGEN=/tmp/wg32-a.trtl` to run.

use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced `/tmp/wg32-a.trtl`.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the `StoneToIceAndSiltPlusMudIntoSlush` pass.
const REFERENCE_HASH: u64 = 0x883e_13cc_1a28_9e44;

#[test]
fn stone_to_ice_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let bytes = std::fs::read(&path).expect("read ORACLE_WORLDGEN");
	let reference = TileGrid::from_trtl(&bytes).expect("parse ORACLE_WORLDGEN");

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);
	let world = worldgen::
		generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_dirt_walls_rocks_in_dirt_dirt_in_rocks_clay_small_holes_dirt_layer_caves_rock_layer_caves_surface_caves_wavy_caves_ice_biome_grass_jungle_mud_caves_to_jungle_grass_desert_glowing_mushroom_patches_marble_granite_floating_islands_dirt_to_mud_silt_and_ores_and_webs_and_underworld_and_corruption_and_lakes_and_stone_to_ice(
			seed,
			reference.width,
			reference.height,
		);

	if world.tiles.tile_hash() != reference.tile_hash() {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				// TRTL does not record liquid type, and the hash ignores it.
				if (got.active, got.tile_type, got.wall, got.liquid)
					!= (want.active, want.tile_type, want.wall, want.liquid)
				{
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
			}
		}
		unreachable!("hashes differ but every tile matches");
	}
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
