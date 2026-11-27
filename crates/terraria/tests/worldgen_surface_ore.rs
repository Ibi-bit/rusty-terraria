//! Recorded `SurfaceOreAndStone` comparison.
//!
//! Replays only `SurfaceOreAndStone` on the pre-pass snapshot
//! `/tmp/wg74-v2-a.trtl` (`0x11db5c7ab543731`) and compares every v2 tile field
//! with the post-pass snapshot `/tmp/wg75-v2-a.trtl` (`75a2a0128fcd329d`).
//!
//! The prompt names `/tmp/wg75-v2-a.trtl` as the base and
//! `/tmp/wg76-v2-a.trtl` (`400f0c19e109fdd3`) as the target, but that pair
//! brackets `FallenLogsAndWaterFeatures`: wg75 already contains this pass's
//! 186/185 piles and wg76 is a pot placement. The snapshot pair above is the
//! one that actually brackets `SurfaceOreAndStone`.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE` override the snapshot paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::{Tile, TileGrid};
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `SurfaceOreAndStone` (`/tmp/wg75-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x75a2_a012_8fcd_329d;

fn assert_same_tile(got: &Tile, want: &Tile, x: i32, y: i32) {
	assert_eq!(got.tile_type, want.tile_type, "type differs at ({x}, {y})");
	assert_eq!(got.wall, want.wall, "wall differs at ({x}, {y})");
	assert_eq!(got.liquid, want.liquid, "liquid differs at ({x}, {y})");
	assert_eq!(got.active, want.active, "active differs at ({x}, {y})");
	assert_eq!(
		got.liquid_type, want.liquid_type,
		"liquidType differs at ({x}, {y})"
	);
}

#[test]
fn surface_ore_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg75-v2-a.trtl".to_owned());
	if !std::path::Path::new(&reference_path).exists() {
		return;
	}
	let reference = TileGrid::from_trtl(
		&std::fs::read(&reference_path).expect("read reference snapshot"),
	)
	.expect("parse reference snapshot");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not a SurfaceOreAndStone snapshot"
	);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg74-v2-a.trtl".to_owned());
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

	// Terrain supplies `GenVars.worldSurfaceLow/worldSurface` and the ore tiers;
	// the recorded base supplies the tile grid. `Main.tileSolid[484]` was left
	// false by SettleLiquids before this pass.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	world.solid_484 = false;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::surface_ore::apply_pass(&mut world, &mut rng);

	for x in 0..reference.width {
		for y in 0..reference.height {
			let got = world.tiles.get(x, y).unwrap();
			let want = reference.get(x, y).unwrap();
			assert_same_tile(got, want, x, y);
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
				world.tiles.slope(x, y),
				reference.slope(x, y),
				"slope differs at ({x}, {y})"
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
