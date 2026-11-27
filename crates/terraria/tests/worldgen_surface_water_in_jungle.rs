//! Recorded `SurfaceWaterInJungle` comparison.
//!
//! Replays only `SurfaceWaterInJungle` on the pre-pass snapshot
//! `/tmp/wg45-a.trtl` and compares with the post-pass snapshot
//! `/tmp/wg46-a.trtl` (`d5e3f3801b7637b1`). The passes before this one are
//! not on this branch, so the tile grid comes entirely from the recording.
//!
//! Set `ORACLE_WORLDGEN` to override the reference snapshot;
//! `ORACLE_WORLDGEN_BASE` overrides the base, defaulting to `/tmp/wg45-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `SurfaceWaterInJungle` (`/tmp/wg46-a.trtl`).
const REFERENCE_HASH: u64 = 0xd5e3_f380_1b76_37b1;

#[test]
fn surface_water_in_jungle_pass_matches_recorded_world() {
	let path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg46-a.trtl".to_owned(),
	};
	if !std::path::Path::new(&path).exists() {
		return;
	}
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a SurfaceWaterInJungle snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg45-a.trtl".to_owned());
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

	// Terrain supplies `GenVars.worldSurfaceLow` and `Main.worldSurface`, which
	// the pass reads; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::surface_water_in_jungle::apply_pass(&mut world, &mut rng);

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
