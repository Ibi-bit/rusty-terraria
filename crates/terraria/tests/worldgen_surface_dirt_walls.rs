//! Recorded `SurfaceDirtWallsToGrassWalls` (pass 79) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg79-v2-a.trtl` and
//! compares every v2 tile field with the post-pass snapshot
//! `/tmp/wg80-v2-a.trtl` (`982e50ce17d25fd5`), reporting the first difference.
//!
//! `WorldGenerator.RunPass` reseeds `Main.rand` from the world seed before
//! every pass; `/tmp/wg79-a.rng` is the previous pass's tail, so the pass RNG
//! starts from `UnifiedRandom::new(seed)`, like the other pass replays.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE` override the snapshot paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass (`/tmp/wg80-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x982e_50ce_17d2_5fd5;

#[test]
fn surface_dirt_walls_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg80-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg79-v2-a.trtl".to_owned());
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
	worldgen::surface_dirt_walls::apply_pass(&mut world, &mut rng);

	for x in 0..reference.width {
		for y in 0..reference.height {
			let got = world.tiles.get(x, y).unwrap();
			let want = reference.get(x, y).unwrap();
			if got != want {
				panic!("tile body differs at ({x}, {y}): got {got:?}, expected {want:?}");
			}
			if version == 2 {
				if world.tiles.slope(x, y) != reference.slope(x, y) {
					panic!(
						"slope differs at ({x}, {y}): got {}, expected {}",
						world.tiles.slope(x, y),
						reference.slope(x, y)
					);
				}
				if world.tiles.frame_x(x, y) != reference.frame_x(x, y) {
					panic!(
						"frameX differs at ({x}, {y}): got {}, expected {}",
						world.tiles.frame_x(x, y),
						reference.frame_x(x, y)
					);
				}
				if world.tiles.frame_y(x, y) != reference.frame_y(x, y) {
					panic!(
						"frameY differs at ({x}, {y}): got {}, expected {}",
						world.tiles.frame_y(x, y),
						reference.frame_y(x, y)
					);
				}
				if world.tiles.half_brick(x, y) != reference.half_brick(x, y) {
					panic!("halfBrick differs at ({x}, {y})");
				}
				if world.tiles.in_active(x, y) != reference.in_active(x, y) {
					panic!("inActive differs at ({x}, {y})");
				}
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
