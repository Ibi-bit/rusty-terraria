//! Recorded `FallenLogsAndWaterFeatures` (pass 75) comparison.
//!
//! Replays only `FallenLogsAndWaterFeatures` on the pre-pass snapshot
//! `/tmp/wg75-v2-a.trtl` and compares every tile field with the post-pass
//! snapshot `/tmp/wg76-v2-a.trtl` (`400f0c19e109fdd3`), as recorded by the
//! oracle log (`stopped after pass 75 Place Fallen Log`). `/tmp/wg76-v2-a.trtl`
//! is already past this pass and `/tmp/wg77-v2-a.trtl` is the `Traps` pass.
//! Earlier passes are not part of this replay, so the tile grid comes from the
//! recording and the terrain-derived surface value is recovered from the seed.
//!
//! Set `ORACLE_WORLDGEN` to the target snapshot and `ORACLE_WORLDGEN_BASE` to
//! the base; both default to the paths above.

use terraria::utilities::UnifiedRandom;
use terraria::world::{Tile, TileGrid};
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `FallenLogsAndWaterFeatures`
/// (`/tmp/wg76-v2-a.trtl`).
const REFERENCE_HASH: u64 = 0x400f_0c19_e109_fdd3;

fn assert_same_tile(got: &Tile, want: &Tile, x: i32, y: i32) {
    assert_eq!(got.tile_type, want.tile_type, "type differs at ({x}, {y})");
    assert_eq!(got.wall, want.wall, "wall differs at ({x}, {y})");
    assert_eq!(got.liquid, want.liquid, "liquid differs at ({x}, {y})");
    assert_eq!(got.active, want.active, "active differs at ({x}, {y})");
    assert_eq!(
        got.liquid_type, want.liquid_type,
        "liquidType differs at ({x}, {y})"
    );
}

#[test]
fn fallen_logs_pass_matches_recorded_world() {
    let reference_path = match std::env::var("ORACLE_WORLDGEN") {
        Ok(path) => path,
        Err(_) => "/tmp/wg76-v2-a.trtl".to_owned(),
    };
    if !std::path::Path::new(&reference_path).exists() {
        return;
    }
    let reference_bytes = std::fs::read(&reference_path).expect("read reference snapshot");
    let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
    assert_eq!(
        reference.tile_hash(),
        REFERENCE_HASH,
        "ORACLE_WORLDGEN is not a FallenLogsAndWaterFeatures snapshot"
    );

    let base_path =
        std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg75-v2-a.trtl".to_owned());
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
    // grid.
    let mut world = worldgen::generate_terrain(seed, base.width, base.height);
    world.tiles = base;

    let mut rng = UnifiedRandom::new(seed);
    worldgen::fallen_logs::apply_pass(&mut world, &mut rng);

    for x in 0..reference.width {
        for y in 0..reference.height {
            let got = world.tiles.get(x, y).unwrap();
            let want = reference.get(x, y).unwrap();
            assert_same_tile(got, want, x, y);
            assert_eq!(
                world.tiles.slope(x, y),
                reference.slope(x, y),
                "slope differs at ({x}, {y})"
            );
            assert_eq!(
                world.tiles.frame_x(x, y),
                reference.frame_x(x, y),
                "frameX differs at ({x}, {y})"
            );
            assert_eq!(
                world.tiles.frame_y(x, y),
                reference.frame_y(x, y),
                "frameY differs at ({x}, {y})"
            );
            assert_eq!(
                world.tiles.half_brick(x, y),
                reference.half_brick(x, y),
                "halfBrick differs at ({x}, {y})"
            );
            assert_eq!(
                world.tiles.in_active(x, y),
                reference.in_active(x, y),
                "inActive differs at ({x}, {y})"
            );
        }
    }
    assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}
