//! Recorded UnderwaterChests comparison.
//!
//! Replays only the `UnderwaterChests` pass on the recorded base world. The
//! pass reads `GenVars.oceanCaveTreasure`, which the earlier `OceanCaves` pass
//! wrote; that state is recovered by replaying OceanCaves on the recorded
//! pre-OceanCaves snapshot.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot, `ORACLE_WORLDGEN_BASE` to the
//! pre-pass base, and `ORACLE_WORLDGEN_OCEAN_BASE` to the pre-OceanCaves
//! snapshot. The defaults are the task snapshots under `/tmp`.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

const REFERENCE_SEED: i32 = 1_144_809_147;
const WATER_CHESTS_HASH: u64 = 0x652f_468b_8fd9_8a02;

fn read_grid(path: &str) -> Option<TileGrid> {
	let bytes = std::fs::read(path).ok()?;
	Some(TileGrid::from_trtl(&bytes).expect("parse TRTL"))
}

#[test]
fn underwater_chests_pass_matches_recorded_world() {
	let target_path =
		std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg63-clean-a.trtl".to_owned());
	let base_path = std::env::var("ORACLE_WORLDGEN_BASE")
		.unwrap_or_else(|_| "/tmp/wg62-v2-a.trtl".to_owned());
	let ocean_base_path = std::env::var("ORACLE_WORLDGEN_OCEAN_BASE")
		.unwrap_or_else(|_| "/tmp/wg37-a.trtl".to_owned());

	let (Some(reference), Some(base), Some(ocean_base)) = (
		read_grid(&target_path),
		read_grid(&base_path),
		read_grid(&ocean_base_path),
	) else {
		return;
	};
	assert_eq!(
		reference.tile_hash(),
		WATER_CHESTS_HASH,
		"target snapshot is not the UnderwaterChests world"
	);
	assert_eq!((base.width, base.height), (reference.width, reference.height));

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	// Recover `GenVars.oceanCaveTreasure` from the pre-OceanCaves world.
	let mut ocean = worldgen::generate_terrain(seed, base.width, base.height);
	ocean.tiles = ocean_base;
	ocean.solid_484 = false;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::ocean_caves::apply_pass(&mut ocean, &mut rng);

	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;
	world.gen.num_ocean_cave_treasure = ocean.gen.num_ocean_cave_treasure;
	world.gen.ocean_cave_treasure = ocean.gen.ocean_cave_treasure;
	let mut rng = UnifiedRandom::new(seed);
	worldgen::water_chests::apply_pass(&mut world, &mut rng);

	for x in 0..reference.width {
		for y in 0..reference.height {
			let got = world.tiles.get(x, y).unwrap();
			let want = reference.get(x, y).unwrap();
			if got != want {
				panic!(
					"first difference at ({x}, {y}): got type {} active {} wall {} liquid {} liquidType {}, expected type {} active {} wall {} liquid {} liquidType {}",
					got.tile_type,
					got.active,
					got.wall,
					got.liquid,
					got.liquid_type,
					want.tile_type,
					want.active,
					want.wall,
					want.liquid,
					want.liquid_type
				);
			}
			let got_slope = world.tiles.slope(x, y);
			let want_slope = reference.slope(x, y);
			if got_slope != want_slope {
				panic!("first slope difference at ({x}, {y}): got {got_slope}, expected {want_slope}");
			}
			let got_frame = (world.tiles.frame_x(x, y), world.tiles.frame_y(x, y));
			let want_frame = (reference.frame_x(x, y), reference.frame_y(x, y));
			if got_frame != want_frame {
				panic!(
					"first frame difference at ({x}, {y}): got {got_frame:?}, expected {want_frame:?}"
				);
			}
			if world.tiles.half_brick(x, y) != reference.half_brick(x, y) {
				panic!("first halfBrick difference at ({x}, {y})");
			}
			if world.tiles.in_active(x, y) != reference.in_active(x, y) {
				panic!("first inActive difference at ({x}, {y})");
			}
		}
	}
	assert_eq!(world.tiles.tile_hash(), WATER_CHESTS_HASH);
}
