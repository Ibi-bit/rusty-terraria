//! Recorded pass-34 comparison: `BeachesAndOceanCleanup`.
//!
//! The prompt names `/tmp/wg34-a.trtl` as the input and `/tmp/wg35-a.trtl`
//! (`692151fa763fd63e`) as the reference, both with seed 1144809147.
//! Intermediate passes are not present in this branch, so the pre-pass world
//! is loaded from the recorded base and only Beaches is replayed.
//!
//! Set `ORACLE_WORLDGEN` to the reference snapshot to run. `ORACLE_WORLDGEN_BASE`
//! overrides the base, defaulting to `/tmp/wg34-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the BeachesAndOceanCleanup pass.
const BEACHES_HASH: u64 = 0x6921_51fa_763f_d63e;

#[test]
fn beaches_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		BEACHES_HASH,
		"ORACLE_WORLDGEN is not the Beaches snapshot"
	);

	let base_path = std::env::var("ORACLE_WORLDGEN_BASE")
		.unwrap_or_else(|_| "/tmp/wg34-a.trtl".to_owned());
	let base = TileGrid::from_trtl(&match std::fs::read(&base_path) { Ok(bytes) => bytes, Err(_) => return })
		.expect("parse base snapshot");
	assert_eq!((base.width, base.height), (reference.width, reference.height));

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	// Terrain supplies the Reset values Beaches reads; the recorded base
	// supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::beaches::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != BEACHES_HASH {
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
	}
	assert_eq!(world.tiles.tile_hash(), BEACHES_HASH);
}
