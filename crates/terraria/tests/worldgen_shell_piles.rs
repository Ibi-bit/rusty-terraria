//! Recorded ShellPiles comparison.
//!
//! `/tmp/wg52-v2-a.trtl` stops after pass 51 (`Oasis`) and
//! `/tmp/wg53-v2-a.trtl` after pass 52 (`Shell Piles`). The shell start
//! positions are `GenVars` values written by the `Beaches` pass, which the
//! tile snapshot does not carry; they are replayed here from the recorded
//! seed.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot and `ORACLE_WORLDGEN_BASE` to
//! the base; both default to the paths above.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the Shell Piles pass (`/tmp/wg53-v2-a.trtl`).
const SHELL_PILES_HASH: u64 = 0xb3f9_3848_3088_8598;
/// `GenVars.shellStart*` after the Beaches pass for this seed.
const SHELL_START_LEFT: (i32, i32) = (227, 228);
const SHELL_START_RIGHT: (i32, i32) = (3_926, 250);

#[test]
fn shell_piles_pass_matches_recorded_world() {
	let base_path = std::env::var("ORACLE_WORLDGEN_BASE")
		.unwrap_or_else(|_| "/tmp/wg52-v2-a.trtl".to_owned());
	let Ok(base_bytes) = std::fs::read(&base_path) else {
		return;
	};
	let base = TileGrid::from_trtl(&base_bytes).expect("parse base snapshot");

	let reference_path = std::env::var("ORACLE_WORLDGEN")
		.unwrap_or_else(|_| "/tmp/wg53-v2-a.trtl".to_owned());
	let Ok(reference_bytes) = std::fs::read(&reference_path) else {
		return;
	};
	let reference =
		TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
	assert_eq!(reference.tile_hash(), SHELL_PILES_HASH);

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	world.gen.shell_start_x_left = SHELL_START_LEFT.0;
	world.gen.shell_start_y_left = SHELL_START_LEFT.1;
	world.gen.shell_start_x_right = SHELL_START_RIGHT.0;
	world.gen.shell_start_y_right = SHELL_START_RIGHT.1;

	let mut rng = UnifiedRandom::new(seed);
	worldgen::shell_piles::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != SHELL_PILES_HASH {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got != want {
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), SHELL_PILES_HASH);
}
