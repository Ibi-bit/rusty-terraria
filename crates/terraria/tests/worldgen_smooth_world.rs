//! Recorded `SmoothWorld` comparison.
//!
//! Replays only `SmoothWorld` on the pre-pass snapshot `/tmp/wg53-v2-a.trtl`
//! and compares with the post-pass snapshot `/tmp/wg54-v2-a.trtl`
//! (`31c2cfbead53fc09`). The passes before this one are not on this branch, so
//! the tile grid comes entirely from the recording.
//!
//! Set `ORACLE_WORLDGEN` to override the reference snapshot;
//! `ORACLE_WORLDGEN_BASE` overrides the base, defaulting to `/tmp/wg53-v2-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `SmoothWorld` (`/tmp/wg54-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x31c2_cfbe_ad53_fc09;

#[test]
fn smooth_world_pass_matches_recorded_world() {
	let path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg54-v2-a.trtl".to_owned(),
	};
	if !std::path::Path::new(&path).exists() {
		return;
	}
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a SmoothWorld snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg53-v2-a.trtl".to_owned());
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

	// Terrain supplies the `Main.worldSurface` values; the recorded base
	// supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::smooth_world::apply_pass(&mut world, &mut rng);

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
