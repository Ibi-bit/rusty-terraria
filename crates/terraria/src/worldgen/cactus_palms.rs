//! Pass 99: `CactusPalmTreesAndCoral`.
//!
//! Ports the inline `GenPassNameID.CactusPalmTreesAndCoral` callback together
//! with `PlantCactus`, `GrowCactus`, `CheckCactus`, `PlantSeaOat`,
//! `GrowSeaOat`, `SeaOatWaterCheck`, `PlaceOasisPlant`, `OasisPlantWaterCheck`,
//! `RollRandomSeaShellStyle` and the `PlaceTile` paths for coral (`81`) and
//! sea shells (`324`). Only the normal-seed branch is reachable:
//! `Skyblock.denyAllGeneration`, `SecretSeed.noSurface`, `remixWorldGen`,
//! `drunkWorldGen` and the anniversary world flags are off.
//!
//! During world generation `TileFrame` skips `TileFrameCosmetic`, so the
//! `SquareTileFrame`/`RangeFrame` calls only reset inactive slopes and run the
//! validity checks for cacti, sea oats, coral, shells and oasis plants. Frames
//! written directly by the placement helpers are the only frames this pass
//! produces.

use super::World;
use crate::placement::is_frame_important;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{self, SOLID_TOP};
use crate::world::Tile;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `WorldGen.cactusWaterWidth`.
const CACTUS_WATER_WIDTH: i32 = 50;
/// `WorldGen.cactusWaterHeight`.
const CACTUS_WATER_HEIGHT: i32 = 25;
/// `WorldGen.cactusWaterLimit`.
const CACTUS_WATER_LIMIT: i32 = 25;
/// `GenVars.oasisHeight`.
const OASIS_HEIGHT: i32 = 20;

const CACTUS: u16 = 80;
const CORAL: u16 = 81;
const SAND: u16 = 53;
const SEA_OAT: u16 = 529;
const OASIS_PLANT: u16 = 530;
const PALM: u16 = 323;
const SEA_SHELL: u16 = 324;

fn in_world(world: &World, x: i32, y: i32) -> bool {
    world.tiles.in_world(x, y, 0)
}

fn active(world: &World, x: i32, y: i32) -> bool {
    world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.active && !world.tiles.in_active(x, y))
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
    world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
    world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
    world.tiles.get(x, y).map_or(0, |tile| tile.liquid)
}

/// `TileID.Sets.Conversion.Sand`.
fn is_sand(tile_type: u16) -> bool {
    matches!(tile_type, 53 | 112 | 116 | 234)
}

fn is_solid_type(world: &World, tile_type: u16) -> bool {
    world.is_solid(tile_type)
}

/// `WorldGen.SolidTile(i, j)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    tile.active
        && is_solid_type(world, tile.tile_type)
        && !SOLID_TOP
            .get(tile.tile_type as usize)
            .copied()
            .unwrap_or(false)
        && !world.tiles.half_brick(x, y)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.in_active(x, y)
}

/// `Tile.topSlope()`.
fn top_slope(world: &World, x: i32, y: i32) -> bool {
    matches!(world.tiles.slope(x, y), 1 | 2)
}

/// `WorldGen.PlatformProperTopFrame`.
fn platform_proper_top_frame(frame_x: i16) -> bool {
    let num = i32::from(frame_x) / 18;
    (0..=7).contains(&num) || (12..=16).contains(&num) || (25..=26).contains(&num)
}

/// `WorldGen.SolidTileAllowBottomSlope(i, j)`.
fn solid_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
    if !in_world(world, x, y) {
        return true;
    }
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    let platform = matches!(tile.tile_type, 19 | 427 | 435 | 436 | 437 | 438 | 439);
    tile.active
        && (is_solid_type(world, tile.tile_type)
            || SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false))
        && (!top_slope(world, x, y)
            || (platform && platform_proper_top_frame(world.tiles.frame_x(x, y))))
        && !world.tiles.half_brick(x, y)
        && !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTile2(x, y)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    tile.active
        && is_solid_type(world, tile.tile_type)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.half_brick(x, y)
        && !world.tiles.in_active(x, y)
}

/// `WorldGen.KillTile`'s durable effect on one cell.
fn kill_tile(world: &mut World, x: i32, y: i32) {
    if !in_world(world, x, y) || !active(world, x, y) {
        return;
    }
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = false;
        tile.tile_type = 0;
    }
    world.tiles.set_half_brick(x, y, false);
    world.tiles.set_frame(x, y, -1, -1);
    world.tiles.set_in_active(x, y, false);
}

/// `Tile.Clear(Tile | TilePaint | Slope)`.
fn clear_for_placement(world: &mut World, x: i32, y: i32) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = false;
        tile.tile_type = 0;
    }
    world.tiles.set_frame(x, y, 0, 0);
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
}

fn set_active_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = true;
        tile.tile_type = tile_type;
    }
}

/// `WorldGen.Place1x1` for sea shells.
fn place_1x1_sea_shell(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, style: i32) {
    if !world.tiles.in_world(x, y, 2) {
        return;
    }
    if solid_tile2(world, x, y + 1) {
        set_active_tile(world, x, y, SEA_SHELL);
        let frame_x = (22 * rng.next_below(3)) as i16;
        let frame_y = (22 * style) as i16;
        world.tiles.set_frame(x, y, frame_x, frame_y);
    }
}

/// `WorldGen.PlaceTile(i, j, 81/324, mute: true, forced: false, -1, style)`.
fn place_tile(
    world: &mut World,
    rng: &mut UnifiedRandom,
    x: i32,
    y: i32,
    kind: u16,
    style: i32,
) -> bool {
    if kind as usize >= tile_traits::TILE_COUNT || !in_world(world, x, y) {
        return false;
    }

    // `forced` is false and both types are non-solid, so the emptiness gate
    // always passes.
    if kind == CORAL {
        if active(world, x, y - 1) {
            return false;
        }
        if !active(world, x, y + 1)
            || !is_solid_type(world, tile_type(world, x, y + 1))
            || world.tiles.half_brick(x, y + 1)
            || world.tiles.slope(x, y + 1) != 0
        {
            return false;
        }
    }

    if !active(world, x, y) {
        clear_for_placement(world, x, y);
    } else if (!active(world, x, y) || !is_frame_important(tile_type(world, x, y)))
        && !matches!(
            kind,
            2 | 23
                | 661
                | 60
                | 70
                | 199
                | 662
                | 109
                | 477
                | 492
                | 179
                | 512
                | 180
                | 513
                | 181
                | 514
                | 182
                | 515
                | 183
                | 516
                | 381
                | 517
                | 534
                | 535
                | 536
                | 537
                | 539
                | 540
                | 625
                | 626
                | 627
                | 628
                | 633
        )
    {
        world.tiles.set_half_brick(x, y, false);
        world.tiles.set_frame(x, y, 0, 0);
    }

    match kind {
        CORAL => {
            set_active_tile(world, x, y, CORAL);
            let frame_x = (26 * rng.next_below(6)) as i16;
            world.tiles.set_frame(x, y, frame_x, 0);
        }
        SEA_SHELL => place_1x1_sea_shell(world, rng, x, y, style),
        _ => return false,
    }

    if active(world, x, y) {
        square_tile_frame(world, rng, x, y);
        true
    } else {
        false
    }
}

/// `WorldGen.SquareTileFrame`.
fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    for (dx, dy) in [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 0),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ] {
        tile_frame(world, rng, x + dx, y + dy);
    }
}

/// `WorldGen.TileFrame` during world generation.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    if x <= 5 || y <= 5 || x >= world.tiles.width - 5 || y >= world.tiles.height - 5 {
        return;
    }
    if world.tiles.get(x, y).is_none() {
        return;
    }
    if !active(world, x, y) {
        world.tiles.set_half_brick(x, y, false);
        world.tiles.set_slope(x, y, 0);
        return;
    }

    let kind = tile_type(world, x, y);
    if is_frame_important(kind) {
        tile_frame_important(world, rng, x, y, kind);
        return;
    }
    if !is_solid_type(world, kind) && kind == CACTUS && check_cactus(world, x, y) {
        return;
    }
    // `TileFrameCosmetic` is skipped while `generatingWorld` is true.
}

/// The generation-path subset of `WorldGen.TileFrameImportant`.
fn tile_frame_important(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, kind: u16) {
    match kind {
        CORAL => {
            let above = tile_type(world, x, y - 1);
            let above_active = active(world, x, y - 1);
            let below = tile_type(world, x, y + 1);
            let below_active = active(world, x, y + 1);
            if above_active {
                kill_tile(world, x, y);
                return;
            }
            if !below_active
                || !is_solid_type(world, below)
                || world.tiles.half_brick(x, y + 1)
                || top_slope(world, x, y + 1)
            {
                kill_tile(world, x, y);
            }
        }
        SEA_SHELL => {
            if !solid_allow_bottom_slope(world, x, y + 1) {
                kill_tile(world, x, y);
            }
        }
        SEA_OAT => {
            if !solid_allow_bottom_slope(world, x, y + 1)
                || !active(world, x, y + 1)
                || !is_sand(tile_type(world, x, y + 1))
            {
                kill_tile(world, x, y);
            }
        }
        OASIS_PLANT => check_oasis_plant(world, rng, x, y, kind),
        _ => {}
    }
}

/// `WorldGen.CheckCactus`.
fn check_cactus(world: &mut World, i: i32, j: i32) -> bool {
    let mut num = j;
    let mut num2 = i;
    while active(world, num2, num) && tile_type(world, num2, num) == CACTUS {
        num += 1;
        if !in_world(world, num2, num) {
            return false;
        }
        if !active(world, num2, num) || tile_type(world, num2, num) != CACTUS {
            if active(world, num2 - 1, num)
                && tile_type(world, num2 - 1, num) == CACTUS
                && active(world, num2 - 1, num - 1)
                && tile_type(world, num2 - 1, num - 1) == CACTUS
                && num2 >= i
            {
                num2 -= 1;
            }
            if active(world, num2 + 1, num)
                && tile_type(world, num2 + 1, num) == CACTUS
                && active(world, num2 + 1, num - 1)
                && tile_type(world, num2 + 1, num - 1) == CACTUS
                && num2 <= i
            {
                num2 += 1;
            }
        }
    }
    let root_type = tile_type(world, num2, num);
    if !nactive(world, num2, num)
        || world.tiles.half_brick(num2, num)
        || world.tiles.slope(num2, num) != 0
        || !is_sand(root_type)
    {
        kill_tile(world, i, j);
        return true;
    }
    if i != num2 {
        if (!active(world, i, j + 1) || tile_type(world, i, j + 1) != CACTUS)
            && (!active(world, i - 1, j) || tile_type(world, i - 1, j) != CACTUS)
            && (!active(world, i + 1, j) || tile_type(world, i + 1, j) != CACTUS)
        {
            kill_tile(world, i, j);
            return true;
        }
    } else if !active(world, i, j + 1)
        || (tile_type(world, i, j + 1) != CACTUS && !is_sand(tile_type(world, i, j + 1)))
    {
        kill_tile(world, i, j);
        return true;
    }
    false
}

/// `WorldGen.CheckOasisPlant`.
fn check_oasis_plant(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, kind: u16) {
    let mut num = j;
    let frame_y = i32::from(world.tiles.frame_y(i, j));
    let frame_x = i32::from(world.tiles.frame_x(i, j));
    num += (frame_y % 36) / 18 * -1;
    let mut num3 = frame_x / 18;
    let mut num4 = 0;
    while num3 > 2 {
        num3 -= 3;
        num4 += 1;
    }
    num3 = i - num3;
    let num5 = num4 * 54;
    let mut flag = false;
    for k in num3..num3 + 3 {
        for l in num..num + 2 {
            let ok = world.tiles.get(k, l).is_some_and(|tile| {
                tile.active
                    && tile.tile_type == kind
                    && i32::from(world.tiles.frame_x(k, l)) == (k - num3) * 18 + num5
                    && i32::from(world.tiles.frame_y(k, l)) == (l - num) * 18
            });
            if !ok {
                flag = true;
            }
        }
        if !solid_tile(world, k, num + 2) || !is_sand(tile_type(world, k, num + 2)) {
            flag = true;
        }
    }
    if !flag {
        return;
    }
    for m in num3..num3 + 3 {
        for n in num..num + 2 {
            if tile_type(world, m, n) == kind && active(world, m, n) {
                kill_tile(world, m, n);
            }
        }
    }
    for num6 in num3 - 1..num3 + 4 {
        for num7 in num - 1..num + 3 {
            tile_frame(world, rng, num6, num7);
        }
    }
}

/// `WorldGen.SeaOatWaterCheck`.
fn sea_oat_water_check(world: &World, x: i32, y: i32) -> bool {
    let mut num = 45;
    let mut num2 = 20;
    let num3 = 20;
    let mut num5 = num + 1;
    let mut num6: i64 = 0;
    let mut flag = false;
    if x <= BEACH_DISTANCE || x >= world.tiles.width - BEACH_DISTANCE {
        flag = true;
        num = 65;
        num2 += 5;
    }
    for i in x - num..=x + num {
        for j in y - num2..=y + num2 {
            if in_world(world, i, j) && !solid_tile(world, i, j) && liquid(world, i, j) > 0 {
                num6 += i64::from(liquid(world, i, j));
                let num7 = (i - x).abs();
                if num7 < num5 {
                    num5 = num7;
                }
            }
        }
    }
    if num6 / 255 >= num3 {
        return !flag;
    }
    flag
}

/// `WorldGen.OasisPlantWaterCheck`.
fn oasis_plant_water_check(world: &World, x: i32, y: i32) -> bool {
    let num = 45;
    let num2 = 20;
    let num3 = 20;
    let mut num4: i64 = 0;
    for i in x - num..=x + num {
        if x <= BEACH_DISTANCE || x >= world.tiles.width - BEACH_DISTANCE {
            continue;
        }
        for j in y - num2..=y + num2 {
            if in_world(world, i, j) && !solid_tile(world, i, j) {
                num4 += i64::from(liquid(world, i, j));
            }
        }
    }
    num4 / 255 >= num3
}

/// `WorldGen.PlantSeaOat`.
fn plant_sea_oat(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
    if wall(world, x, y) > 0
        || active(world, x, y)
        || liquid(world, x, y) > 0
        || !solid_allow_bottom_slope(world, x, y + 1)
        || !is_sand(tile_type(world, x, y + 1))
    {
        return false;
    }
    if !sea_oat_water_check(world, x, y) {
        return false;
    }
    set_active_tile(world, x, y, SEA_OAT);
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
    let frame_x = (18 * rng.next_below(5)) as i16;
    world.tiles.set_frame(x, y, frame_x, 0);
    true
}

/// `WorldGen.GrowSeaOat`.
fn grow_sea_oat(world: &mut World, x: i32, y: i32) {
    let frame_x = world.tiles.frame_x(x, y);
    if frame_x < 180 {
        world
            .tiles
            .set_frame(x, y, frame_x + 90, world.tiles.frame_y(x, y));
    }
}

/// `WorldGen.PlaceOasisPlant`.
fn place_oasis_plant(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, kind: u16) {
    let num = rng.next_below(9);
    if x < BEACH_DISTANCE
        || x > world.tiles.width - BEACH_DISTANCE
        || y < 5
        || y > world.tiles.height - 5
    {
        return;
    }
    let mut flag = true;
    for i in x - 1..x + 2 {
        for j in y - 1..y + 1 {
            if active(world, i, j) && tile_type(world, i, j) != SEA_OAT {
                flag = false;
            }
            if liquid(world, i, j) > 0 {
                flag = false;
            }
        }
        if !solid_tile(world, i, y + 1) || !is_sand(tile_type(world, i, y + 1)) {
            flag = false;
        }
    }
    if !flag || !oasis_plant_water_check(world, x, y) {
        return;
    }
    for k in x - 1..x + 2 {
        for l in y - 1..y + 1 {
            if active(world, k, l) {
                kill_tile(world, k, l);
            }
        }
    }
    let frame_x = (54 * num) as i16;
    let frame_y = 0i16;
    let cells = [
        (x - 1, y - 1, frame_x, frame_y),
        (x, y - 1, frame_x + 18, frame_y),
        (x + 1, y - 1, frame_x + 36, frame_y),
        (x - 1, y, frame_x, frame_y + 18),
        (x, y, frame_x + 18, frame_y + 18),
        (x + 1, y, frame_x + 36, frame_y + 18),
    ];
    for (cx, cy, fx, fy) in cells {
        set_active_tile(world, cx, cy, kind);
        world.tiles.set_frame(cx, cy, fx, fy);
    }
}

/// `TileID.Sets.CommonSapling`.
fn is_common_sapling(kind: u16) -> bool {
    matches!(kind, 20 | 590 | 595 | 615)
}

/// `WorldGen.EmptyTileCheck(..., ignoreID: 20)`.
fn palm_empty_tile_check(
    world: &World,
    start_x: i32,
    end_x: i32,
    start_y: i32,
    end_y: i32,
) -> bool {
    let tiles = &world.tiles;
    if start_x < 0 || end_x >= tiles.width || start_y < 0 || end_y >= tiles.height {
        return false;
    }
    for x in start_x..=end_x {
        for y in start_y..=end_y {
            let tile = tiles.get(x, y).expect("empty check is in world");
            if !tile.active || is_common_sapling(tile.tile_type) {
                continue;
            }
            match tile.tile_type {
                3 | 24 | 32 | 61 | 62 | 69 | 71 | 73 | 74 | 82 | 83 | 84 | 110 | 113 | 184
                | 201 | 233 | 352 | 485 | 529 | 530 | 637 | 655 => continue,
                _ => return false,
            }
        }
    }
    true
}

/// `WorldGen.DefaultTreeWallTest`.
fn default_tree_wall_test(wall_type: u16) -> bool {
    matches!(
        wall_type,
        0 | 63
            | 64
            | 65
            | 66
            | 67
            | 68
            | 69
            | 70
            | 74
            | 80
            | 81
            | 106
            | 107
            | 138
            | 139
            | 140
            | 141
            | 145
            | 150
            | 152
            | 245
            | 264
            | 265
            | 268
            | 315
            | 317
    )
}

/// `WorldGen.RangeFrame` as it behaves during world generation.
fn range_frame(
    world: &mut World,
    rng: &mut UnifiedRandom,
    start_x: i32,
    start_y: i32,
    end_x: i32,
    end_y: i32,
) {
    for x in start_x - 1..=end_x + 1 {
        for y in start_y - 1..=end_y + 1 {
            tile_frame(world, rng, x, y);
        }
    }
}

fn set_palm(world: &mut World, x: i32, y: i32, frame_x: i16, frame_y: i16) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.active = true;
        tile.tile_type = PALM;
    }
    world.tiles.set_frame(x, y, frame_x, frame_y);
}

/// `WorldGen.GrowPalmTree`.
fn grow_palm_tree(world: &mut World, rng: &mut UnifiedRandom, i: i32, y: i32) -> bool {
    if !in_world(world, i, y) {
        return false;
    }
    let mut num = y;
    while active(world, i, num) && tile_type(world, i, num) == 20 {
        num += 1;
        if !in_world(world, i, num) {
            return false;
        }
    }
    if !active(world, i, num) || world.tiles.half_brick(i, num) || world.tiles.slope(i, num) != 0 {
        return false;
    }
    if !default_tree_wall_test(wall(world, i, num - 1)) || liquid(world, i, num - 1) != 0 {
        return false;
    }
    if !matches!(tile_type(world, i, num), 53 | 234 | 116 | 112) {
        return false;
    }
    let num2 = 20;
    if !palm_empty_tile_check(world, i, i, num - 2, num - 1) {
        return false;
    }
    if !palm_empty_tile_check(world, i - 1, i + 1, num - num2, num - 3) {
        return false;
    }
    let num3 = rng.next_range(10, 21);
    let num4 = rng.next_range(-8, 9) * 2;
    let mut num5: i16 = 0;
    for j in 0..num3 {
        let ty = num - 1 - j;
        if j == 0 {
            set_palm(world, i, ty, 66, 0);
            continue;
        }
        if j == num3 - 1 {
            set_palm(world, i, ty, 22 * rng.next_range(4, 7) as i16, num5);
            continue;
        }
        if i32::from(num5) != num4 {
            let num6 = f64::from(j) / f64::from(num3);
            let mut changed = false;
            if !(num6 < 0.25) {
                if num6 < 0.5 && rng.next_below(13) == 0 {
                    changed = true;
                }
                if !changed && num6 < 0.7 && rng.next_below(9) == 0 {
                    changed = true;
                }
                if !changed && !(num6 < 0.95) {
                    changed = true;
                }
                if !changed {
                    let _ = rng.next_below(5);
                    changed = true;
                }
            }
            if changed {
                num5 += (num4.signum() * 2) as i16;
            }
        }
        set_palm(world, i, ty, 22 * rng.next_below(3) as i16, num5);
    }
    range_frame(world, rng, i - 2, num - num3 - 1, i + 2, num + 1);
    true
}

/// `WorldGen.PlantCactus`.
fn plant_cactus(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    grow_cactus(world, rng, i, j);
    for _ in 0..150 {
        let i2 = rng.next_range(i - 1, i + 2);
        let j2 = rng.next_range(j - 10, j + 2);
        grow_cactus(world, rng, i2, j2);
    }
}

/// `WorldGen.GrowCactus`.
fn grow_cactus(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    if j <= 0 {
        return;
    }
    let mut num = i;
    let mut num2 = j;
    let tile = *world.tiles.get(i, j).expect("cactus cell is in world");
    let tile2 = *world.tiles.get(i, j - 1).expect("cactus cell is in world");
    if !nactive(world, i, j)
        || world.tiles.half_brick(i, j)
        || (tile.tile_type != CACTUS && !is_sand(tile.tile_type))
        || liquid(world, i, j - 1) > 0
    {
        return;
    }
    let mut num3: i64 = 0;
    for k in i - CACTUS_WATER_WIDTH..i + CACTUS_WATER_WIDTH {
        for l in j - CACTUS_WATER_HEIGHT..j + CACTUS_WATER_HEIGHT {
            if in_world(world, k, l) {
                num3 += i64::from(liquid(world, k, l));
            }
        }
    }
    if num3 / 255 > i64::from(CACTUS_WATER_LIMIT) {
        return;
    }
    if is_sand(tile.tile_type) {
        if tile2.active || active(world, i - 1, j - 1) || active(world, i + 1, j - 1) {
            return;
        }
        let mut num4 = 0;
        let mut num5 = 0;
        for m in i - 6..=i + 6 {
            for n in j - 3..=j + 1 {
                if !world.tiles.in_world(m, n, 5) {
                    continue;
                }
                if !active(world, m, n) {
                    continue;
                }
                if tile_type(world, m, n) == CACTUS {
                    num4 += 1;
                    if num4 >= 4 {
                        return;
                    }
                }
                if is_sand(tile_type(world, m, n)) {
                    num5 += 1;
                    if num5 > 10 {
                        break;
                    }
                }
            }
            if num5 > 10 {
                break;
            }
        }
        if num5 > 10 {
            if rng.next_below(2) == 0 {
                world.tiles.set_slope(i, j, 0);
            }
            set_active_tile(world, i, j - 1, CACTUS);
            square_tile_frame(world, rng, num, num2 - 1);
        }
    } else {
        if tile.tile_type != CACTUS {
            return;
        }
        while active(world, num, num2) && tile_type(world, num, num2) == CACTUS {
            num2 += 1;
            if !active(world, num, num2) || tile_type(world, num, num2) != CACTUS {
                if active(world, num - 1, num2)
                    && tile_type(world, num - 1, num2) == CACTUS
                    && active(world, num - 1, num2 - 1)
                    && tile_type(world, num - 1, num2 - 1) == CACTUS
                    && num >= i
                {
                    num -= 1;
                }
                if active(world, num + 1, num2)
                    && tile_type(world, num + 1, num2) == CACTUS
                    && active(world, num + 1, num2 - 1)
                    && tile_type(world, num + 1, num2 - 1) == CACTUS
                    && num <= i
                {
                    num += 1;
                }
            }
        }
        num2 -= 1;
        let num6 = num2 - j;
        let num7 = i - num;
        num = i - num7;
        num2 = j;
        let num8 = 11 - num6;
        let mut num9 = 0;
        for num10 in num - 2..=num + 2 {
            for num11 in num2 - num8..=num2 + num6 {
                if active(world, num10, num11) && tile_type(world, num10, num11) == CACTUS {
                    num9 += 1;
                }
            }
        }
        if num9 >= rng.next_range(11, 13) {
            return;
        }
        num = i;
        num2 = j;
        if num7 == 0 {
            if num6 == 0 {
                if !active(world, num, num2 - 1) {
                    set_active_tile(world, num, num2 - 1, CACTUS);
                    square_tile_frame(world, rng, num, num2 - 1);
                }
                return;
            }
            let mut flag = false;
            let mut flag2 = false;
            if active(world, num, num2 - 1) && tile_type(world, num, num2 - 1) == CACTUS {
                if !active(world, num - 1, num2)
                    && !active(world, num - 2, num2 + 1)
                    && !active(world, num - 1, num2 - 1)
                    && !active(world, num - 1, num2 + 1)
                    && !active(world, num - 2, num2)
                {
                    flag = true;
                }
                if !active(world, num + 1, num2)
                    && !active(world, num + 2, num2 + 1)
                    && !active(world, num + 1, num2 - 1)
                    && !active(world, num + 1, num2 + 1)
                    && !active(world, num + 2, num2)
                {
                    flag2 = true;
                }
            }
            let num12 = rng.next_below(3);
            if (num12 == 0) & flag {
                set_active_tile(world, num - 1, num2, CACTUS);
                square_tile_frame(world, rng, num - 1, num2);
            } else if (num12 == 1) & flag2 {
                set_active_tile(world, num + 1, num2, CACTUS);
                square_tile_frame(world, rng, num + 1, num2);
            } else if num6 < rng.next_range(2, 8)
                && (!active(world, num - 1, num2 - 1)
                    || tile_type(world, num - 1, num2 - 1) != CACTUS)
                && (!active(world, num + 1, num2 - 1)
                    || tile_type(world, num + 1, num2 - 1) != CACTUS)
                && !active(world, num, num2 - 1)
            {
                set_active_tile(world, num, num2 - 1, CACTUS);
                square_tile_frame(world, rng, num, num2 - 1);
            }
        } else if !active(world, num, num2 - 1)
            && !active(world, num, num2 - 2)
            && !active(world, num + num7, num2 - 1)
            && active(world, num - num7, num2 - 1)
            && tile_type(world, num - num7, num2 - 1) == CACTUS
        {
            set_active_tile(world, num, num2 - 1, CACTUS);
            square_tile_frame(world, rng, num, num2 - 1);
        }
    }
}

/// `WorldGen.RollRandomSeaShellStyle`.
fn roll_random_sea_shell_style(rng: &mut UnifiedRandom) -> i32 {
    let mut result = rng.next_below(2);
    if rng.next_below(10) == 0 {
        result = 2;
    }
    if rng.next_below(10) == 0 {
        result = 3;
    }
    if rng.next_below(50) == 0 {
        result = 4;
    }
    result
}

/// `GenPassNameID.CactusPalmTreesAndCoral`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let num = 8;
    let num2 = 400;
    let num3 = rng.next_range(3, 13);
    let num4 = rng.next_range(3, 13);
    let _num5 = rng.next_range(2, 6);
    let _num6 = rng.next_range(2, 6);
    let num7 = 380;

    for index in 0..world.gen.num_oasis as usize {
        let width = (f64::from(world.gen.oasis_width[index]) * 1.5) as i32;
        let (ox, oy) = world.gen.oasis_position[index];
        for j in ox - width..=ox + width {
            for k in oy - OASIS_HEIGHT..=oy + OASIS_HEIGHT {
                let mut num9 = 1.0;
                let num10 = 8;
                for l in j - num10..=j + num10 {
                    for m in k - num10..=k + num10 {
                        if in_world(world, l, m)
                            && active(world, l, m)
                            && tile_type(world, l, m) == PALM
                        {
                            num9 = 0.13;
                        }
                    }
                }
                if rng.next_double() < num9 {
                    let _ = grow_palm_tree(world, rng, j, k);
                }
                if plant_sea_oat(world, rng, j, k) {
                    if rng.next_below(2) == 0 {
                        grow_sea_oat(world, j, k);
                    }
                    if rng.next_below(2) == 0 {
                        grow_sea_oat(world, j, k);
                    }
                }
                place_oasis_plant(world, rng, j, k, OASIS_PLANT);
            }
        }
    }

    for n in 0..3 {
        let (num11, num12, flag, max_value) = match n {
            0 => (5, num7, false, num3),
            1 => (num2, max_x - num2, true, num),
            _ => (max_x - num7, max_x - 5, false, num4),
        };
        let num13 = world.main_world_surface - 1.0;
        for num14 in num11..num12 {
            let trigger = rng.next_below(max_value);
            if trigger == 0 {
                let mut num15 = 0;
                while f64::from(num15) < num13 {
                    if active(world, num14, num15)
                        && matches!(tile_type(world, num14, num15), 53 | 112 | 234)
                    {
                        let tile2_active = active(world, num14, num15 - 1);
                        let tile2_wall = wall(world, num14, num15 - 1);
                        if !tile2_active && tile2_wall == 0 {
                            if flag {
                                let mut num19: i64 = 0;
                                for num20 in num14 - CACTUS_WATER_WIDTH..num14 + CACTUS_WATER_WIDTH
                                {
                                    for num21 in
                                        num15 - CACTUS_WATER_HEIGHT..num15 + CACTUS_WATER_HEIGHT
                                    {
                                        if in_world(world, num20, num21) {
                                            num19 += i64::from(liquid(world, num20, num21));
                                        }
                                    }
                                }
                                if num19 / 255 > i64::from(CACTUS_WATER_LIMIT) {
                                    if rng.next_below(4) == 0 {
                                        let _ = grow_palm_tree(world, rng, num14, num15);
                                    }
                                } else {
                                    plant_cactus(world, rng, num14, num15);
                                }
                            } else {
                                if liquid(world, num14, num15 - 2) == 255
                                    && liquid(world, num14, num15 - 3) == 255
                                    && liquid(world, num14, num15 - 4) == 255
                                {
                                    if rng.next_below(2) == 0 {
                                        let _ = place_tile(world, rng, num14, num15 - 1, CORAL, 0);
                                    } else {
                                        let style = roll_random_sea_shell_style(rng);
                                        let _ = place_tile(
                                            world,
                                            rng,
                                            num14,
                                            num15 - 1,
                                            SEA_SHELL,
                                            style,
                                        );
                                    }
                                    break;
                                }
                                if liquid(world, num14, num15 - 2) == 0
                                    && f64::from(num15) < world.main_world_surface
                                {
                                    let style = roll_random_sea_shell_style(rng);
                                    let _ =
                                        place_tile(world, rng, num14, num15 - 1, SEA_SHELL, style);
                                    break;
                                }
                            }
                        }
                    }
                    num15 += 1;
                }
            } else {
                let mut num22 = 0;
                while f64::from(num22) < num13 {
                    if plant_sea_oat(world, rng, num14, num22) {
                        if rng.next_below(2) == 0 {
                            grow_sea_oat(world, num14, num22);
                        }
                        if rng.next_below(2) == 0 {
                            grow_sea_oat(world, num14, num22);
                        }
                    }
                    place_oasis_plant(world, rng, num14, num22, OASIS_PLANT);
                    num22 += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_sand, sea_oat_water_check};
    use crate::worldgen::World;

    #[test]
    fn sand_set_matches_conversion_sand() {
        for kind in [53, 112, 116, 234] {
            assert!(is_sand(kind));
        }
        assert!(!is_sand(1));
        assert!(!is_sand(80));
    }

    #[test]
    fn sea_oat_rejects_dry_inland_sand() {
        let world = World::new(2000, 200, 1);
        assert!(!sea_oat_water_check(&world, 1000, 100));
    }
}
