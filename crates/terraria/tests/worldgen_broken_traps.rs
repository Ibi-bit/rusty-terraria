//! Recorded `BrokenTrapCleanup` (pass 104) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg104-v2-a.trtl` with
//! the `genRand` state from `/tmp/wg104-a.rng`, and compares every v2 tile
//! field with the post-pass snapshot `/tmp/wg105-v2-a.trtl` (`0ce4e72425ea2a78`).
//!
//! TRTL v2 does not store wire or actuator bits. The pass needs them to walk
//! wire components, so the replay reads `/tmp/wg104-wire.bin`, a `WIRE` sidecar
//! recorded at the same worldgen stop point. The test returns early when any
//! fixture is absent, matching the other recorded worldgen tests.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE`/`ORACLE_WORLDGEN_RNG`/
//! `ORACLE_WORLDGEN_WIRE` override the fixture paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass (`/tmp/wg105-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x0ce4_e724_25ea_2a78;

fn read_rng(path: &str) -> Option<UnifiedRandom> {
	let text = std::fs::read_to_string(path).ok()?;
	let mut lines = text.lines();
	let inext = lines.next()?.parse().ok()?;
	let mut seed_array = [0i32; 56];
	for slot in &mut seed_array {
		*slot = lines.next()?.parse().ok()?;
	}
	Some(UnifiedRandom::from_state(inext, seed_array))
}

fn read_grid(path: &str) -> Option<TileGrid> {
	let bytes = std::fs::read(path).ok()?;
	Some(TileGrid::from_trtl(&bytes).expect("parse TRTL"))
}

#[test]
fn broken_trap_cleanup_pass_matches_recorded_world() {
	let reference_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg105-v2-a.trtl".to_owned());
	let base_path =
		std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg104-v2-a.trtl".to_owned());
	let rng_path =
		std::env::var("ORACLE_WORLDGEN_RNG").unwrap_or_else(|_| "/tmp/wg104-a.rng".to_owned());
	let wire_path = std::env::var("ORACLE_WORLDGEN_WIRE")
		.unwrap_or_else(|_| "/tmp/wg104-wire.bin".to_owned());

	let (Some(reference), Some(base), Some(mut rng)) = (
		read_grid(&reference_path),
		read_grid(&base_path),
		read_rng(&rng_path),
	) else {
		return;
	};
	let Ok(wire_bytes) = std::fs::read(&wire_path) else {
		return;
	};
	let wires = worldgen::broken_traps::WireGrid::from_dump(&wire_bytes)
		.expect("parse WIRE sidecar");
	assert_eq!(reference.tile_hash(), REFERENCE_HASH);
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
	world.wires = Some(wires);
	worldgen::broken_traps::apply_pass(&mut world, &mut rng);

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
					"tile differs at ({x}, {y}): got {got:?} slope {} frameX {} frameY {} halfBrick {} inActive {}, expected {want:?} slope {} frameX {} frameY {} halfBrick {} inActive {}",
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
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
