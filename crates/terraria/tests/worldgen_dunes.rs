//! Recorded pass-1 comparison: `Terrain` then `Dunes`.
//!
//! `/tmp/wg2.trtl` was recorded in its own `-worldgen-stop 2` run, so its
//! tick-derived seed differs from `/tmp/wg1.trtl`. The seed below is
//! `UnifiedRandom(156787590).Next()`; it matches the recorded terrain in
//! columns Dunes cannot reach (the whole `x < 200` and `x >= width - 200`
//! bands). Set `ORACLE_WORLDGEN=/tmp/wg2.trtl` to run.

use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced `/tmp/wg2.trtl`.
const REFERENCE_SEED: i32 = 1_488_099_274;

#[test]
fn dunes_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let bytes = std::fs::read(&path).expect("read ORACLE_WORLDGEN");
	let reference = TileGrid::from_trtl(&bytes).expect("parse ORACLE_WORLDGEN");

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);
	let world = worldgen::generate_terrain_and_dunes(seed, reference.width, reference.height);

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
