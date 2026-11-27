//! Recorded `MossAndMossCaves` (pass 65) comparison.
//!
//! Replays only `MossAndMossCaves` on the pre-pass snapshot
//! `/tmp/wg65-v2-a.trtl` and compares every v2 tile field with the post-pass
//! snapshot `/tmp/wg66-v2-a.trtl` (`d9eecc4d4fe469fe`). The passes before this
//! one are not part of this replay, so the tile grid comes from the recording
//! and `GenVars` is recovered from the seed.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot and `ORACLE_WORLDGEN_BASE` to
//! the base; both default to the paths above.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `MossAndMossCaves` (`/tmp/wg66-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xd9ee_cc4d_4fe4_69fe;

#[test]
fn moss_caves_pass_matches_recorded_world() {
	let reference_path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg66-v2-a.trtl".to_owned(),
	};
	if !std::path::Path::new(&reference_path).exists() {
		return;
	}
	let reference_bytes = std::fs::read(&reference_path).expect("read reference snapshot");
	let reference_version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a MossAndMossCaves snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg65-v2-a.trtl".to_owned());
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

	// Terrain supplies `Main.worldSurface`, `rockLayer`, `waterLine` and
	// `lavaLine`; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;

	// `GenVars.shimmerPosition` comes from the Shimmer pass, which is not part
	// of this replay. Re-run it on a copy to recover the recorded position.
	let mut shimmer_probe =
		worldgen::generate_terrain(seed, world.tiles.width, world.tiles.height);
	shimmer_probe.tiles = world.tiles.clone();
	let mut shimmer_rng = UnifiedRandom::new(seed);
	worldgen::shimmer::apply_pass(&mut shimmer_probe, &mut shimmer_rng);
	world.gen.shimmer_x = shimmer_probe.gen.shimmer_x;
	world.gen.shimmer_y = shimmer_probe.gen.shimmer_y;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::moss_caves::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != REFERENCE_HASH || reference_version == 2 {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got != want {
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
				assert_eq!(
					world.tiles.slope(x, y),
					reference.slope(x, y),
					"slope differs at ({x}, {y})"
				);
				assert_eq!(
					world.tiles.frame_x(x, y),
					reference.frame_x(x, y),
					"frameX differs at ({x}, {y})"
				);
				assert_eq!(
					world.tiles.frame_y(x, y),
					reference.frame_y(x, y),
					"frameY differs at ({x}, {y})"
				);
				assert_eq!(
					world.tiles.half_brick(x, y),
					reference.half_brick(x, y),
					"halfBrick differs at ({x}, {y})"
				);
				assert_eq!(
					world.tiles.in_active(x, y),
					reference.in_active(x, y),
					"inActive differs at ({x}, {y})"
				);
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
