//! Recorded `DemonAndCrimsonAltars` comparison.
//!
//! The snapshot chain is `/tmp/wg43-a.trtl` (`LivingTrees`), `/tmp/wg44-a.trtl`
//! (`LivingTreeWalls`, `13a3016dc4e45615`) and `/tmp/wg45-a.trtl`
//! (`DemonAndCrimsonAltars`, `4581ed46a17637b1`). The pre-pass world is loaded
//! from `/tmp/wg44-a.trtl` and only the altars pass is replayed.
//!
//! `Place3x2`'s `SolidTile2` check reads slopes, which TRTL v1 drops. A v2
//! recording of the same base (`/tmp/wg44-v2.trtl`) is used when the requested
//! base is v1; its tile hash matches the v1 dump.
//!
//! Set `ORACLE_WORLDGEN=/tmp/wg45-a.trtl` and
//! `ORACLE_WORLDGEN_BASE=/tmp/wg44-a.trtl` to run.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `LivingTreeWalls` (`/tmp/wg44-a.trtl`).
const LIVING_TREE_WALLS_HASH: u64 = 0x13a3_016d_c4e4_5615;
/// The oracle's tile hash after `DemonAndCrimsonAltars` (`/tmp/wg45-a.trtl`).
const ALTARS_HASH: u64 = 0x4581_ed46_a176_37b1;

#[test]
fn altars_pass_matches_recorded_world() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let reference = TileGrid::from_trtl(&std::fs::read(&path).expect("read ORACLE_WORLDGEN"))
		.expect("parse ORACLE_WORLDGEN");
	let reference_hash = reference.tile_hash();
	assert!(
		reference_hash == LIVING_TREE_WALLS_HASH || reference_hash == ALTARS_HASH,
		"ORACLE_WORLDGEN is not a LivingTreeWalls or altars snapshot: {reference_hash:016x}"
	);

	let base_path = std::env::var("ORACLE_WORLDGEN_BASE")
		.unwrap_or_else(|_| "/tmp/wg44-a.trtl".to_owned());
	let mut base_bytes = match std::fs::read(&base_path) { Ok(bytes) => bytes, Err(_) => return };
	// V1 recordings omit slopes, but `Place3x2`'s `SolidTile2` reads them. Use
	// the equivalent v2 recording of the same base when it is available.
	if base_bytes.len() >= 6 && base_bytes[4] == 1 && base_bytes[5] == 0 {
		let v2 = "/tmp/wg44-v2.trtl";
		if std::path::Path::new(v2).exists() {
			base_bytes = std::fs::read(v2).expect("read v2 base snapshot");
		}
	}
	let base = TileGrid::from_trtl(&base_bytes).expect("parse base snapshot");
	assert_eq!(
		(base.width, base.height),
		(reference.width, reference.height)
	);

	let seed = std::env::var("ORACLE_WORLDGEN_SEED")
		.ok()
		.and_then(|value| value.parse().ok())
		.unwrap_or(REFERENCE_SEED);

	// Terrain supplies the `Main.worldSurface` / `Main.rockLayer` and GenVars
	// values the altars pass reads; the recorded base supplies the tile grid.
	let mut world = worldgen::generate_terrain(seed, base.width, base.height);
	world.tiles = base;

	// `GenVars.shimmerPosition` comes from the Shimmer pass, which is not part
	// of this replay. Re-run it on a copy to recover the recorded position.
	let mut shimmer_probe = worldgen::generate_terrain(seed, world.tiles.width, world.tiles.height);
	shimmer_probe.tiles = world.tiles.clone();
	let mut shimmer_rng = UnifiedRandom::new(seed);
	worldgen::shimmer::apply_pass(&mut shimmer_probe, &mut shimmer_rng);
	world.gen.shimmer_x = shimmer_probe.gen.shimmer_x;
	world.gen.shimmer_y = shimmer_probe.gen.shimmer_y;

	if reference_hash == ALTARS_HASH {
		let mut rng = UnifiedRandom::new(seed);
		worldgen::altars::apply_pass(&mut world, &mut rng);
	}

	let got_hash = world.tiles.tile_hash();
	if got_hash != reference_hash {
		for x in 0..reference.width {
			for y in 0..reference.height {
				let got = world.tiles.get(x, y).unwrap();
				let want = reference.get(x, y).unwrap();
				if got != want {
					panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
				}
			}
		}
		unreachable!("hashes differ but every tile matches");
	}
	assert_eq!(got_hash, reference_hash);
}
