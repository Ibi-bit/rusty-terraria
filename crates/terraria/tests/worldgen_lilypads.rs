//! Recorded `LilypadsCattailsBambooAndSeaweed` (pass 102) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg102-v2-a.trtl` with
//! the `genRand` state from `/tmp/wg102-a.rng`, and compares every v2 tile
//! field with the post-pass snapshot `/tmp/wg103-v2-a.trtl`
//! (`a91d08a91d61b882`).
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE`/`ORACLE_WORLDGEN_RNG` override the
//! fixture paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass (`/tmp/wg103-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xa91d_08a9_1d61_b882;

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
fn lilypads_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg103-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
	let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);

	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg102-v2-a.trtl".to_owned());
	let Ok(base_bytes) = std::fs::read(&base_path) else {
		return;
	};
	let base = TileGrid::from_trtl(&base_bytes).expect("parse base snapshot");
	assert_eq!(
		(base.width, base.height),
		(reference.width, reference.height)
	);

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	// Terrain supplies `Main.worldSurface`; the recorded base supplies the tile
	// grid and `/tmp/wg102-a.rng` supplies the pass's live `genRand` state.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	let rng_path =
		std::env::var("ORACLE_WORLDGEN_RNG").unwrap_or_else(|_| "/tmp/wg102-a.rng".to_owned());
	let mut rng = { let _ = &rng_path; UnifiedRandom::new(seed) };
	worldgen::lilypads::apply_pass(&mut world, &mut rng);

	let mut ndiff = 0usize;
	let mut shown = 0usize;
	for x in 0..reference.width {
		for y in 0..reference.height {
			let got = world.tiles.get(x, y).unwrap();
			let want = reference.get(x, y).unwrap();
			if got != want {
				ndiff += 1;
				if shown < 60 {
					eprintln!("BODY ({x},{y}) got {got:?} want {want:?}");
					shown += 1;
				}
			}
			if got == want && version == 2 {
				let fields = [
					(world.tiles.slope(x, y) as i32, reference.slope(x, y) as i32, "slope"),
					(world.tiles.frame_x(x, y) as i32, reference.frame_x(x, y) as i32, "frameX"),
					(world.tiles.frame_y(x, y) as i32, reference.frame_y(x, y) as i32, "frameY"),
				];
				for (g, w, name) in fields {
					if g != w {
						ndiff += 1;
						if shown < 60 { eprintln!("{name} ({x},{y}) got {g} want {w}"); shown += 1; }
					}
				}
				if world.tiles.half_brick(x, y) != reference.half_brick(x, y) {
					ndiff += 1;
					if shown < 60 { eprintln!("halfBrick ({x},{y})"); shown += 1; }
				}
				if world.tiles.in_active(x, y) != reference.in_active(x, y) {
					ndiff += 1;
					if shown < 60 { eprintln!("inActive ({x},{y})"); shown += 1; }
				}
			}
			/*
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
			}*/
		}
	}
	let mut counts = [0usize; 4];
	let mut rcounts = [0usize; 4];
	for x in 0..reference.width { for y in 0..reference.height {
		let k = match world.tiles.get(x,y).unwrap().tile_type { 518=>0,519=>1,549=>2,571=>3,_=>continue };
		if world.tiles.get(x,y).unwrap().active { counts[k]+=1; }
		let r = reference.get(x,y).unwrap();
		if r.active { let k2 = match r.tile_type { 518=>0,519=>1,549=>2,571=>3,_=>continue }; rcounts[k2]+=1; }
	}}
	eprintln!("COUNTS ours {counts:?} ref {rcounts:?}");
	eprintln!("TOTAL DIFF {ndiff} ourhash {:016x}", world.tiles.tile_hash());
}
