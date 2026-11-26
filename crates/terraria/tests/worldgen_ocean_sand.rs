//! Recorded pass-2 comparison: `Terrain`, `Dunes` then `OceanSand`.
//!
//! `/tmp/wg3.trtl` was recorded in its own `-worldgen-stop 3` run. The seed
//! below is `UnifiedRandom(156789028).Next()`; the tick follows `/tmp/wg2.trtl`
//! by 1.44 s, matching the fixture timestamps. Set
//! `ORACLE_WORLDGEN=/tmp/wg3.trtl` to run.

use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced `/tmp/wg3.trtl`.
const REFERENCE_SEED: i32 = 2_019_820_099;

#[test]
fn ocean_sand_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let bytes = std::fs::read(&path).expect("read ORACLE_WORLDGEN");
	let reference = TileGrid::from_trtl(&bytes).expect("parse ORACLE_WORLDGEN");

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);
	let world =
		worldgen::generate_terrain_dunes_and_ocean_sand(seed, reference.width, reference.height);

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
