//! Recorded `LivingTrees` comparison.
//!
//! Only the new pass is replayed on `/tmp/wg42-a.trtl`; the result is compared
//! with `/tmp/wg43-a.trtl`.
//!
//! Set `ORACLE_WORLDGEN=/tmp/wg43-a.trtl` to run. `ORACLE_WORLDGEN_BASE`
//! overrides the base, defaulting to `/tmp/wg42-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the `LivingTrees` pass (`/tmp/wg43-a.trtl`).
const LIVING_TREES_HASH: u64 = 0x25bd_f3b9_759a_5615;

#[test]
fn living_trees_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		LIVING_TREES_HASH,
		"ORACLE_WORLDGEN is not a LivingTrees snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg42-a.trtl".to_owned());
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

	// Earlier passes on a scratch world supply the `GenVars` values this pass
	// reads (`worldSurface`, `rockLayer`, `numMCaves`/`mCaveX`); the recorded
	// base supplies the tile grid.
	let mut world = worldgen::generate_terrain_dunes_ocean_sand_sand_patches_tunnels_and_mountain_caves(
		seed, base.width, base.height,
	);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::living_trees::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != LIVING_TREES_HASH {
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
	assert_eq!(world.tiles.tile_hash(), LIVING_TREES_HASH);
}
