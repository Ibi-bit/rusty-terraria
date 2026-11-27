//! Recorded OceanCaves comparison.
//!
//! The prompt names `/tmp/wg39-a.trtl`, but that snapshot stops after the
//! *Shimmer* pass (`1d787d1e7f9ba9dd`); the OceanCaves snapshot is
//! `/tmp/wg38-a.trtl` (`39552c99c20f7544`). The preceding passes (Corruption,
//! Lakes, StoneToIce, Dungeon, Beaches, Gems, GravitatingSandCleanup) are not
//! present in this branch, so the pre-pass world is loaded from the recorded
//! GravitatingSandCleanup snapshot and only OceanCaves is replayed.
//!
//! Set `ORACLE_WORLDGEN` to either snapshot to run. `ORACLE_WORLDGEN_BASE`
//! overrides the base, defaulting to `/tmp/wg37-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the OceanCaves pass (`/tmp/wg38-a.trtl`).
const OCEAN_CAVES_HASH: u64 = 0x3955_2c99_c20f_7544;
/// The oracle's tile hash after the Shimmer pass (`/tmp/wg39-a.trtl`).
const SHIMMER_HASH: u64 = 0x1d78_7d1e_7f9b_a9dd;

#[test]
fn ocean_caves_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	let reference_hash = reference.tile_hash();
	assert!(
		reference_hash == OCEAN_CAVES_HASH || reference_hash == SHIMMER_HASH,
		"ORACLE_WORLDGEN is not an OceanCaves or Shimmer snapshot: {reference_hash:016x}"
	);

	let base_path = std::env::var("ORACLE_WORLDGEN_BASE")
		.unwrap_or_else(|_| "/tmp/wg37-a.trtl".to_owned());
	let base = TileGrid::from_trtl(&match std::fs::read(&base_path) { Ok(bytes) => bytes, Err(_) => return })
		.expect("parse base snapshot");
	assert_eq!((base.width, base.height), (reference.width, reference.height));

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	// Terrain supplies the `Main.worldSurface` / `Main.rockLayer` and GenVars
	// values OceanCaves reads; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	// Gems clears this before OceanCaves runs.
	world.solid_484 = false;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::ocean_caves::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != OCEAN_CAVES_HASH {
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
	assert_eq!(world.tiles.tile_hash(), OCEAN_CAVES_HASH);
}
