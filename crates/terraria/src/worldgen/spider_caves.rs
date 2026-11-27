//! Pass 63: `SpiderCaves`.
//!
//! Ports the inline `GenPassNameID.SpiderCaves` callback and the
//! `WorldGen.Spread.Spider`, `countTiles`, chest/pot/stalactite/pile placement
//! it calls. Normal-seed generation takes the plain branch: the secret-seed
//! and remix/getGood/notTheBees flags are all off.
//!
//! The recorded world is replayed on top of the pre-pass snapshot, so the pass
//! also has to reproduce the TRTL v2 frame fields for the objects it places
//! and the tiles it clears.

use std::collections::{HashSet, VecDeque};

use super::World;
use crate::utilities::UnifiedRandom;

const SPIDER_WALL: u16 = 62;
const POTS: u16 = 28;
const STALACTITE: u16 = 165;
const SMALL_PILES: u16 = 185;
const LARGE_PILES2: u16 = 187;
const CHEST: u16 = 21;
const DIRT: u16 = 1;

/// `Main.tileMoss`.
const MOSS: [u16; 11] = [179, 381, 534, 536, 539, 625, 627, 180, 181, 182, 183];

/// Walls with `Main.wallLargeFrames == 1/2`; `Framing.WallFrame` skips the
/// frame-number roll for them.
const LARGE_FRAME_WALLS: [u16; 22] = [
    146, 147, 167, 179, 185, 224, 274, 323, 324, 325, 326, 327, 328, 329, 330, 354, 355, 358, 359,
    362, 363, 366,
];

/// `Main.wallDungeon`.
const DUNGEON_WALLS: [u16; 9] = [7, 8, 9, 94, 95, 96, 97, 98, 99];

fn is_moss(tile_type: u16) -> bool {
    MOSS.contains(&tile_type)
}

/// `TileID.Sets.Boulders`.
fn boulder(tile_type: u16) -> bool {
    matches!(
        tile_type,
        138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
    )
}

/// `Main.tileSolid` overrides left by earlier passes and still in effect when
/// `SpiderCaves` starts (the same set `LifeCrystals` documents). The callback
/// itself sets `Main.tileSolid[379] = false`.
const NON_SOLID: [u16; 9] = [162, 190, 192, 226, 481, 482, 483, 484, 659];

/// `Main.tileSolid` at the start of this pass.
fn solid(world: &World, tile_type: u16) -> bool {
    tile_type != 379 && !NON_SOLID.contains(&tile_type) && world.is_solid(tile_type)
}

fn active(world: &World, x: i32, y: i32) -> bool {
    world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn any_shimmer(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
}

fn any_lava(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 1)
}

fn set_liquid_type(world: &mut World, x: i32, y: i32, liquid_type: u8) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.liquid_type = liquid_type;
    }
}

/// `WorldGen.SolidTile(int, int)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    world.tiles.get(x, y).is_some_and(|tile| {
        tile.active
            && solid(world, tile.tile_type)
            && !crate::world::tile_traits::SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false)
            && !world.tiles.half_brick(x, y)
            && world.tiles.slope(x, y) == 0
            && !world.tiles.in_active(x, y)
    })
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
    world.tiles.get(x, y).is_some_and(|tile| {
        tile.active
            && solid(world, tile.tile_type)
            && world.tiles.slope(x, y) == 0
            && !world.tiles.half_brick(x, y)
            && !world.tiles.in_active(x, y)
    })
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
    if !world.tiles.in_world(x, y, 0) {
        return true;
    }
    world.tiles.get(x, y).is_some_and(|tile| {
        tile.active
            && (solid(world, tile.tile_type)
                || crate::world::tile_traits::SOLID_TOP
                    .get(tile.tile_type as usize)
                    .copied()
                    .unwrap_or(false))
            && !matches!(world.tiles.slope(x, y), 1 | 2)
            && !world.tiles.half_brick(x, y)
            && !world.tiles.in_active(x, y)
    })
}

/// `WorldGen.InvalidTileForPilesOrSpeleothems`.
fn invalid_tile_for_piles_or_speleothems(world: &World, x: i32, y: i32) -> bool {
    if !world.tiles.in_world(x, y, 2) {
        return false;
    }
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.active && boulder(tile.tile_type))
}

/// `WorldGen.InWorld` uses `<` on the far edge; `TileGrid::in_world` matches.
fn in_world(world: &World, x: i32, y: i32, fluff: i32) -> bool {
    world.tiles.in_world(x, y, fluff)
}

/// `WorldGen.countTiles(x, y, jungle: false, lavaOk: true)`, returning
/// `(numTileCount, shroomCount)`.
fn count_tiles(world: &World, x: i32, y: i32) -> (i32, i32) {
    const MAX_TILE_COUNT: i32 = 3500;
    let mut num = 0;
    let mut shroom = 0;
    let mut counted = HashSet::new();
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;

    let mut stack = vec![(x, y)];
    while let Some((x, y)) = stack.pop() {
        if num >= MAX_TILE_COUNT {
            continue;
        }
        if x <= 1 || x >= max_x - 1 || y <= 1 || y >= max_y - 1 {
            num = MAX_TILE_COUNT;
            continue;
        }
        if counted.contains(&(x, y)) {
            continue;
        }
        let Some(tile) = world.tiles.get(x, y) else {
            continue;
        };
        if tile.wall == 244 {
            num = MAX_TILE_COUNT;
            continue;
        }
        if tile.liquid > 0 && tile.liquid_type == 3 {
            num = MAX_TILE_COUNT;
            continue;
        }
        if tile.wall != 0 {
            num = MAX_TILE_COUNT;
            continue;
        }
        if tile.liquid > 0 && tile.liquid_type == 1 {
            // `lavaOk: true`, so this only bumps `lavaCount`.
        }
        if tile.active {
            if tile.tile_type == 70 {
                shroom += 1;
            }
        }
        if !solid_tile(world, x, y) {
            counted.insert((x, y));
            num += 1;
            // Recursive call order: x-1, x+1, y-1, y+1. LIFO pushes reverse.
            stack.push((x, y + 1));
            stack.push((x, y - 1));
            stack.push((x + 1, y));
            stack.push((x - 1, y));
        }
    }
    (num, shroom)
}

/// `Framing.WallFrame`, including only the frame-number roll this pass can
/// observe (wall frame coordinates are not in TRTL v2).
fn wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32, reset_frame: bool) {
    if x <= 0 || y <= 0 || x >= world.tiles.width - 1 || y >= world.tiles.height - 1 {
        return;
    }
    let Some(tile) = world.tiles.get(x, y) else {
        return;
    };
    if tile.wall == 0 {
        return;
    }
    if LARGE_FRAME_WALLS.contains(&tile.wall) {
        return;
    }
    if reset_frame {
        rng.next_range(0, 3);
        if tile.wall == 21 {
            rng.next_below(2);
        }
    }
}

/// `WorldGen.SquareWallFrame`.
fn square_wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    for dx in -1..=1 {
        for dy in -1..=1 {
            wall_frame(world, rng, x + dx, y + dy, dx == 0 && dy == 0);
        }
    }
}

fn clear_place_target(world: &mut World, x: i32, y: i32) {
    let Some(tile) = world.tiles.get_mut(x, y) else {
        return;
    };
    if tile.active {
        return;
    }
    tile.tile_type = 0;
    world.tiles.set_frame(x, y, 0, 0);
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
}

/// `WorldGen.Place3x2` with `type = 187`.
fn place_3x2(world: &mut World, x: i32, y: i32, style: i32) {
    if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
        return;
    }
    let mut flag2 = true;
    for i in x - 1..x + 2 {
        for j in y - 1..y + 1 {
            if active(world, i, j) {
                flag2 = false;
            }
        }
        if invalid_tile_for_piles_or_speleothems(world, i, y + 1) {
            flag2 = false;
        }
        if !solid_tile2(world, i, y + 1) {
            flag2 = false;
        }
    }
    if !flag2 {
        return;
    }
    let base_x = (54 * style) as i16;
    for i in x - 1..x + 2 {
        for j in y - 1..y + 1 {
            if let Some(tile) = world.tiles.get_mut(i, j) {
                tile.active = true;
                tile.tile_type = LARGE_PILES2;
            }
            world.tiles.set_frame(
                i,
                j,
                base_x + (i - (x - 1)) as i16 * 18,
                (j - (y - 1)) as i16 * 18,
            );
        }
    }
}

/// `WorldGen.KillTile` for the tiles this pass creates.
fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    let Some(tile) = world.tiles.get_mut(x, y) else {
        return;
    };
    if !tile.active {
        return;
    }
    tile.active = false;
    tile.tile_type = 0;
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
    world.tiles.set_frame(x, y, -1, -1);
    square_tile_frame(world, rng, x, y);
}

/// `WorldGen.Check3x2` for `type = 187`.
fn check_3x2_187(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    let Some(tile) = world.tiles.get(i, j) else {
        return;
    };
    if !tile.active || tile.tile_type != LARGE_PILES2 {
        return;
    }
    let frame_x = i32::from(world.tiles.frame_x(i, j));
    let frame_y = i32::from(world.tiles.frame_y(i, j));
    let num = j - (frame_y % 36) / 18;
    let mut num5 = frame_x / 18;
    let mut num6 = 0;
    while num5 > 2 {
        num5 -= 3;
        num6 += 1;
    }
    let origin_x = i - num5;
    let num7 = num6 * 54;
    let num3 = frame_y / 36;
    let num8 = num + 2;
    let mut flag = false;
    for k in origin_x..origin_x + 3 {
        for l in num..num + 2 {
            let Some(other) = world.tiles.get(k, l) else {
                flag = true;
                continue;
            };
            if !other.active
                || other.tile_type != LARGE_PILES2
                || i32::from(world.tiles.frame_x(k, l)) != (k - origin_x) * 18 + num7
                || i32::from(world.tiles.frame_y(k, l)) != (l - num) * 18 + num3 * 36
            {
                flag = true;
            }
        }
        if !solid_tile_allow_bottom_slope(world, k, num8) {
            flag = true;
            continue;
        }
        if invalid_tile_for_piles_or_speleothems(world, k, num8) {
            flag = true;
            continue;
        }
        let Some(ground) = world.tiles.get(k, num8) else {
            continue;
        };
        if !ground.active {
            continue;
        }
        match num6 {
            0..=5 => {
                if !is_mud(ground.tile_type) && ground.tile_type != 60 && ground.tile_type != 226 {
                    flag = true;
                }
            }
            6..=8 => {
                if !matches!(ground.tile_type, 57 | 58 | 75 | 76) {
                    flag = true;
                }
            }
            29..=34 => {
                if !matches!(
                    ground.tile_type,
                    53 | 112 | 116 | 234 | 397 | 398 | 402 | 399 | 396 | 400 | 403 | 401
                ) {
                    flag = true;
                }
            }
            _ => {}
        }
    }
    if !flag {
        return;
    }
    for k in origin_x..origin_x + 3 {
        for l in num..num + 2 {
            if world
                .tiles
                .get(k, l)
                .is_some_and(|tile| tile.active && tile.tile_type == LARGE_PILES2)
            {
                kill_tile(world, rng, k, l);
            }
        }
    }
}

/// `TileID.Sets.Mud`.
fn is_mud(tile_type: u16) -> bool {
    matches!(tile_type, 59 | 60 | 661 | 662)
}

fn place_small_pile(world: &mut World, i: i32, j: i32, pile_style: i32, pile_size: i32, ty: u16) {
    let frame_y = (pile_size * 18) as i16;
    let mut frame_x = (pile_style * 18) as i16;
    if any_lava(world, i, j) {
        return;
    }
    if pile_size == 1 {
        frame_x = (pile_style * 36) as i16;
        let mut flag = solid_tile2(world, i, j + 1)
            && solid_tile2(world, i + 1, j + 1)
            && !active(world, i, j)
            && !active(world, i + 1, j);
        if flag
            && ty == SMALL_PILES
            && (invalid_tile_for_piles_or_speleothems(world, i, j + 1)
                || invalid_tile_for_piles_or_speleothems(world, i + 1, j + 1))
        {
            flag = false;
        }
        if flag {
            for (x, fx) in [(i, frame_x), (i + 1, frame_x + 18)] {
                if let Some(tile) = world.tiles.get_mut(x, j) {
                    tile.active = true;
                    tile.tile_type = ty;
                }
                world.tiles.set_frame(x, j, fx, frame_y);
            }
        }
    } else if solid_tile2(world, i, j + 1) && !active(world, i, j) {
        if let Some(tile) = world.tiles.get_mut(i, j) {
            tile.active = true;
            tile.tile_type = ty;
        }
        world.tiles.set_frame(i, j, frame_x, frame_y);
    }
}

/// `WorldGen.PlacePot` for type 28.
fn place_pot(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, style: i32) -> bool {
    let mut flag = true;
    for i in x..x + 2 {
        for j in y - 1..y + 1 {
            if active(world, i, j) {
                flag = false;
            }
        }
        let ground = world.tiles.get(i, y + 1);
        if !ground.is_some_and(|tile| {
            tile.active
                && !world.tiles.in_active(i, y + 1)
                && !world.tiles.half_brick(i, y + 1)
                && world.tiles.slope(i, y + 1) == 0
                && solid(world, tile.tile_type)
        }) {
            flag = false;
        }
    }
    if !flag {
        return false;
    }
    let num = rng.next_below(3) * 36;
    for k in 0..2 {
        for l in -1..1 {
            let num2 = k * 18 + num;
            let num3 = (l + 1) * 18;
            let (tx, ty) = (x + k, y + l);
            if let Some(tile) = world.tiles.get_mut(tx, ty) {
                tile.active = true;
                tile.tile_type = POTS;
            }
            world
                .tiles
                .set_frame(tx, ty, num2 as i16, (num3 + style * 36) as i16);
            world.tiles.set_half_brick(tx, ty, false);
        }
    }
    true
}

/// `WorldGen.PlaceChest` for the 2x2 chest, including the style frames.
fn place_chest(
    world: &mut World,
    x: i32,
    y: i32,
    ty: u16,
    style: i32,
    not_near_other_chests: bool,
) -> bool {
    let top = y - 1;
    if x < 5 || x + 2 > world.tiles.width - 5 || top < 5 || top + 2 > world.tiles.height - 5 {
        return false;
    }
    if !solid_tile(world, x, y + 1) || !solid_tile(world, x + 1, y + 1) {
        return false;
    }
    for k in 0..2 {
        for l in 0..2 {
            if active(world, x + k, top + l) {
                return false;
            }
        }
    }
    if not_near_other_chests && near_other_chests(world, x - 1, y - 1) {
        return false;
    }
    let frame_x = (36 * style) as i16;
    for k in 0..2 {
        for l in 0..2 {
            let (tx, py) = (x + k, top + l);
            if let Some(tile) = world.tiles.get_mut(tx, py) {
                tile.active = true;
                tile.tile_type = ty;
            }
            world
                .tiles
                .set_frame(tx, py, frame_x + k as i16 * 18, l as i16 * 18);
        }
    }
    true
}

/// `Chest.NearOtherChests`.
fn near_other_chests(world: &World, x: i32, y: i32) -> bool {
    for i in x - 25..x + 25 {
        for j in y - 8..y + 8 {
            if world
                .tiles
                .get(i, j)
                .is_some_and(|tile| tile.active && matches!(tile.tile_type, CHEST | 467))
            {
                return true;
            }
        }
    }
    false
}

fn is_dungeon(world: &World, x: i32, y: i32) -> bool {
    if (y as f64) < world.main_world_surface || y >= world.tiles.height {
        return false;
    }
    if x < 0 || x >= world.tiles.width {
        return false;
    }
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| DUNGEON_WALLS.contains(&tile.wall))
}

/// `WorldGen.AddBuriedChest` for the spider caves call
/// (`mainItemInChest = 939`, `notNearOtherChests = true`, `chestStyle = 15`).
fn add_buried_chest(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
    let max_y = world.tiles.height;
    for k in j..max_y - 10 {
        if any_shimmer(world, i, k) {
            return false;
        }
        if world
            .tiles
            .get(i, k)
            .is_some_and(|tile| tile.active && tile.tile_type == 231)
        {
            return false;
        }
        for n in i - 2..=i + 2 {
            for num6 in k - 2..=k + 2 {
                if world.tiles.in_world(n, num6, 100)
                    && world.tiles.get(n, num6).is_some_and(|tile| {
                        tile.active
                            && (boulder(tile.tile_type)
                                || tile.tile_type == 26
                                || tile.tile_type == 237)
                    })
                {
                    return false;
                }
            }
        }
        if !solid_tile(world, i, k) {
            continue;
        }
        let num7 = k;
        let flag9 = is_dungeon(world, i, k);
        if place_chest(world, i - 1, num7 - 1, CHEST, 15, true) {
            chest_item_rng(world, rng, num7, flag9);
            return true;
        }
        return false;
    }
    false
}

/// RNG-only tail of the chest item generation for `mainItemInChest = 939`.
/// The flags that select extra loot are all false on the normal seed.
fn chest_item_rng(world: &World, rng: &mut UnifiedRandom, num7: i32, flag9: bool) {
    let rock_layer = world.main_rock_layer;
    let max_y = world.tiles.height;
    if num7 as f64 <= rock_layer {
        if flag9 {
            rng.next_below(3);
            rng.next_below(8);
            rng.next_below(4);
        }
        rng.next_below(3);
        rng.next_below(5);
        if rng.next_below(3) == 0 {
            rng.next_range(50, 101);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(10);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(25);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(3);
        }
        if rng.next_below(3) > 0 {
            rng.next_below(9);
            rng.next_range(1, 3);
        }
        if rng.next_below(3) != 0 {
            rng.next_range(2, 5);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(11);
        }
        if rng.next_below(2) == 0 {
            rng.next_range(50, 90);
        }
    } else if num7 < max_y - 250 {
        if flag9 {
            rng.next_below(3);
            rng.next_below(8);
            rng.next_below(4);
        }
        rng.next_below(5);
        rng.next_below(3);
        if rng.next_below(4) == 0 {
            rng.next_below(26);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(8);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(26);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(3);
        }
        if rng.next_below(3) > 0 {
            rng.next_below(6);
            rng.next_range(1, 3);
        }
        if rng.next_below(3) > 1 {
            rng.next_below(6);
            rng.next_range(1, 3);
        }
        if rng.next_below(2) == 0 {
            rng.next_range(2, 5);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_range(15, 31);
        }
        if rng.next_below(2) == 0 {
            rng.next_range(1, 3);
        }
    } else {
        rng.next_below(3);
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(15);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(25);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(6);
        }
        if rng.next_below(4) > 0 {
            rng.next_below(8);
            rng.next_range(1, 3);
        }
        if rng.next_below(3) > 0 {
            rng.next_below(8);
            rng.next_range(1, 3);
        }
        if rng.next_below(3) == 0 {
            rng.next_range(1, 3);
            rng.next_below(2);
        }
        if rng.next_below(2) == 0 {
            rng.next_below(2);
            rng.next_below(15);
        }
        if rng.next_below(2) == 0 {
            rng.next_range(2, 5);
        }
    }
    if flag9 {
        rng.next_below(8);
    }
    if rng.next_below(12) == 0 {
        rng.next_below(14);
    }
}

/// `WorldGen.PlaceTight(x, y, spiders: true)`.
fn place_tight(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    if !world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
        && !world
            .tiles
            .get(x, y)
            .is_some_and(|tile| tile.active && tile.tile_type == 231)
    {
        let prefer_small = rng.next_below(2) == 0;
        let variation = rng.next_below(3);
        place_unchecked_stalactite(world, rng, x, y, prefer_small, variation, true);
        if world
            .tiles
            .get(x, y)
            .is_some_and(|tile| tile.active && tile.tile_type == STALACTITE)
        {
            check_stalactite(world, rng, x, y);
        }
    }
}

fn place_unchecked_stalactite(
    world: &mut World,
    _rng: &mut UnifiedRandom,
    x: i32,
    y: i32,
    _prefer_small: bool,
    variation: i32,
    spiders: bool,
) {
    let variation = variation.clamp(0, 2);
    if !solid_tile(world, x, y - 1) || active(world, x, y) || active(world, x, y + 1) {
        return;
    }
    if spiders {
        let num = (108 + variation * 18) as i16;
        if let Some(tile) = world.tiles.get_mut(x, y) {
            tile.active = true;
            tile.tile_type = STALACTITE;
        }
        world.tiles.set_frame(x, y, num, 0);
        world.tiles.set_slope(x, y, 0);
        if let Some(tile) = world.tiles.get_mut(x, y + 1) {
            tile.active = true;
            tile.tile_type = STALACTITE;
        }
        world.tiles.set_frame(x, y + 1, num, 18);
        world.tiles.set_slope(x, y + 1, 0);
    }
}

fn written_stalactite_style(frame_x: i32) -> Option<i32> {
    match frame_x / 54 {
        0 => Some(7),
        1 => Some(0),
        2 => Some(11),
        3 => Some(12),
        4 => Some(1),
        5 => Some(2),
        6 => Some(3),
        7 => Some(4),
        8 => Some(5),
        9 => Some(6),
        10 => Some(8),
        11 => Some(9),
        12 => Some(10),
        _ => None,
    }
}

fn desired_stalactite_style_at(
    world: &World,
    x: i32,
    j: i32,
    frame_y: i16,
) -> Option<(i32, i32, i32)> {
    let mut y = j;
    let num;
    let height;
    let parent;
    if frame_y == 72 {
        num = 0;
        height = 1;
        parent = world.tiles.get(x, y - 1)?.tile_type;
    } else if frame_y == 90 {
        num = 1;
        height = 1;
        parent = world.tiles.get(x, y + 1)?.tile_type;
    } else if frame_y >= 36 {
        if frame_y == 54 {
            y -= 1;
        }
        num = 4;
        height = 2;
        parent = world.tiles.get(x, y + 2)?.tile_type;
    } else {
        if frame_y == 18 {
            y -= 1;
        }
        num = 3;
        height = 2;
        parent = world.tiles.get(x, y - 1)?.tile_type;
    }
    let desired = if parent == DIRT || is_moss(parent) {
        if num == 3
            && world
                .tiles
                .get(x, j)
                .is_some_and(|tile| tile.wall == SPIDER_WALL)
        {
            11
        } else {
            0
        }
    } else {
        match parent {
            200 => 10,
            164 => 8,
            163 => 9,
            117 | 402 | 403 => 1,
            25 | 398 | 400 => 2,
            203 | 399 | 401 => 3,
            396 | 397 => 4,
            367 => 6,
            368 => 5,
            147 | 161 => 7,
            _ => {
                if (num == 0 || num == 1) && parent == 225 {
                    12
                } else {
                    return None;
                }
            }
        }
    };
    Some((desired, height, y))
}

fn update_stalactite_style(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) -> bool {
    if world.tiles.get(x, j).is_none() {
        return true;
    }
    let frame_y = world.tiles.frame_y(x, j);
    let frame_x = i32::from(world.tiles.frame_x(x, j));
    let Some(style) = written_stalactite_style(frame_x) else {
        return false;
    };
    let Some((desired, height, y)) = desired_stalactite_style_at(world, x, j, frame_y) else {
        return false;
    };
    if style != desired {
        let mut num = rng.next_below(3) * 18;
        num += match desired {
            0 => 54,
            1 => 216,
            2 => 270,
            3 => 324,
            4 => 378,
            5 => 432,
            6 => 486,
            7 => 0,
            8 => 540,
            9 => 594,
            10 => 648,
            11 => 108,
            12 => 162,
            _ => 0,
        };
        for i in y..y + height {
            if world.tiles.get(x, i).is_some() {
                let fy = world.tiles.frame_y(x, i);
                world.tiles.set_frame(x, i, num as i16, fy);
            }
        }
    }
    true
}

/// `WorldGen.CheckStalactite`.
fn check_stalactite(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
    if world.tiles.get(x, j).is_none() {
        return;
    }
    let frame_y = world.tiles.frame_y(x, j);
    let mut num = j;
    if frame_y == 72 {
        let mut flag = !solid_tile(world, x, num - 1);
        if !flag && !update_stalactite_style(world, rng, x, num) {
            flag = true;
        }
        if flag
            && world
                .tiles
                .get(x, num)
                .is_some_and(|tile| tile.tile_type == STALACTITE)
        {
            kill_tile(world, rng, x, num);
        }
        return;
    }
    if frame_y == 90 {
        let mut flag = !solid_tile(world, x, num + 1);
        if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 1) {
            flag = true;
        }
        if !flag && !update_stalactite_style(world, rng, x, num) {
            flag = true;
        }
        if flag
            && world
                .tiles
                .get(x, num)
                .is_some_and(|tile| tile.tile_type == STALACTITE)
        {
            kill_tile(world, rng, x, num);
        }
        return;
    }
    if frame_y >= 36 {
        if frame_y == 54 {
            num -= 1;
        }
        let mut flag = !solid_tile(world, x, num + 2);
        if !world.tiles.get(x, num).is_some_and(|tile| tile.active)
            || !world.tiles.get(x, num + 1).is_some_and(|tile| tile.active)
            || world.tiles.get(x, num + 1).unwrap().tile_type
                != world.tiles.get(x, num).unwrap().tile_type
        {
            flag = true;
        }
        if world.tiles.frame_x(x, num) != world.tiles.frame_x(x, num + 1) {
            flag = true;
        }
        if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 2) {
            flag = true;
        }
        if !flag && !update_stalactite_style(world, rng, x, num) {
            flag = true;
        }
        if flag {
            if world
                .tiles
                .get(x, num)
                .is_some_and(|tile| tile.tile_type == STALACTITE)
            {
                kill_tile(world, rng, x, num);
            }
            if world
                .tiles
                .get(x, num + 1)
                .is_some_and(|tile| tile.tile_type == STALACTITE)
            {
                kill_tile(world, rng, x, num + 1);
            }
        }
        return;
    }
    if frame_y == 18 {
        num -= 1;
    }
    let mut flag = !solid_tile(world, x, num - 1);
    if !world.tiles.get(x, num).is_some_and(|tile| tile.active)
        || !world.tiles.get(x, num + 1).is_some_and(|tile| tile.active)
        || world.tiles.get(x, num + 1).unwrap().tile_type
            != world.tiles.get(x, num).unwrap().tile_type
    {
        flag = true;
    }
    if world.tiles.frame_x(x, num) != world.tiles.frame_x(x, num + 1) {
        flag = true;
    }
    if !flag && !update_stalactite_style(world, rng, x, num) {
        flag = true;
    }
    if flag {
        if world
            .tiles
            .get(x, num)
            .is_some_and(|tile| tile.tile_type == STALACTITE)
        {
            kill_tile(world, rng, x, num);
        }
        if world
            .tiles
            .get(x, num + 1)
            .is_some_and(|tile| tile.tile_type == STALACTITE)
        {
            kill_tile(world, rng, x, num + 1);
        }
    }
}

fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    for dx in -1..=1 {
        for dy in -1..=1 {
            frame_tile(world, rng, x + dx, y + dy);
        }
    }
}

fn frame_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    if x <= 5 || y <= 5 || x >= world.tiles.width - 5 || y >= world.tiles.height - 5 {
        return;
    }
    let Some(tile) = world.tiles.get(x, y).copied() else {
        return;
    };
    if !tile.active {
        world.tiles.set_half_brick(x, y, false);
        world.tiles.set_slope(x, y, 0);
        return;
    }
    match tile.tile_type {
        STALACTITE => check_stalactite(world, rng, x, y),
        LARGE_PILES2 => check_3x2_187(world, rng, x, y),
        _ => {}
    }
}

/// `WorldGen.PlaceTile(x, y, 187, style: 9 + Next(5))`.
fn place_tile_187(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, style: i32) {
    if world
        .tiles
        .get(x, y)
        .is_some_and(|tile| tile.active && tile.tile_type == 488)
    {
        return;
    }
    if x < 0 || y < 0 || x >= world.tiles.width || y >= world.tiles.height {
        return;
    }
    clear_place_target(world, x, y);
    place_3x2(world, x, y, style);
    square_tile_frame(world, rng, x, y);
}

/// `WorldGen.Spread.Spider`.
fn spread_spider(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    if !in_world(world, x, y, 0) {
        return;
    }
    let max_y = world.tiles.height;
    let underworld_layer = max_y - 200;
    let world_surface = world.main_world_surface;
    let mut seen = HashSet::new();
    let mut current = VecDeque::new();
    current.push_back((x, y));

    while !current.is_empty() {
        let mut next = Vec::new();
        while let Some((ix, iy)) = current.pop_front() {
            if !in_world(world, ix, iy, 1) {
                continue;
            }
            let tr1 = rng.next_below(5);
            if iy >= underworld_layer - tr1 {
                continue;
            }
            let tr2 = rng.next_below(5);
            if (iy as f64) < world_surface + tr2 as f64 {
                continue;
            }
            seen.insert((ix, iy));
            let solid_here = solid_tile(world, ix, iy);
            if solid_here || world.tiles.get(ix, iy).is_some_and(|tile| tile.wall != 0) {
                if world
                    .tiles
                    .get(ix, iy)
                    .is_some_and(|tile| tile.active && tile.wall == 0)
                {
                    world.tiles.get_mut(ix, iy).unwrap().wall = SPIDER_WALL;
                }
                continue;
            }
            world.tiles.get_mut(ix, iy).unwrap().wall = SPIDER_WALL;
            square_wall_frame(world, rng, ix, iy);
            if !world.tiles.get(ix, iy).unwrap().active {
                if let Some(tile) = world.tiles.get_mut(ix, iy) {
                    tile.liquid = 0;
                }
                set_liquid_type(world, ix, iy, 0);
                if solid_tile(world, ix, iy + 1) && rng.next_below(3) == 0 {
                    if rng.next_below(15) == 0 {
                        add_buried_chest(world, rng, ix, iy);
                    } else {
                        let style = rng.next_range(19, 21);
                        place_pot(world, rng, ix, iy, style);
                    }
                }
                if !world.tiles.get(ix, iy).unwrap().active {
                    let above = solid_tile(world, ix, iy - 1);
                    if above {
                        let r3b = rng.next_below(3);
                        if r3b == 0 {
                            place_tight(world, rng, ix, iy);
                        } else if solid_tile(world, ix, iy + 1) {
                            let style = 9 + rng.next_range(0, 5);
                            place_tile_187(world, rng, ix, iy, style);
                            let r3c = rng.next_below(3);
                            if r3c == 0 {
                                if !world.tiles.get(ix, iy).unwrap().active {
                                    let pile_style = 34 + rng.next_range(0, 4);
                                    place_small_pile(world, ix, iy, pile_style, 1, SMALL_PILES);
                                }
                                if !world.tiles.get(ix, iy).unwrap().active {
                                    let pile_style = 48 + rng.next_range(0, 6);
                                    place_small_pile(world, ix, iy, pile_style, 0, SMALL_PILES);
                                }
                            }
                        }
                    } else if solid_tile(world, ix, iy + 1) {
                        let style = 9 + rng.next_range(0, 5);
                        place_tile_187(world, rng, ix, iy, style);
                        let r3c = rng.next_below(3);
                        if r3c == 0 {
                            if !world.tiles.get(ix, iy).unwrap().active {
                                let pile_style = 34 + rng.next_range(0, 4);
                                place_small_pile(world, ix, iy, pile_style, 1, SMALL_PILES);
                            }
                            if !world.tiles.get(ix, iy).unwrap().active {
                                let pile_style = 48 + rng.next_range(0, 6);
                                place_small_pile(world, ix, iy, pile_style, 0, SMALL_PILES);
                            }
                        }
                    }
                }
            }
            for (nx, ny) in [(ix - 1, iy), (ix + 1, iy), (ix, iy - 1), (ix, iy + 1)] {
                if !seen.contains(&(nx, ny)) {
                    next.push((nx, ny));
                }
            }
        }
        current = next.into();
    }
}

/// The `GenPassNameID.SpiderCaves` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let num = max_x / 2;
    let num2 = (f64::from(max_x) * 0.005) as i32;
    let num3 = 500;
    let num4 = 3500;

    for i in 0..num2 {
        let _progress = (i as f64) / (f64::from(max_x) * 0.005);
        let mut num5 = 0;
        let mut x = rng.next_range(200, max_x - 200);
        let mut y = rng.next_range(
            ((world.main_world_surface + world.main_rock_layer) / 2.0) as i32,
            max_y - 230,
        );
        let (mut count, _) = count_tiles(world, x, y);
        while (count >= num4 || count < num3) && num5 < num {
            num5 += 1;
            x = rng.next_range(200, max_x - 200);
            y = rng.next_range((world.main_rock_layer as i32) + 30, max_y - 230);
            let result = count_tiles(world, x, y);
            count = result.0;
            if result.1 > 1 {
                count = 0;
            }
        }
        if num5 < num {
            spread_spider(world, rng, x, y);
        }
    }
}
