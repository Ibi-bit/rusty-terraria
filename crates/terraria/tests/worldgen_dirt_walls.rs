//! Recorded pass-6 comparison: `Terrain`, `Dunes`, `OceanSand`, `SandPatches`,
//! `Tunnels`, `MountainCaves` and `DirtWallBackgrounds`.
//!
//! `/tmp/wg7-a.trtl` was recorded with `-worldgen-seed oracle-1 -worldgen-stop 7`.
//! The seed is CRC32("oracle-1") = 1144809147 and the reference tile hash is
//! `c9254a46c23b360b`. Set `ORACLE_WORLDGEN=/tmp/wg7-a.trtl` to run.

use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced `/tmp/wg7-a.trtl`.
const REFERENCE_SEED: i32 = 1_144_809_147;

#[test]
fn dirt_wall_backgrounds_pass_matches_recorded_world() {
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
		generate_terrain_dunes_ocean_sand_sand_patches_tunnels_mountain_caves_and_dirt_walls(
			seed,
			reference.width,
			reference.height,
		);

	if world.tiles.tile_hash() != reference.tile_hash() {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got != want {
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
			}
		}
		unreachable!("hashes differ but every tile matches");
	}
	assert_eq!(world.tiles.tile_hash(), reference.tile_hash());
}
