//! Pass 75: `FallenLogsAndWaterFeatures`.
//!
//! Ports the inline `GenPassNameID.FallenLogsAndWaterFeatures` callback. Only
//! the normal-seed branch runs: `Skyblock.denySomeGeneration`,
//! `SecretSeed.extraLiquid`, `SecretSeed.noSurface`, `remixWorldGen`,
//! `skyblockWorldGen`, `notTheBees`, `SecretSeed.worldIsFrozen` and
//! `SecretSeed.surfaceIsDesert` are off. A successful placement is the 3x2
//! fallen log (type 488) placed through `Place3x2`.

use super::World;
use crate::ids::tile;
use crate::placement;
use crate::utilities::UnifiedRandom;
use crate::world::Tile;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
const ATTEMPTS: i32 = 30_000;
const RETRY_ATTEMPTS: i32 = 5_000;

/// `Main.tileDungeon`.
const DUNGEON_TILES: [u16; 6] = [41, 43, 44, 677, 678, 679];
/// `TileID.Sets.Crimson`.
const CRIMSON_TILES: [u16; 8] = [199, 662, 203, 234, 200, 399, 401, 205];
/// `TileID.Sets.Corrupt`.
const CORRUPT_TILES: [u16; 8] = [23, 661, 25, 112, 163, 398, 400, 636];

fn tile_at(world: &World, x: i32, y: i32) -> Option<Tile> {
    world.tiles.get(x, y).copied()
}

fn active(world: &World, x: i32, y: i32) -> bool {
    tile_at(world, x, y).is_some_and(|tile| tile.active)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
    tile_at(world, x, y).map_or(0, |tile| tile.wall)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
    tile_at(world, x, y).map_or(0, |tile| tile.liquid)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
    tile_at(world, x, y).map_or(0, |tile| tile.tile_type)
}

/// `TileID.Sets.Platforms`.
fn is_platform(tile_type: u16) -> bool {
    matches!(tile_type, 19 | 427 | 435..=439)
}

/// `WorldGen.SolidTile2(int i, int j)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    if !tile.active || !world.is_solid(tile.tile_type) {
        return false;
    }
    let slope = world.tiles.slope(x, y);
    let half_brick = world.tiles.half_brick(x, y);
    let platform_top = is_platform(tile.tile_type) && (slope == 1 || slope == 2);
    (platform_top || slope == 0) && !half_brick && !world.tiles.in_active(x, y)
}

/// `WorldGen.Place3x2` for the fallen log (`style` is always zero).
fn place_3x2(world: &mut World, x: i32, y: i32) -> bool {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    if x < 5 || x > max_x - 5 || y < 5 || y > max_y - 5 {
        return false;
    }
    for i in x - 1..=x + 1 {
        for j in y - 1..=y {
            if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
                return false;
            }
        }
        if !solid_tile2(world, i, y + 1) {
            return false;
        }
    }
    for i in x - 1..=x + 1 {
        for j in y - 1..=y {
            let tile = world.tiles.get_mut(i, j).expect("3x2 fallen log in world");
            tile.active = true;
            tile.tile_type = tile::FALLEN_LOG;
            let frame_x = (i - (x - 1)) * 18;
            let frame_y = if j == y - 1 { 0 } else { 18 };
            world.tiles.set_frame(i, j, frame_x as i16, frame_y);
        }
    }
    true
}

/// `WorldGen.PlaceTile(i, j, 488)` reduced to the reachable type-488 path.
fn place_tile(world: &mut World, x: i32, y: i32) -> bool {
    if !world.tiles.in_world(x, y, 0) {
        return false;
    }
    let target = *world.tiles.get(x, y).expect("in-world target");
    if target.active && target.tile_type == tile::FALLEN_LOG {
        return false;
    }
    if !target.active {
        // `tile.Clear(Tile | TilePaint | Slope)`: wall and liquid survive.
        let tile = world.tiles.get_mut(x, y).expect("in-world target");
        tile.active = false;
        tile.tile_type = 0;
        world.tiles.set_frame(x, y, 0, 0);
        world.tiles.set_slope(x, y, 0);
        world.tiles.set_half_brick(x, y, false);
    } else if !placement::is_frame_important(target.tile_type) {
        // `ResetsHalfBrickPlacementAttempt[488]` is true.
        world.tiles.set_half_brick(x, y, false);
        world.tiles.set_frame(x, y, 0, 0);
    }

    place_3x2(world, x, y);
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.active && tile.tile_type == tile::FALLEN_LOG)
}

/// Applies pass 75 to an already generated world.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let world_surface = world.main_world_surface;

    let mut count = max_x / 2100;
    count += rng.next_range(-1, 2);

    for _ in 0..count {
        let mut attempts = ATTEMPTS;
        while attempts > 0 {
            attempts -= 1;
            let num2 = BEACH_DISTANCE + 20;
            let mut x = rng.next_range(num2, max_x - num2);
            let mut y = rng.next_range(10, world_surface as i32);
            let retrying = attempts < RETRY_ATTEMPTS;
            if attempts > RETRY_ATTEMPTS / 2 {
                while f64::from(x) > f64::from(max_x) * 0.4 && f64::from(x) < f64::from(max_x) * 0.6
                {
                    x = rng.next_range(num2, max_x - num2);
                }
            }
            if !active(world, x, y) && wall(world, x, y) == 0 {
                let mut ok = true;
                while !active(world, x, y)
                    && wall(world, x, y) == 0
                    && f64::from(y) <= world_surface
                {
                    y += 1;
                }
                if f64::from(y) > world_surface - 10.0 {
                    ok = false;
                } else if !retrying {
                    for k in x - 50..x + 50 {
                        if k > 10 && k < max_x - 10 {
                            for l in y - 50..y + 50 {
                                if l > 10 && l < max_y - 10 {
                                    let t = tile_type(world, k, l);
                                    if t == 189
                                        || t == 53
                                        || DUNGEON_TILES.contains(&t)
                                        || CRIMSON_TILES.contains(&t)
                                        || CORRUPT_TILES.contains(&t)
                                    {
                                        ok = false;
                                    }
                                }
                            }
                        }
                    }
                    if ok {
                        for m in x - 10..x + 10 {
                            for n in y - 10..y - 1 {
                                if active(world, m, n) && world.is_solid(tile_type(world, m, n)) {
                                    ok = false;
                                }
                                if wall(world, m, n) != 0 {
                                    ok = false;
                                }
                            }
                        }
                    }
                }
                if ok
                    && (liquid(world, x, y - 1) == 0 || attempts < RETRY_ATTEMPTS / 5)
                    && tile_type(world, x, y) == 2
                    && tile_type(world, x - 1, y) == 2
                    && tile_type(world, x + 1, y) == 2
                {
                    y -= 1;
                    place_tile(world, x, y);
                    if active(world, x, y) && tile_type(world, x, y) == tile::FALLEN_LOG {
                        // `genRand.Next(2)` selects `GenVars.logX/logY`, which
                        // later decoration passes read; not part of the tile
                        // replay, but the RNG draw must still happen.
                        let _ = rng.next_range(0, 2);
                        attempts = -1;
                    }
                }
            }
        }
    }
}
