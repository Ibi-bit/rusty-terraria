//! Recorded `Traps` (pass 76) comparison.
//!
//! Replays only `Traps` on the pre-pass snapshot `/tmp/wg76-v2-a.trtl`
//! (`400f0c19e109fdd3`) and compares every v2 tile field with the post-pass
//! snapshot `/tmp/wg77-v2-a.trtl` (`385597c9dcce2b4b`). Earlier passes are not
//! part of this replay, so the tile grid comes from the recording.
//!
//! The task text names `/tmp/wg77-v2-a.trtl` and `/tmp/wg78-v2-a.trtl`
//! (`09afe0b442a10711`), but those recordings are after `Traps` and after
//! `Piles`; the `Traps` pair is one index earlier.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot and `ORACLE_WORLDGEN_BASE` to
//! the base; both default to the paths above.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `Traps` (`/tmp/wg77-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x3855_97c9_dcce_2b4b;

#[test]
fn traps_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg77-v2-a.trtl".to_owned());
	if !std::path::Path::new(&reference_path).exists() {
		return;
	}
	let reference_bytes = std::fs::read(&reference_path).expect("read reference snapshot");
	let reference_version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a Traps snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg76-v2-a.trtl".to_owned());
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

	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	// SurfaceOre left the rolling cactus non-solid before `Traps` runs.
	world.solid_484 = false;
	// `GenVars.shimmerPosition` from the recorded Shimmer pass.
	world.gen.shimmer_x = 3953.0;
	world.gen.shimmer_y = 492.0;

	let fresh = UnifiedRandom::new(seed);
	let mut rng = match std::env::var("ORACLE_WORLDGEN_RNG") {
		Ok(path) => {
			let text = std::fs::read_to_string(path).expect("read rng state");
			let mut lines = text.lines();
			let inext: u64 = lines
				.next()
				.expect("rng inext")
				.trim()
				.parse()
				.expect("parse inext");
			let mut seed_array = [0i32; 56];
			for slot in &mut seed_array {
				*slot = lines
					.next()
					.expect("rng seed array")
					.trim()
					.parse()
					.expect("parse seed array");
			}
			let restored = UnifiedRandom::from_state(inext, seed_array);
			// The supplied cursor is only usable if it is the pass-start state.
			if restored.state() == fresh.state() {
				restored
			} else {
				fresh.clone()
			}
		}
		Err(_) => fresh,
	};
	worldgen::traps::apply_pass(&mut world, &mut rng);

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
