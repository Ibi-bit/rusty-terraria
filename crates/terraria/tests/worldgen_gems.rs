//! Recorded `Gems` comparison.
//!
//! `Gems` is the harness's pass 35: `/tmp/wg35-a.trtl` is the world after
//! `Beaches` (`692151fa763fd63e`) and `/tmp/wg36-a.trtl` is the world after
//! `Gems` (`2c1defd71688aaea`). Only `Gems` is replayed from the recorded
//! base.
//!
//! Set `ORACLE_WORLDGEN=/tmp/wg36-a.trtl` to run. `ORACLE_WORLDGEN_BASE`
//! overrides the base, defaulting to `/tmp/wg35-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the `Gems` pass (`/tmp/wg36-a.trtl`).
const GEMS_HASH: u64 = 0x2c1d_efd7_1688_aaea;

#[test]
fn gems_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		GEMS_HASH,
		"ORACLE_WORLDGEN is not the Gems snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg35-a.trtl".to_owned());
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

	// Terrain supplies the `Main.worldSurface` / `Main.rockLayer` and GenVars
	// values Gems reads; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	// `GenVars.UndergroundDesertLocation`, set by the Desert pass. The oracle
	// log records `combined=3157,316,320,693`, inflated by 10.
	world.gen.underground_desert_x = 3147;
	world.gen.underground_desert_y = 306;
	world.gen.underground_desert_width = 340;
	world.gen.underground_desert_height = 713;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::gems::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != GEMS_HASH {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got != want {
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), GEMS_HASH);
}
