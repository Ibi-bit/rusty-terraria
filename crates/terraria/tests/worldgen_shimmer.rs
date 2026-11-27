//! Recorded `Shimmer` + `DirtWallCleanup` comparison.
//!
//! The prompt's `/tmp/wg40-a.trtl` stops after the oracle's 40th pass,
//! `Clean Up Dirt` (`57dcf5a9900fa9dd`); `Shimmer` is the 39th pass
//! (`/tmp/wg39-a.trtl`, `1d787d1e7f9ba9dd`). The intervening passes are not on
//! this branch, so the pre-Shimmer world is replayed from `/tmp/wg38-a.trtl`
//! and both passes are run from that recorded state.
//!
//! Set `ORACLE_WORLDGEN=/tmp/wg40-a.trtl` (or `/tmp/wg39-a.trtl`) to run.
//! `ORACLE_WORLDGEN_BASE` overrides the base snapshot, defaulting to
//! `/tmp/wg38-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// `/tmp/wg39-a.trtl`: the oracle's hash after `Shimmer`.
const SHIMMER_HASH: u64 = 0x1d78_7d1e_7f9b_a9dd;
/// `/tmp/wg40-a.trtl`: the oracle's hash after `DirtWallCleanup`.
const CLEANUP_HASH: u64 = 0x57dc_f5a9_900f_a9dd;

#[test]
fn shimmer_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	let reference_hash = reference.tile_hash();
	assert!(
		reference_hash == SHIMMER_HASH || reference_hash == CLEANUP_HASH,
		"ORACLE_WORLDGEN is not a Shimmer or Clean Up Dirt snapshot: {reference_hash:016x}"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg38-a.trtl".to_owned());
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
	// values Shimmer reads; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::shimmer::apply_pass(&mut world, &mut rng);
	assert_eq!(world.tiles.tile_hash(), SHIMMER_HASH);

	if reference_hash == CLEANUP_HASH {
		let mut rng = UnifiedRandom::new(seed);
		worldgen::dirt_wall_cleanup::apply_pass(&mut world, &mut rng);
		assert_eq!(world.tiles.tile_hash(), CLEANUP_HASH);
	}

	if world.tiles.tile_hash() != reference_hash {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if (got.active, got.tile_type, got.wall, got.liquid)
					!= (want.active, want.tile_type, want.wall, want.liquid)
				{
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
			}
		}
		unreachable!("hashes differ but every tile matches");
	}
	assert_eq!(world.tiles.tile_hash(), reference_hash);
}
