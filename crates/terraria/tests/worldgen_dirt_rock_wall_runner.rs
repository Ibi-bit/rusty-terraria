//! Recorded `DirtRockWallRunner` comparison.
//!
//! The predecessor `/tmp/wg41-a.trtl` is identical to `/tmp/wg40-a.trtl` for
//! this seed (`57dcf5a9900fa9dd`, after `DirtWallCleanup`); only the new pass is
//! replayed, so the result is compared with `/tmp/wg42-a.trtl`.
//!
//! Set `ORACLE_WORLDGEN=/tmp/wg42-a.trtl` to run. `ORACLE_WORLDGEN_BASE`
//! overrides the base, defaulting to `/tmp/wg41-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `DirtRockWallRunner` (`/tmp/wg42-a.trtl`).
const DIRT_ROCK_WALL_RUNNER_HASH: u64 = 0x10e4_4b3a_6573_a9dd;

#[test]
fn dirt_rock_wall_runner_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	let reference_hash = reference.tile_hash();
	assert!(
		reference_hash == DIRT_ROCK_WALL_RUNNER_HASH,
		"ORACLE_WORLDGEN is not a DirtRockWallRunner snapshot: {reference_hash:016x}"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg41-a.trtl".to_owned());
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

	// Terrain supplies the `Main.worldSurface` value the pass reads; the
	// recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::dirt_rock_wall_runner::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != reference_hash {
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
	assert_eq!(world.tiles.tile_hash(), reference_hash);
}
