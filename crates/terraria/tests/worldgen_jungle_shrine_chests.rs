//! Recorded `ChestsInJungleShrines` (pass 61) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg61-v2-a.trtl` and
//! compares with the post-pass snapshot `/tmp/wg62-v2-a.trtl`
//! (`c0b2552776a02448`). The `JungleShrines` pass is replayed on its own
//! recorded base `/tmp/wg48-v2-a.trtl` to reconstruct `GenVars.JChestX/Y`.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE` override the snapshots.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the pass (`/tmp/wg62-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xc0b2_5527_76a0_2448;

fn assert_tile_matches(
	got: &TileGrid,
	want: &TileGrid,
	x: i32,
	y: i32,
	version: u16,
) {
	let got_tile = got.get(x, y).unwrap();
	let want_tile = want.get(x, y).unwrap();
	if got_tile.active != want_tile.active {
		panic!(
			"active differs at ({x}, {y}): got {}, expected {}",
			got_tile.active, want_tile.active
		);
	}
	if got_tile.tile_type != want_tile.tile_type {
		panic!(
			"type differs at ({x}, {y}): got {}, expected {}",
			got_tile.tile_type, want_tile.tile_type
		);
	}
	if got_tile.wall != want_tile.wall {
		panic!(
			"wall differs at ({x}, {y}): got {}, expected {}",
			got_tile.wall, want_tile.wall
		);
	}
	if got_tile.liquid != want_tile.liquid {
		panic!(
			"liquid differs at ({x}, {y}): got {}, expected {}",
			got_tile.liquid, want_tile.liquid
		);
	}
	if got_tile.liquid_type != want_tile.liquid_type {
		panic!(
			"liquidType differs at ({x}, {y}): got {}, expected {}",
			got_tile.liquid_type, want_tile.liquid_type
		);
	}
	if version == 2 {
		if got.slope(x, y) != want.slope(x, y) {
			panic!(
				"slope differs at ({x}, {y}): got {}, expected {}",
				got.slope(x, y),
				want.slope(x, y)
			);
		}
		if got.frame_x(x, y) != want.frame_x(x, y) {
			panic!(
				"frameX differs at ({x}, {y}): got {}, expected {}",
				got.frame_x(x, y),
				want.frame_x(x, y)
			);
		}
		if got.frame_y(x, y) != want.frame_y(x, y) {
			panic!(
				"frameY differs at ({x}, {y}): got {}, expected {}",
				got.frame_y(x, y),
				want.frame_y(x, y)
			);
		}
		if got.half_brick(x, y) != want.half_brick(x, y) {
			panic!(
				"halfBrick differs at ({x}, {y}): got {}, expected {}",
				got.half_brick(x, y),
				want.half_brick(x, y)
			);
		}
		if got.in_active(x, y) != want.in_active(x, y) {
			panic!(
				"inActive differs at ({x}, {y}): got {}, expected {}",
				got.in_active(x, y),
				want.in_active(x, y)
			);
		}
	}
}

#[test]
fn jungle_shrine_chests_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg62-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg61-v2-a.trtl".to_owned());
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

	// `JungleShrines` is the only writer of `GenVars.JChestX/Y`. Its own
	// recorded base is used because the pass-only tile snapshots do not carry
	// those anchors.
	let shrine_base = TileGrid::from_trtl(
		&std::fs::read(
			std::env::var("ORACLE_WORLDGEN_SHRINES_BASE")
				.unwrap_or_else(|_| "/tmp/wg48-v2-a.trtl".to_owned()),
		)
		.expect("read shrine base snapshot"),
	)
	.expect("parse shrine base snapshot");
	let mut shrine_world = worldgen::generate_terrain(seed, shrine_base.width, shrine_base.height);
	shrine_world.tiles = shrine_base;
	let mut shrine_rng = UnifiedRandom::new(seed);
	worldgen::jungle_shrines::apply_pass(&mut shrine_world, &mut shrine_rng);
	let num_chests = shrine_world.gen.num_jungle_chests;
	let chest_x = shrine_world.gen.jungle_chest_x.clone();
	let chest_y = shrine_world.gen.jungle_chest_y.clone();

	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	world.gen.num_jungle_chests = num_chests;
	world.gen.jungle_chest_x = chest_x;
	world.gen.jungle_chest_y = chest_y;
	// `Main.tileSolid[484]` is false by this point in generation.
	world.solid_484 = false;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::jungle_shrine_chests::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != REFERENCE_HASH {
		for x in 0..reference.width {
			for y in 0..reference.height {
				assert_tile_matches(&world.tiles, &reference, x, y, version);
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
