//! Recorded `Piles` (pass 77) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg77-v2-a.trtl` and
//! compares with the post-pass snapshot `/tmp/wg78-v2-a.trtl`
//! (`09afe0b442a10711`). Every tile field carried by TRTL v2 is compared, and
//! the first difference is reported.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE` override the snapshots.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `Piles` (`/tmp/wg78-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x09af_e0b4_42a1_0711;

#[test]
fn piles_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg78-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg77-v2-a.trtl".to_owned());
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

	// Terrain supplies `Main.worldSurface`/`Main.rockLayer`, which the pass
	// reads; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	world.solid_484 = false;
	let mut rng = if let Ok(path) = std::env::var("ORACLE_WORLDGEN_RNG") {
		let text = std::fs::read_to_string(path).expect("read RNG state");
		let mut lines = text.lines();
		let inext = lines.next().expect("inext").parse().expect("inext u64");
		let mut seed_array = [0i32; 56];
		for slot in &mut seed_array {
			*slot = lines.next().expect("seed").parse().expect("seed i32");
		}
		let mut rng = UnifiedRandom::from_state(inext, seed_array);
		// `WorldGenerator.RunPass` reseeds `Main.rand` from the world seed
		// before every pass; the dump is the previous pass's tail.
		rng.set_seed(seed);
		rng
	} else {
		UnifiedRandom::new(seed)
	};
	worldgen::piles::apply_pass(&mut world, &mut rng);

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
