//! Recorded `LivingTreeWalls` comparison.
//!
//! Replays only `LivingTreeWalls` on the pre-pass snapshot `/tmp/wg43-a.trtl`
//! and compares with the post-pass snapshot `/tmp/wg44-a.trtl`
//! (`13a3016dc4e45615`).
//!
//! Set `ORACLE_WORLDGEN` to override the reference snapshot;
//! `ORACLE_WORLDGEN_BASE` overrides the base, defaulting to `/tmp/wg43-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `LivingTreeWalls` (`/tmp/wg44-a.trtl`).
const REFERENCE_HASH: u64 = 0x13a3_016d_c4e4_5615;

#[test]
fn living_tree_walls_pass_matches_recorded_world() {
	let path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg44-a.trtl".to_owned(),
	};
	if !std::path::Path::new(&path).exists() {
		return;
	}
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a LivingTreeWalls snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg43-a.trtl".to_owned());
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

	// Terrain supplies `Main.worldSurface`, which the pass reads; the recorded
	// base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::living_tree_walls::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != REFERENCE_HASH {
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
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
