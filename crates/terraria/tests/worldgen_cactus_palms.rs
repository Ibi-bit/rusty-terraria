//! Recorded `CactusPalmTreesAndCoral` (pass 99) comparison.
//!
//! Replays only the pass on the pre-pass snapshot `/tmp/wg99-v2-a.trtl` with a
//! fresh `genRand` for the seed, and compares every v2 tile field with the
//! post-pass snapshot `/tmp/wg100-v2-a.trtl` (`b47c7c9fa823265a`).
//!
//! `GenVars.numOasis`, `GenVars.oasisPosition` and `GenVars.oasisWidth` are set
//! as the Oasis pass left them. `WorldGenerator.RunPass` reseeds `Main.rand`
//! from the world seed before every pass, so the pass starts from
//! `UnifiedRandom::new(seed)`; `/tmp/wg99-a.rng` is the post-pass-98 dump and is
//! deliberately not used.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE`/`ORACLE_WORLDGEN_SEED` override the
//! fixture paths and seed.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass (`/tmp/wg100-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0xb47c_7c9f_a823_265a;
/// `GenVars.numOasis` after the Oasis pass.
const NUM_OASIS: i32 = 1;
/// `GenVars.oasisPosition[0]` / `GenVars.oasisWidth[0]`.
const OASIS_POSITION: (i32, i32) = (965, 249);
const OASIS_WIDTH: i32 = 57;

#[test]
fn cactus_palm_trees_and_coral_pass_matches_recorded_world() {
    let reference_path =
        std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg100-v2-a.trtl".to_owned());
    let Ok(reference_bytes) = std::fs::read(&reference_path) else {
        return;
    };
    let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
    let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
    assert_eq!(reference.tile_hash(), REFERENCE_HASH);

    let base_path =
        std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg99-v2-a.trtl".to_owned());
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

    // Terrain supplies `Main.worldSurface`; the recorded base supplies the tile
    // grid. `RunPass` reseeds `Main.rand` for every pass.
    let mut world = worldgen::generate_terrain(seed, base.width, base.height);
    world.tiles = base;
    world.gen.num_oasis = NUM_OASIS;
    world.gen.oasis_position[0] = OASIS_POSITION;
    world.gen.oasis_width[0] = OASIS_WIDTH;
    let mut rng = UnifiedRandom::new(seed);
    worldgen::cactus_palms::apply_pass(&mut world, &mut rng);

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
