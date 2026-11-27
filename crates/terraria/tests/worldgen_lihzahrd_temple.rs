//! Recorded `LihzahrdTemple` comparison.
//!
//! Replays only `LihzahrdTemple` on the pre-pass snapshot `/tmp/wg46-a.trtl`
//! and compares with the post-pass snapshot `/tmp/wg47-a.trtl`
//! (`82189889def193fa`). The passes before this one are not on this branch, so
//! the tile grid comes entirely from the recording.
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE` override the v1 snapshots. The
//! second test uses the v2 recordings, when present, so frame, slope,
//! half-brick and inactive fields are compared too.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after `LihzahrdTemple`.
const REFERENCE_HASH: u64 = 0x8218_9889_def1_93fa;

fn run_replay(reference_path: &str, base_path: &str) {
    let reference_bytes = std::fs::read(reference_path).expect("read reference snapshot");
    let reference_version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
    let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
    assert_eq!(
        reference.tile_hash(),
        REFERENCE_HASH,
        "reference is not a LihzahrdTemple snapshot"
    );

    let base = TileGrid::from_trtl(&std::fs::read(base_path).expect("read base snapshot"))
        .expect("parse base snapshot");
    assert_eq!(
        (base.width, base.height),
        (reference.width, reference.height)
    );

    let seed = std::env::var("ORACLE_WORLDGEN_SEED")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(REFERENCE_SEED);

    // Terrain supplies the `Main.worldSurface` / `Main.rockLayer` values the
    // pass reads; the recorded base supplies the tile grid.
    let mut world = worldgen::generate_terrain(seed, base.width, base.height);
    world.tiles = base;
    let mut rng = UnifiedRandom::new(seed);
    worldgen::lihzahrd_temple::apply_pass(&mut world, &mut rng);

    if world.tiles.tile_hash() != REFERENCE_HASH || reference_version == 2 {
        for x in 0..reference.width {
            for y in 0..reference.height {
                let got = world.tiles.get(x, y).unwrap();
                let want = reference.get(x, y).unwrap();
                if got != want {
                    panic!("first differing tile at ({x}, {y}): got {got:?}, expected {want:?}");
                }
                if reference_version == 2 {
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
        }
    }
    assert_eq!(world.tiles.tile_hash(), REFERENCE_HASH);
}

#[test]
fn lihzahrd_temple_pass_matches_recorded_world() {
    let path = match std::env::var("ORACLE_WORLDGEN") {
        Ok(path) => path,
        Err(_) => "/tmp/wg47-a.trtl".to_owned(),
    };
    if !std::path::Path::new(&path).exists() {
        return;
    }
    let base_path =
        std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg46-a.trtl".to_owned());
    run_replay(&path, &base_path);
}

#[test]
fn lihzahrd_temple_v2_fields_match_recorded_world() {
    let path =
        std::env::var("ORACLE_WORLDGEN_V2").unwrap_or_else(|_| "/tmp/wg47-v2.trtl".to_owned());
    if !std::path::Path::new(&path).exists() {
        return;
    }
    let base_path =
        std::env::var("ORACLE_WORLDGEN_BASE_V2").unwrap_or_else(|_| "/tmp/wg46-v2.trtl".to_owned());
    run_replay(&path, &base_path);
}
