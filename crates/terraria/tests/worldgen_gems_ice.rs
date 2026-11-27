//! Recorded `ExposedGemsInIceBiome` (pass 92) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg92-v2-a.trtl` with
//! the `genRand` state from `/tmp/wg92-a.rng`, and compares every v2 tile field
//! with the post-pass snapshot `/tmp/wg93-v2-a.trtl` (`f095a2b768ddd6c4`).
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE`/`ORACLE_WORLDGEN_RNG` override the
//! fixture paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass (`/tmp/wg93-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xf095_a2b7_68dd_d6c4;

fn read_rng(path: &str) -> UnifiedRandom {
	let text = std::fs::read_to_string(path).expect("read RNG state");
	let mut lines = text.lines();
	let inext = lines.next().expect("inext").parse().expect("inext u64");
	let mut seed_array = [0i32; 56];
	for slot in &mut seed_array {
		*slot = lines.next().expect("seed").parse().expect("seed i32");
	}
	UnifiedRandom::from_state(inext, seed_array)
}

#[test]
fn gems_ice_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg93-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg92-v2-a.trtl".to_owned());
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

	// Terrain and IceBiome supply `Main.worldSurface`/`Main.rockLayer` and the
	// `GenVars.snowMinX`/`snowMaxX` columns the pass reads; the recorded base
	// supplies the tile grid and `/tmp/wg92-a.rng` the live `genRand` state.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	let mut ice_rng = UnifiedRandom::new(seed);
	worldgen::ice_biome::apply_pass(&mut world, &mut ice_rng);
	world.tiles = base;
	world.solid_484 = false;
	let rng_path =
		std::env::var("ORACLE_WORLDGEN_RNG").unwrap_or_else(|_| "/tmp/wg92-a.rng".to_owned());
	let mut rng = read_rng(&rng_path);
	// `WorldGenerator.RunPass` reseeds `Main.rand` from the world seed before
	// every pass; the sidecar is the previous pass's tail.
	rng.set_seed(seed);
	worldgen::gems_ice::apply_pass(&mut world, &mut rng);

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
