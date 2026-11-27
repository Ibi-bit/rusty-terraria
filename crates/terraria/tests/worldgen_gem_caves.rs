//! Recorded `GemCaves` (pass 64) comparison.
//!
//! Replays only `GemCaves` on the pre-pass snapshot `/tmp/wg64-v2-a.trtl` and
//! compares every tile field with the post-pass snapshot `/tmp/wg65-v2-a.trtl`
//! (`781318170d807c26`). The passes before this one are not part of this
//! replay, so the tile grid comes from the recording and the terrain-derived
//! layer values are recovered from the seed.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot and `ORACLE_WORLDGEN_BASE` to
//! the base; both default to the paths above.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `GemCaves` (`/tmp/wg65-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x7813_1817_0d80_7c26;

#[test]
fn gem_caves_pass_matches_recorded_world() {
	let reference_path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg65-v2-a.trtl".to_owned(),
	};
	if !std::path::Path::new(&reference_path).exists() {
		return;
	}
	let reference_bytes = std::fs::read(&reference_path).expect("read reference snapshot");
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a GemCaves snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg64-v2-a.trtl".to_owned());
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

	// Terrain supplies `Main.rockLayer`; the recorded base supplies the tile
	// grid and `Main.tileSolid[484]` is false by this pass.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	world.solid_484 = false;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::gem_caves::apply_pass(&mut world, &mut rng);

	for x in 0..reference.width {
		for y in 0..reference.height {
			let got = world.tiles.get(x, y).unwrap();
			let want = reference.get(x, y).unwrap();
			// `Tile` equality covers active, type, wall, liquid and liquid
			// type, which are every v2 record field stored on the tile.
			if got != want {
				panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
			}
			if world.tiles.slope(x, y) != reference.slope(x, y) {
				panic!(
					"first differing tile at ({x}, {y}): slope got {}, expected {}",
					world.tiles.slope(x, y),
					reference.slope(x, y)
				);
			}
			if world.tiles.frame_x(x, y) != reference.frame_x(x, y) {
				panic!(
					"first differing tile at ({x}, {y}): frameX got {}, expected {}",
					world.tiles.frame_x(x, y),
					reference.frame_x(x, y)
				);
			}
			if world.tiles.frame_y(x, y) != reference.frame_y(x, y) {
				panic!(
					"first differing tile at ({x}, {y}): frameY got {}, expected {}",
					world.tiles.frame_y(x, y),
					reference.frame_y(x, y)
				);
			}
			if world.tiles.half_brick(x, y) != reference.half_brick(x, y) {
				panic!(
					"first differing tile at ({x}, {y}): halfBrick got {}, expected {}",
					world.tiles.half_brick(x, y),
					reference.half_brick(x, y)
				);
			}
			if world.tiles.in_active(x, y) != reference.in_active(x, y) {
				panic!(
					"first differing tile at ({x}, {y}): inActive got {}, expected {}",
					world.tiles.in_active(x, y),
					reference.in_active(x, y)
				);
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
