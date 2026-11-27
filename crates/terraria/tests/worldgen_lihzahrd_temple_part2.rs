//! Recorded `LihzahrdTemplePart2` (pass 67) comparison.
//!
//! Replays only `LihzahrdTemplePart2` on the pre-pass snapshot
//! `/tmp/wg66-v2-a.trtl` and compares every v2 tile field with the post-pass
//! snapshot `/tmp/wg67-v2-a.trtl` (`0c91128bce6f5970`). `GenVars.t*` is
//! recovered by replaying the earlier `LihzahrdTemple` pass on
//! `/tmp/wg46-v2.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

const REFERENCE_SEED: i32 = 1_144_809_147;
const REFERENCE_HASH: u64 = 0x0c91_128b_ce6f_5970;

#[test]
fn lihzahrd_temple_part2_pass_matches_recorded_world() {
	let reference_path = match std::env::var("ORACLE_WORLDGEN") {
		Ok(path) => path,
		Err(_) => "/tmp/wg67-v2-a.trtl".to_owned(),
	};
	if !std::path::Path::new(&reference_path).exists() {
		return;
	}
	let reference_bytes = std::fs::read(&reference_path).expect("read reference snapshot");
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a LihzahrdTemplePart2 snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg66-v2-a.trtl".to_owned());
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

	// Recover `GenVars.t*` from the earlier LihzahrdTemple pass.
	let temple_base =
		std::env::var("ORACLE_WORLDGEN_TEMPLE").unwrap_or_else(|_| "/tmp/wg46-v2.trtl".to_owned());
	let temple_base = TileGrid::from_trtl(
		&std::fs::read(&temple_base).expect("read LihzahrdTemple base snapshot"),
	)
	.expect("parse LihzahrdTemple base snapshot");
	let mut temple = worldgen::generate_terrain(seed, temple_base.width, temple_base.height);
	temple.tiles = temple_base;
	let mut temple_rng = UnifiedRandom::new(seed);
	worldgen::lihzahrd_temple::apply_pass(&mut temple, &mut temple_rng);
	world.gen.t_left = temple.gen.t_left;
	world.gen.t_right = temple.gen.t_right;
	world.gen.t_top = temple.gen.t_top;
	world.gen.t_bottom = temple.gen.t_bottom;
	world.gen.t_rooms = temple.gen.t_rooms;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::lihzahrd_temple_part2::apply_pass(&mut world, &mut rng);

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
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
