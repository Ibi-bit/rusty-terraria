//! Recorded pass-0 comparison.
//!
//! `/tmp/wg1.trtl` was recorded with `-worldgen-stop 1`. That harness path
//! seeds the world from `Environment.TickCount` and ignores `-seed`, so the
//! task label "seed oracle-1" does not match the fixture. The recorded tick
//! maps to [`REFERENCE_SEED`]; `WorldGen.Reset` and the pass RNG are both
//! driven by that value. Set `ORACLE_WORLDGEN=/tmp/wg1.trtl` to run.

use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced `/tmp/wg1.trtl`.
const REFERENCE_SEED: i32 = 89_534_530;

#[test]
fn terrain_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let bytes = std::fs::read(&path).expect("read ORACLE_WORLDGEN");
	let reference = TileGrid::from_trtl(&bytes).expect("parse ORACLE_WORLDGEN");

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);
	let world = worldgen::generate_terrain(seed, reference.width, reference.height);

	if world.tiles.tile_hash() != reference.tile_hash() {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got != want {
					panic!(
						"first differing tile at ({x}, {y}): got {got:?}, expected {want:?}"
					);
				}
			}
		}
		unreachable!("hashes differ but every tile matches");
	}
	assert_eq!(world.tiles.tile_hash(), reference.tile_hash());
}
