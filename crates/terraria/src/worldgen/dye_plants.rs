//! Pass 84: `DyePlants`.
//!
//! Ports the inline `GenPassNameID.DyePlants` callback and the helpers it
//! reaches on a normal seed: `WorldGen.plantDye` (non-exotic), the `PlaceTile`
//! paths for dye plants (`227`), glow tulips (`656`) and chillet eggs (`752`),
//! `MatureTheHerbPlants`, `GrowGlowTulips` and `PlaceChilletEggs`.
//!
//! Frame-important neighbours are framed through `SquareTileFrame`; the only
//! checks this pass can reach are `CheckDye` and `Check1x1`. Block cosmetics
//! are skipped, matching `WorldGen.generatingWorld`.

use super::World;
use crate::placement::{is_cut, is_frame_important};
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const DYE_PLANT: u16 = 227;
const GLOW_TULIP: u16 = 656;
const CHILLET_EGG: u16 = 752;
const HERB: u16 = 82;
const HERB_BLOOM: u16 = 83;
const HERB_MATURE: u16 = 84;
const TILE_COUNT: u16 = 754;

/// `Main.tileTable` true indices.
const TABLE_TILES: [u16; 62] = [
    280, 275, 276, 277, 278, 279, 281, 605, 604, 603, 602, 601, 599, 600, 612, 611, 610, 609, 608,
    606, 607, 558, 554, 553, 551, 550, 542, 413, 309, 297, 296, 645, 643, 644, 632, 640, 559, 414,
    359, 358, 285, 286, 582, 555, 538, 533, 532, 394, 393, 392, 391, 339, 310, 299, 298, 629, 619,
    556, 544, 364, 363, 362,
];

/// `TileID.Sets.Boulders`.
const BOULDERS: [u16; 10] = [138, 484, 664, 665, 711, 712, 713, 714, 715, 716];

/// `TileID.Sets.Conversion.Grass`.
const GRASS: [i32; 6] = [2, 23, 199, 109, 477, 492];
/// `TileID.Sets.Conversion.Stone`.
const STONE: [i32; 4] = [1, 25, 117, 203];
/// `Main.tileMoss`.
const MOSS: [u16; 11] = [179, 381, 534, 536, 539, 625, 627, 180, 181, 182, 183];
/// `TileID.Sets.Platforms`.
const PLATFORMS: [u16; 7] = [19, 427, 435, 436, 437, 438, 439];
/// `TileID.Sets.IsVine`.
const IS_VINE: [u16; 8] = [52, 382, 62, 115, 205, 528, 636, 638];

fn tile(world: &World, x: i32, y: i32) -> Option<crate::world::Tile> {
    world.tiles.get(x, y).copied()
}

fn active(world: &World, x: i32, y: i32) -> bool {
    tile(world, x, y).is_some_and(|t| t.active)
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|t| t.active && !world.tiles.in_active(x, y))
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
    tile(world, x, y).map_or(0, |t| t.tile_type)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
    tile(world, x, y).map_or(0, |t| t.liquid)
}

fn liquid_type(world: &World, x: i32, y: i32) -> u8 {
    tile(world, x, y).map_or(0, |t| t.liquid_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
    tile(world, x, y).map_or(0, |t| t.wall)
}

fn slope(world: &World, x: i32, y: i32) -> u8 {
    world.tiles.slope(x, y)
}

fn top_slope(world: &World, x: i32, y: i32) -> bool {
    matches!(slope(world, x, y), 1 | 2)
}

fn solid_top(tile_type: u16) -> bool {
    tile_traits::SOLID_TOP
        .get(tile_type as usize)
        .copied()
        .unwrap_or(false)
}

fn is_table(tile_type: u16) -> bool {
    TABLE_TILES.contains(&tile_type)
}

fn is_boulder(tile_type: u16) -> bool {
    BOULDERS.contains(&tile_type)
}

fn clamp(value: i32, min: i32, max: i32) -> i32 {
    value.clamp(min, max)
}

fn in_world(world: &World, x: i32, y: i32, fluff: i32) -> bool {
    world.tiles.in_world(x, y, fluff)
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    tile(world, x, y).is_some_and(|t| {
        t.active
            && world.is_solid(t.tile_type)
            && !solid_top(t.tile_type)
            && !world.tiles.half_brick(x, y)
            && world.tiles.slope(x, y) == 0
            && !world.tiles.in_active(x, y)
    })
}

/// `WorldGen.SolidTile2(Tile)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
    tile(world, x, y).is_some_and(|t| {
        t.active
            && world.is_solid(t.tile_type)
            && world.tiles.slope(x, y) == 0
            && !world.tiles.half_brick(x, y)
            && !world.tiles.in_active(x, y)
    })
}

/// `WorldGen.PlatformProperTopFrame` with `PlatformFrameWidth() == 18`.
fn platform_proper_top_frame(frame_x: i16) -> bool {
    let num = i32::from(frame_x) / 18;
    if (num < 0 || num > 7) && (num < 12 || num > 16) {
        return num >= 25 && num <= 26;
    }
    true
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
    if !in_world(world, x, y, 0) {
        return true;
    }
    let Some(t) = tile(world, x, y) else {
        return true;
    };
    t.active
        && (world.is_solid(t.tile_type) || solid_top(t.tile_type))
        && (!top_slope(world, x, y)
            || (PLATFORMS.contains(&t.tile_type)
                && platform_proper_top_frame(world.tiles.frame_x(x, y))))
        && !world.tiles.half_brick(x, y)
        && !world.tiles.in_active(x, y)
}

/// `WorldGen.HasValidGroundForGlowTulipBelowSpot` and
/// `WorldGen.HasValidGroundForChilletEggBelowSpot`.
fn has_valid_ground_below_spot(world: &World, x: i32, y: i32) -> bool {
    if !in_world(world, x, y, 2) {
        return false;
    }
    let Some(below) = tile(world, x, y + 1) else {
        return false;
    };
    if !below.active {
        return false;
    }
    let kind = i32::from(below.tile_type);
    if below.tile_type != 0
        && below.tile_type != 70
        && below.tile_type != 633
        && below.tile_type != 59
        && below.tile_type != 225
        && !GRASS.contains(&kind)
        && !STONE.contains(&kind)
        && !MOSS.contains(&below.tile_type)
    {
        return false;
    }
    solid_tile_allow_bottom_slope(world, x, y + 1)
}

fn no_nearby_glow_tulips(world: &World, i: i32, j: i32) -> bool {
    let x0 = clamp(i - 120, 10, world.tiles.width - 1 - 10);
    let x1 = clamp(i + 120, 10, world.tiles.width - 1 - 10);
    let y0 = clamp(j - 120, 10, world.tiles.height - 1 - 10);
    let y1 = clamp(j + 120, 10, world.tiles.height - 1 - 10);
    for x in x0..=x1 {
        for y in y0..=y1 {
            if tile(world, x, y).is_some_and(|t| t.active && t.tile_type == GLOW_TULIP) {
                return false;
            }
        }
    }
    true
}

fn no_nearby_chillet_eggs(world: &World, i: i32, j: i32) -> bool {
    let x0 = clamp(i - 20, 10, world.tiles.width - 1 - 10);
    let x1 = clamp(i + 20, 10, world.tiles.width - 1 - 10);
    let y0 = clamp(j - 20, 10, world.tiles.height - 1 - 10);
    let y1 = clamp(j + 20, 10, world.tiles.height - 1 - 10);
    for x in x0..=x1 {
        for y in y0..=y1 {
            if tile(world, x, y).is_some_and(|t| t.active && t.tile_type == CHILLET_EGG) {
                return false;
            }
        }
    }
    true
}

fn try_growing_glow_tulip(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
    for _ in 0..5 {
        let num2 = rng.next_range((i - 10).max(10), (i + 10).min(world.tiles.width - 10));
        let num3 = rng.next_range((j - 10).max(10), (j + 10).min(world.tiles.height - 10));
        if !has_valid_ground_below_spot(world, num2, num3)
            || !no_nearby_glow_tulips(world, num2, num3)
        {
            continue;
        }
        place_tile(world, rng, num2, num3, GLOW_TULIP, 0);
        if tile(world, num2, num3).is_some_and(|t| t.active && t.tile_type == GLOW_TULIP) {
            return true;
        }
    }
    false
}

fn try_placing_chillet_egg(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
    for _ in 0..5 {
        let num2 = rng.next_range((i - 10).max(10), (i + 10).min(world.tiles.width - 10));
        let num3 = rng.next_range((j - 10).max(10), (j + 10).min(world.tiles.height - 10));
        if !has_valid_ground_below_spot(world, num2, num3)
            || !no_nearby_chillet_eggs(world, num2, num3)
        {
            continue;
        }
        place_tile(world, rng, num2, num3, CHILLET_EGG, 0);
        if tile(world, num2, num3).is_some_and(|t| t.active && t.tile_type == CHILLET_EGG) {
            return true;
        }
    }
    false
}

fn grow_glow_tulips(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let num = if max_x > 4200 {
        if max_x <= 6400 {
            1
        } else {
            2
        }
    } else {
        0
    };
    let num2 = 100;
    let num3 = 300;
    let num4 = match num {
        1 => 4,
        2 => 6,
        _ => 2,
    };
    let mut num5 = 0;
    let mut num6 = 10000;
    let num7 = 7500;
    while num5 < num4 {
        num6 -= 1;
        if num6 <= 0 {
            break;
        }
        let i = if num5 >= num4 / 2 && (num6 <= num7 || rng.next_below(2) != 0) {
            rng.next_range(max_x - num3, max_x - num2)
        } else {
            rng.next_range(num2, num3)
        };
        let j = rng.next_range(world.main_world_surface as i32, world.tiles.height - 200);
        if try_growing_glow_tulip(world, rng, i, j) {
            num5 += 1;
        }
    }
}

fn place_chillet_eggs(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let world_size = if max_x <= 4200 {
        0
    } else if max_x <= 6400 {
        1
    } else {
        2
    };
    let num = 100;
    let num2 = match world_size {
        1 => 9,
        2 => 12,
        _ => 6,
    };
    let mut num3 = 0;
    let mut num4 = 10000;
    while num3 < num2 {
        num4 -= 1;
        if num4 <= 0 {
            break;
        }
        let i = rng.next_range(num, max_x - num);
        let j = rng.next_range(world.main_rock_layer as i32, world.tiles.height - 200);
        if try_placing_chillet_egg(world, rng, i, j) {
            num3 += 1;
        }
    }
}

fn mature_the_herb_plants(world: &mut World, rng: &mut UnifiedRandom) {
    for i in 10..world.tiles.width - 10 {
        for j in 10..world.tiles.height - 10 {
            if f64::from(j) > world.main_rock_layer
                && matches!(tile_type(world, i, j + 1), 59 | 0)
                && solid_tile(world, i, j + 1)
                && !active(world, i, j)
                && liquid(world, i, j) == 0
                && rng.next_below(25) == 0
            {
                let t = world.tiles.get_mut(i, j).expect("herb target");
                t.active = true;
                t.tile_type = HERB;
                world.tiles.set_frame(i, j, 36, 0);
            }
            if tile_type(world, i, j) == HERB && rng.next_below(3) == 0 {
                world.tiles.get_mut(i, j).expect("herb target").tile_type = HERB_BLOOM;
                if world.tiles.frame_x(i, j) == 36 && rng.next_below(2) == 0 {
                    world.tiles.get_mut(i, j).expect("herb target").tile_type = HERB_MATURE;
                }
                if world.tiles.frame_x(i, j) == 108 && rng.next_below(3) == 0 {
                    world.tiles.get_mut(i, j).expect("herb target").tile_type = HERB_MATURE;
                }
            }
        }
    }
}

fn clear_tile(world: &mut World, x: i32, y: i32) {
    let t = world.tiles.get_mut(x, y).expect("in-world target");
    t.tile_type = 0;
    t.active = false;
    world.tiles.set_frame(x, y, 0, 0);
    world.tiles.set_slope(x, y, 0);
    world.tiles.set_half_brick(x, y, false);
}

fn resets_half_brick_placement_attempt(tile_type: u16) -> bool {
    !matches!(
        tile_type,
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
}

fn breakable_when_placing(tile_type: u16) -> bool {
    matches!(
        tile_type,
        324 | 186 | 187 | 185 | 165 | 530 | 233 | 227 | 485 | 81 | 624
    )
}

fn place_dye(world: &mut World, x: i32, y: i32, style: i32) {
    let mut flag = false;
    if tile(world, x, y + 1).is_none() || tile(world, x, y - 1).is_none() {
        return;
    }
    if style == 7 {
        if active(world, x, y + 1)
            && !matches!(
                tile_type(world, x, y + 1),
                3 | 51 | 697 | 61 | 703 | 73 | 74 | 184
            )
        {
            return;
        }
        if solid_tile(world, x, y - 1) && !active(world, x, y + 1) {
            flag = true;
        }
    } else {
        if active(world, x, y - 1)
            && !matches!(
                tile_type(world, x, y - 1),
                3 | 51 | 697 | 61 | 703 | 73 | 74 | 184
            )
        {
            return;
        }
        if style == 6 {
            if nactive(world, x, y + 1)
                && tile_type(world, x, y + 1) == 80
                && !active(world, x - 1, y + 1)
                && !active(world, x + 1, y + 1)
            {
                flag = true;
            }
        } else if solid_tile(world, x, y + 1) && !active(world, x, y - 1) {
            match style {
                5 => {
                    if liquid(world, x, y) == 255
                        && liquid_type(world, x, y) != 1
                        && liquid_type(world, x, y) != 2
                        && liquid_type(world, x, y) != 3
                    {
                        flag = true;
                    }
                }
                8..=11 => flag = true,
                _ => {
                    if liquid(world, x, y) == 0 {
                        if style == 3 || style == 4 {
                            if wall(world, x, y) == 0 {
                                flag = true;
                            }
                        } else {
                            flag = true;
                        }
                    }
                }
            }
        }
    }
    if flag {
        let t = world.tiles.get_mut(x, y).expect("dye target");
        t.tile_type = DYE_PLANT;
        t.active = true;
        world.tiles.set_half_brick(x, y, false);
        world.tiles.set_slope(x, y, 0);
        world.tiles.set_frame(x, y, (34 * style) as i16, 0);
    }
}

fn place_2x2(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
    let width = world.tiles.width;
    let height = world.tiles.height;
    if x < 5 || x > width - 5 || y < 5 || y > height - 5 {
        return;
    }
    for i in x - 1..x + 1 {
        for j in y - 1..y + 1 {
            if active(world, i, j) || (tile_type == 98 && liquid(world, i, j) > 0) {
                return;
            }
        }
        let Some(below) = tile(world, i, y + 1) else {
            return;
        };
        if !below.active
            || world.tiles.in_active(i, y + 1)
            || (!solid_tile2(world, i, y + 1) && !is_table(below.tile_type))
        {
            return;
        }
    }
    let left = x - 1;
    let top = y - 1;
    let num = 36;
    for k in 0..2 {
        for l in 0..2 {
            let tx = left + k;
            let ty = top + l;
            let t = world.tiles.get_mut(tx, ty).expect("2x2 target");
            t.active = true;
            t.tile_type = tile_type;
            world
                .tiles
                .set_frame(tx, ty, (k * 18) as i16, (style * num + l * 18) as i16);
        }
    }
}

fn place_tile(
    world: &mut World,
    rng: &mut UnifiedRandom,
    i: i32,
    j: i32,
    kind: u16,
    style: i32,
) -> bool {
    if active(world, i, j) && tile_type(world, i, j) == 488 {
        return false;
    }
    if kind >= TILE_COUNT || !in_world(world, i, j, 0) {
        return false;
    }
    if kind == GLOW_TULIP && liquid(world, i, j) > 0 {
        return false;
    }
    let target_active = active(world, i, j);
    if !target_active {
        clear_tile(world, i, j);
    } else if resets_half_brick_placement_attempt(kind)
        && !is_frame_important(tile_type(world, i, j))
    {
        world.tiles.set_half_brick(i, j, false);
        world.tiles.set_frame(i, j, 0, 0);
    }
    match kind {
        DYE_PLANT => {
            place_dye(world, i, j, style);
            square_tile_frame(world, rng, i, j);
        }
        GLOW_TULIP => {
            if (!target_active
                || is_cut(tile_type(world, i, j))
                || breakable_when_placing(tile_type(world, i, j)))
                && has_valid_ground_below_spot(world, i, j)
            {
                let t = world.tiles.get_mut(i, j).expect("glow tulip target");
                t.active = true;
                t.tile_type = GLOW_TULIP;
                world.tiles.set_half_brick(i, j, false);
                world.tiles.set_slope(i, j, 0);
                world.tiles.set_frame(i, j, 0, 0);
            }
        }
        CHILLET_EGG => place_2x2(world, i, j, CHILLET_EGG, style),
        _ => return false,
    }
    let result = active(world, i, j);
    if result {
        square_tile_frame(world, rng, i, j);
    }
    result
}

/// `WorldGen.CheckCactus`.
fn check_cactus(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
    let mut num = j;
    let mut num2 = i;
    while tile(world, num2, num).is_some_and(|t| t.active && t.tile_type == 80) {
        num += 1;
        let Some(above) = tile(world, num2, num) else {
            return false;
        };
        if !above.active || above.tile_type != 80 {
            if tile(world, num2 - 1, num).is_some_and(|t| t.active && t.tile_type == 80)
                && tile(world, num2 - 1, num - 1).is_some_and(|t| t.active && t.tile_type == 80)
                && num2 >= i
            {
                num2 -= 1;
            }
            if tile(world, num2 + 1, num).is_some_and(|t| t.active && t.tile_type == 80)
                && tile(world, num2 + 1, num - 1).is_some_and(|t| t.active && t.tile_type == 80)
                && num2 <= i
            {
                num2 += 1;
            }
        }
    }
    if !nactive(world, num2, num)
        || world.tiles.half_brick(num2, num)
        || slope(world, num2, num) != 0
        || !matches!(tile_type(world, num2, num), 53 | 112 | 116 | 234)
    {
        kill_tile(world, rng, i, j);
        return true;
    }
    if i != num2 {
        if !tile(world, i, j + 1).is_some_and(|t| t.active && t.tile_type == 80)
            && !tile(world, i - 1, j).is_some_and(|t| t.active && t.tile_type == 80)
            && !tile(world, i + 1, j).is_some_and(|t| t.active && t.tile_type == 80)
        {
            kill_tile(world, rng, i, j);
            return true;
        }
    } else if !tile(world, i, j + 1)
        .is_some_and(|t| t.active && matches!(t.tile_type, 80 | 53 | 112 | 116 | 234))
    {
        kill_tile(world, rng, i, j);
        return true;
    }
    false
}

/// `WorldGen.CheckVines`.
fn check_vines(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, kind: u16) -> bool {
    let Some(above) = tile(world, i, j - 1) else {
        return true;
    };
    let num = if above.active && !matches!(slope(world, i, j - 1), 3 | 4) {
        Some(above.tile_type)
    } else {
        None
    };
    if num == Some(kind) {
        return true;
    }
    let num2 = matches!(num, Some(60 | 226 | 62));
    let num3 = matches!(num, Some(109 | 115 | 492));
    let flag = matches!(num, Some(23 | 636 | 661));
    let flag2 = matches!(num, Some(199 | 205 | 662));
    let flag3 = matches!(num, Some(2 | 52 | 477));
    let flag4 = num == Some(382);
    let num4 = matches!(num, Some(70 | 528));
    let num5 = matches!(num, Some(633 | 638));
    let mut num6 = 0;
    if num5 {
        num6 = 638;
    }
    if num4 {
        num6 = 528;
    }
    if num3 {
        num6 = 115;
    }
    if num2 {
        num6 = 62;
    }
    if flag {
        num6 = 636;
    }
    if flag2 {
        num6 = 205;
    }
    if flag3 && kind != 382 {
        num6 = 52;
    }
    if flag4 {
        num6 = 382;
    }
    if num6 != 0 && num6 != kind {
        world.tiles.get_mut(i, j).expect("vine").tile_type = num6;
        square_tile_frame(world, rng, i, j);
        return false;
    }
    let mut flag5 = num.is_none();
    if (kind == 52 || kind == 382) && !matches!(num, Some(2 | 477 | 192)) {
        flag5 = true;
    }
    if kind == 62 && !matches!(num, Some(60 | 384 | 226)) {
        flag5 = true;
    }
    if kind == 115 && !matches!(num, Some(109 | 492)) {
        flag5 = true;
    }
    if kind == 528 && num != Some(70) {
        flag5 = true;
    }
    if kind == 636 && !matches!(num, Some(23 | 661)) {
        flag5 = true;
    }
    if kind == 205 && !matches!(num, Some(199 | 662)) {
        flag5 = true;
    }
    if kind == 638 && num != Some(633) {
        flag5 = true;
    }
    if flag5 {
        kill_tile(world, rng, i, j);
        return false;
    }
    true
}

fn check_dye(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    let style = i32::from(world.tiles.frame_x(x, y)) / 34;
    match style {
        7 => {
            if !solid_tile(world, x, y - 1) {
                kill_tile(world, rng, x, y);
            }
        }
        6 => {
            if !nactive(world, x, y + 1) || tile_type(world, x, y + 1) != 80 {
                kill_tile(world, rng, x, y);
            }
        }
        _ => {
            if !solid_tile(world, x, y + 1) {
                kill_tile(world, rng, x, y);
            }
        }
    }
}

fn check_1x1(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    if tile(world, x, y + 1).is_none() {
        return;
    }
    if !solid_tile_allow_bottom_slope(world, x, y + 1) {
        kill_tile(world, rng, x, y);
        return;
    }
    if is_boulder(tile_type(world, x, y + 1)) {
        kill_tile(world, rng, x, y);
    }
}

fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    if !active(world, i, j) {
        return;
    }
    let t = world.tiles.get_mut(i, j).expect("in-world kill");
    t.active = false;
    t.tile_type = 0;
    world.tiles.set_half_brick(i, j, false);
    world.tiles.set_frame(i, j, -1, -1);
    world.tiles.set_in_active(i, j, false);
    square_tile_frame(world, rng, i, j);
}

fn tile_frame_important(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, kind: u16) {
    match kind {
        DYE_PLANT => check_dye(world, rng, i, j),
        GLOW_TULIP => check_1x1(world, rng, i, j),
        _ => {}
    }
}

fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    if i <= 5 || j <= 5 || i >= world.tiles.width - 5 || j >= world.tiles.height - 5 {
        return;
    }
    let Some(t) = tile(world, i, j) else {
        return;
    };
    if !t.active {
        world.tiles.set_half_brick(i, j, false);
        world.tiles.set_slope(i, j, 0);
    }
    if !t.active {
        return;
    }
    if is_frame_important(t.tile_type) {
        tile_frame_important(world, rng, i, j, t.tile_type);
        return;
    }
    if !world.is_solid(t.tile_type) {
        if t.tile_type == 80 && check_cactus(world, rng, i, j) {
            return;
        }
        if IS_VINE.contains(&t.tile_type) && !check_vines(world, rng, i, j, t.tile_type) {
            return;
        }
    }
}

fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    for x in i - 1..=i + 1 {
        for y in j - 1..=j + 1 {
            tile_frame(world, rng, x, y);
        }
    }
}

/// `WorldGen.plantDye(i, j)` on a normal seed (`exoticPlant == false`).
fn plant_dye(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    if !active(world, i, j)
        || i < 95
        || i > world.tiles.width - 95
        || j < 95
        || j > world.tiles.height - 95
    {
        return;
    }
    let num = 90;
    let world_surface = world.main_world_surface;
    let underworld_layer = world.tiles.height - 200;
    if (f64::from(j) < world_surface)
        && (!active(world, i, j - 1)
            || matches!(tile_type(world, i, j - 1), 3 | 51 | 61 | 73 | 74 | 184))
    {
        let x0 = clamp(i - num, 1, world.tiles.width - 1 - 1);
        let x1 = clamp(i + num, 1, world.tiles.width - 1 - 1);
        let y0 = clamp(j - num, 1, world.tiles.height - 1 - 1);
        let y1 = clamp(j + num, 1, world.tiles.height - 1 - 1);
        for x in x0..x1 {
            for y in y0..y1 {
                if active(world, x, y)
                    && tile_type(world, x, y) == DYE_PLANT
                    && world.tiles.frame_x(x, y) < 272
                {
                    return;
                }
            }
        }
        match tile_type(world, i, j) {
            2 | 109 => {
                let style = if rng.next_below(4) == 0 { 4 } else { 3 };
                place_tile(world, rng, i, j - 1, DYE_PLANT, style);
            }
            60 => {
                let style = if rng.next_below(2) == 0 { 2 } else { 4 };
                place_tile(world, rng, i, j - 1, DYE_PLANT, style);
            }
            53 => {
                if liquid(world, i, j - 1) == 255 && liquid(world, i, j - 2) == 255 {
                    place_tile(world, rng, i, j - 1, DYE_PLANT, 2);
                }
            }
            80 => {
                if !active(world, i - 1, j - 1) && !active(world, i + 1, j - 1) {
                    let mut flag = true;
                    for x in i - 5..=i + 5 {
                        for y in j - 5..=j + 15 {
                            if active(world, x, y) && matches!(tile_type(world, x, y), 112 | 234) {
                                flag = false;
                            }
                        }
                    }
                    if flag {
                        place_tile(world, rng, i, j - 1, DYE_PLANT, 6);
                    }
                }
            }
            _ => {}
        }
    }
    if (f64::from(j) < world_surface) || j >= underworld_layer {
        return;
    }
    if !active(world, i, j - 1) || matches!(tile_type(world, i, j - 1), 3 | 51 | 61 | 73 | 74 | 184)
    {
        let x0 = clamp(i - num, 1, world.tiles.width - 1 - 1);
        let x1 = clamp(i + num, 1, world.tiles.width - 1 - 1);
        let y0 = clamp(j - num, 1, world.tiles.height - 1 - 1);
        let y1 = clamp(j + num, 1, world.tiles.height - 1 - 1);
        for x in x0..x1 {
            for y in y0..y1 {
                if active(world, x, y)
                    && tile_type(world, x, y) == DYE_PLANT
                    && world.tiles.frame_x(x, y) < 272
                {
                    return;
                }
            }
        }
        match tile_type(world, i, j) {
            60 => {
                if rng.next_below(2) == 0 {
                    place_tile(world, rng, i, j - 1, DYE_PLANT, 2);
                } else if rng.next_below(2) == 0 {
                    place_tile(world, rng, i, j - 1, DYE_PLANT, 0);
                } else {
                    place_tile(world, rng, i, j - 1, DYE_PLANT, 1);
                }
            }
            0 | 1 | 59 => {
                let style = if rng.next_below(2) == 0 { 0 } else { 1 };
                place_tile(world, rng, i, j - 1, DYE_PLANT, style);
            }
            _ => {
                if liquid(world, i, j - 1) == 255 && liquid(world, i, j - 2) == 255 {
                    place_tile(world, rng, i, j - 1, DYE_PLANT, 5);
                }
            }
        }
    }
    if active(world, i, j + 1) {
        return;
    }
    for x in i - num..i + num {
        for y in j - num..j + num {
            if active(world, x, y) && tile_type(world, x, y) == DYE_PLANT {
                return;
            }
        }
    }
    if tile_type(world, i, j) == 0 {
        place_tile(world, rng, i, j + 1, DYE_PLANT, 7);
    }
}

/// The `GenPassNameID.DyePlants` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let underworld_layer = world.tiles.height - 200;
    for _ in 0..max_x {
        let x = rng.next_range(100, max_x - 100);
        let y = rng.next_range(100, underworld_layer);
        plant_dye(world, rng, x, y);
    }
    mature_the_herb_plants(world, rng);
    grow_glow_tulips(world, rng);
    place_chillet_eggs(world, rng);
}
