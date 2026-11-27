//! Recorded `Hellforges` (pass 72) comparison.
//!
//! Replays only `Hellforges` on the pre-pass snapshot `/tmp/wg72-v2-a.trtl`
//! (`a457f6f6880ca8cd`) and compares every v2 tile field with the post-pass
//! snapshot `/tmp/wg73-v2-a.trtl` (`cc8f3bafac42fd1f`). Earlier passes are not
//! part of this replay, so the tile grid comes from the recording.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot and `ORACLE_WORLDGEN_BASE` to
//! the base; both default to the paths above.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `Hellforges` (`/tmp/wg73-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xcc8f_3baf_ac42_fd1f;

#[test]
fn hellforges_pass_matches_recorded_world() {
	let reference_path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg73-v2-a.trtl".to_owned(),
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
		"ORACLE_WORLDGEN is not a Hellforges snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg72-v2-a.trtl".to_owned());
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

	let mut world = worldgen::World::new(base.width, base.height, seed);
	world.tiles = base;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::hellforges::apply_pass(&mut world, &mut rng);

	for x in 0..reference.width {
		for y in 0..reference.height {
			let got = world.tiles.get(x, y).unwrap();
			let want = reference.get(x, y).unwrap();
			if got != want
				|| world.tiles.slope(x, y) != reference.slope(x, y)
				|| world.tiles.frame_x(x, y) != reference.frame_x(x, y)
				|| world.tiles.frame_y(x, y) != reference.frame_y(x, y)
				|| world.tiles.half_brick(x, y) != reference.half_brick(x, y)
				|| world.tiles.in_active(x, y) != reference.in_active(x, y)
			{
				panic!(
					"first differing tile at ({x}, {y}): got {got:?} slope {} frameX {} frameY {} halfBrick {} inActive {}, expected {want:?} slope {} frameX {} frameY {} halfBrick {} inActive {}",
					world.tiles.slope(x, y),
					world.tiles.frame_x(x, y),
					world.tiles.frame_y(x, y),
					world.tiles.half_brick(x, y),
					world.tiles.in_active(x, y),
					reference.slope(x, y),
					reference.frame_x(x, y),
					reference.frame_y(x, y),
					reference.half_brick(x, y),
					reference.in_active(x, y),
				);
			}
		}
	}
	if reference_version != 2 {
		panic!("reference snapshot is not v2: {reference_version}");
	}
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
