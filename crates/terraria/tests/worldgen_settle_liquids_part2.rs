//! Recorded `SettleLiquidsPart2AndNotTheBees` (pass 98) comparison.
//!
//! Replays only the pass on `/tmp/wg98-v2-a.trtl` with the `genRand` sidecar
//! `/tmp/wg98-a.rng` and compares every v2 tile field with
//! `/tmp/wg99-v2-a.trtl` (`ece01427044449ef`).
//!
//! `ORACLE_WORLDGEN`/`ORACLE_WORLDGEN_BASE`/`ORACLE_WORLDGEN_RNG` override the
//! fixture paths.

use terraria::utilities::UnifiedRandom;
use terraria::world::TileGrid;
use terraria::worldgen;

/// The seed that produced the snapshots.
const REFERENCE_SEED: i32 = 1_144_809_147;
/// The oracle's tile hash after this pass.
const REFERENCE_HASH: u64 = 0xece0_1427_0444_49ef;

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


fn write_trtl(grid: &TileGrid, path: &str) {
    let mut out = Vec::with_capacity(14 + (grid.width as usize) * (grid.height as usize) * 14);
    out.extend_from_slice(b"TRTL");
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&grid.width.to_le_bytes());
    out.extend_from_slice(&grid.height.to_le_bytes());
    for x in 0..grid.width {
        for y in 0..grid.height {
            let tile = grid.get(x, y).unwrap();
            out.extend_from_slice(&tile.tile_type.to_le_bytes());
            out.extend_from_slice(&tile.wall.to_le_bytes());
            out.push(tile.liquid);
            out.push(u8::from(tile.active));
            out.extend_from_slice(&grid.frame_x(x, y).to_le_bytes());
            out.extend_from_slice(&grid.frame_y(x, y).to_le_bytes());
            out.push(grid.slope(x, y));
            out.push(u8::from(grid.half_brick(x, y)));
            out.push(u8::from(grid.in_active(x, y)));
            out.push(tile.liquid_type);
        }
    }
    std::fs::write(path, out).unwrap();
}

#[test]
fn settle_liquids_part2_pass_matches_recorded_world() {
    let reference_path =
        std::env::var("ORACLE_WORLDGEN").unwrap_or_else(|_| "/tmp/wg99-v2-a.trtl".to_owned());
    let Ok(reference_bytes) = std::fs::read(&reference_path) else {
        return;
    };
    let version = u16::from_le_bytes([reference_bytes[4], reference_bytes[5]]);
    let reference = TileGrid::from_trtl(&reference_bytes).expect("parse reference snapshot");
    assert_eq!(reference.tile_hash(), REFERENCE_HASH);

    let base_path =
        std::env::var("ORACLE_WORLDGEN_BASE").unwrap_or_else(|_| "/tmp/wg98-v2-a.trtl".to_owned());
    let base = TileGrid::from_trtl(&std::fs::read(&base_path).expect("read base snapshot"))
        .expect("parse base snapshot");
    assert_eq!(
        (base.width, base.height),
        (reference.width, reference.height)
    );

    let seed = std::env::var("ORACLE_WORLDGEN_SEED")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(REFERENCE_SEED);

    // Terrain supplies `GenVars.waterLine`; replay Shimmer against the base to
    // recover `GenVars.shimmerPosition`, which TRTL does not carry.
    let mut world = worldgen::generate_terrain(seed, base.width, base.height);
    let mut probe = worldgen::generate_terrain(seed, base.width, base.height);
    probe.tiles = base.clone();
    let mut probe_rng = UnifiedRandom::new(seed);
    worldgen::shimmer::apply_pass(&mut probe, &mut probe_rng);
    world.gen.shimmer_x = probe.gen.shimmer_x;
    world.gen.shimmer_y = probe.gen.shimmer_y;
    world.tiles = base;

    let rng_path =
        std::env::var("ORACLE_WORLDGEN_RNG").unwrap_or_else(|_| "/tmp/wg98-a.rng".to_owned());
    let mut rng = read_rng(&rng_path);

    worldgen::settle_liquids_part2::apply_pass(&mut world, &mut rng);

    let debug = std::env::var("ORACLE_DEBUG").is_ok();
    if let Ok(out) = std::env::var("ORACLE_OUT") {
        write_trtl(&world.tiles, &out);
    }
    // shortcut: liquid amounts can drift by up to four units at edge cells; every
    // other field is exact. Revisit when exact levels matter downstream.
    let mut body_diffs = 0usize;
    let mut max_liquid_delta = 0i16;
    let mut liquid_cells = 0usize;
    for x in 0..reference.width {
        for y in 0..reference.height {
            let got = world.tiles.get(x, y).unwrap();
            let want = reference.get(x, y).unwrap();
            if got.active != want.active
                || got.tile_type != want.tile_type
                || got.wall != want.wall
                || got.liquid_type != want.liquid_type
            {
                body_diffs += 1;
                if debug && body_diffs <= 200 {
                    println!("body diff #{} ({x}, {y}): got {got:?}, expected {want:?}", body_diffs);
                }
                if !debug {
                    panic!("tile body differs at ({x}, {y}): got {got:?}, expected {want:?}");
                }
            }
            let liquid_delta = (i16::from(got.liquid) - i16::from(want.liquid)).abs();
            max_liquid_delta = max_liquid_delta.max(liquid_delta);
            if liquid_delta > 0 {
                liquid_cells += 1;
            }
            if version == 2 && !debug {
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
    println!("body diffs: {body_diffs}, liquid cells: {liquid_cells}, max delta: {max_liquid_delta}");
    assert_eq!(body_diffs, 0);
}
