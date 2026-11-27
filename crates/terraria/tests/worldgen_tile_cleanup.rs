//! Recorded `TileCleanup` (executed pass 100, the 101st pass) comparison.
//!
//! Replays only `TileCleanup` on `/tmp/wg100-v2-a.trtl` with the `genRand`
//! state from `/tmp/wg100-a.rng`, and compares every v2 tile field with
//! `/tmp/wg101-v2-a.trtl` (hash `a37c64744cb0d449`).
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE`/`ORACLE_WORLDGEN_RNG` override the
//! fixture paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass (`/tmp/wg101-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xa37c_6474_4cb0_d449;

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
fn tile_cleanup_pass_matches_recorded_world() {
    let reference_path =
        std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg101-v2-a.trtl".to_owned());
    let Ok(reference_bytes) = std::fs::read(&reference_path) else {
        return;
    };
    let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
    let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
    assert_eq!(reference.tile_hash(), REFERENCE_HASH);

    let base_path =
        std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg100-v2-a.trtl".to_owned());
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

    // Terrain supplies `Main.worldSurface`, `Main.rockLayer` and the Reset
    // flags; the recorded base supplies the tile grid.
    let mut world = worldgen::generate_terrain(seed, base.width, base.height);
    world.tiles = base;
    // `SettleLiquidsPart2AndNotTheBees` left the rolling cactus non-solid.
    world.solid_484 = false;
    let rng_path =
        std::env::var("ORACLE_WORLDGEN_RNG").unwrap_or_else(|_| "/tmp/wg100-a.rng".to_owned());
    let mut rng = read_rng(&rng_path);
    // `WorldGenerator.RunPass` reseeds `Main.rand` from the world seed before
    // every pass; the sidecar is the previous pass's tail.
    rng.set_seed(seed);
    worldgen::tile_cleanup::apply_pass(&mut world, &mut rng);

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
					"first differing tile at ({x}, {y}): got {got:?} slope {} frameX {} frameY {} halfBrick {} inActive {}, expected {want:?} slope {} frameX {} frameY {} halfBrick {} inActive {}",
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
    if version != 2 {
        panic!("reference snapshot is not v2: {version}");
    }
    assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
