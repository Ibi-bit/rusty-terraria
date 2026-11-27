//! Recorded MountainCaveOpenings comparison.
//!
//! The intervening passes between `Lakes` and `MountainCaveOpenings` are not
//! present on this branch, so the pre-pass world is loaded from the recorded
//! Dungeon snapshot and only MountainCaveOpenings is replayed. The mountain
//! cave positions it reads come from the ported `MountainCaves` pass, so the
//! chain is run only to fill `GenVars` before the recorded tiles are installed.
//!
//! Set `ORACLE_WORLDGEN=/tmp/wg34-a.trtl` to run. `ORACLE_WORLDGEN_BASE`
//! overrides the base, defaulting to `/tmp/wg33-a.trtl`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after the MountainCaveOpenings pass
/// (`/tmp/wg34-a.trtl`).
const REFERENCE_HASH: u64 = 0x54a1_dae8_fa7c_eb97;

#[test]
fn mountain_cave_openings_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	assert_eq!(
		reference.tile_hash(),
		REFERENCE_HASH,
		"ORACLE_WORLDGEN is not the MountainCaveOpenings snapshot"
	);

	let base_path = std::env::var("ORACLE_WORLDGEN_BASE")
		.unwrap_or_else(|_| "/tmp/wg33-a.trtl".to_owned());
	let base = TileGrid::from_trtl(&match std::fs::read(&base_path) { Ok(bytes) => bytes, Err(_) => return })
		.expect("parse base snapshot");
	assert_eq!((base.width, base.height), (reference.width, reference.height));

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	// Run through `MountainCaves` to get the same `mCaveX`/`mCaveY` and
	// `Main.rockLayer` the oracle had, then install the recorded pre-pass grid.
	let mut world = worldgen::
		generate_terrain_dunes_ocean_sand_sand_patches_tunnels_and_mountain_caves(
			seed,
			base.width,
			base.height,
		);
	world.tiles = base;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::mountain_cave_openings::apply_pass(&mut world, &mut rng);

	if world.tiles.tile_hash() != REFERENCE_HASH {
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
	assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
