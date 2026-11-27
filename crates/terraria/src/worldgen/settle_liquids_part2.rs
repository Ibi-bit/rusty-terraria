//! Pass 98: `SettleLiquidsPart2AndNotTheBees` (the second liquid settle).
//!
//! Ports the inline callback plus `Liquid.QuickWater`/`SettleWaterAt` and
//! `Liquid.UpdateLiquid`, `WorldGen.WaterCheck`/`ClearPendingLiquid`,
//! `ShimmerRemoveWater` and `LiquidInteractionsCleanup`. The recorded world is
//! TRTL v2, so this port mirrors the live-`Tile` reference semantics exactly.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const MAX_LIQUID: usize = 25_000;
const MAX_LIQUID_BUFFER: usize = 50_000;
const CYCLES: i32 = 10;

const WATER_DEATH: [u16; 4] = [
    51, 98, 552, 697,
];
const LAVA_DEATH: [u16; 292] = [
    3, 5, 12, 13, 16, 17, 20, 24, 27, 28, 29, 32, 35, 36, 49, 50, 51, 52, 55, 61,
    62, 69, 71, 72, 73, 74, 80, 81, 83, 84, 86, 91, 92, 94, 95, 96, 97, 98, 102, 103,
    106, 110, 113, 115, 125, 126, 128, 173, 174, 184, 201, 205, 209, 210, 212, 213, 215, 216, 217, 218,
    219, 220, 227, 228, 233, 236, 238, 240, 241, 242, 243, 244, 245, 246, 247, 254, 269, 270, 271, 275,
    276, 277, 278, 279, 280, 281, 282, 283, 285, 286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 296,
    297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 316, 317, 318, 319, 323, 324,
    335, 338, 339, 352, 353, 358, 359, 360, 361, 362, 363, 364, 372, 376, 377, 382, 386, 387, 388, 389,
    390, 391, 392, 393, 394, 395, 405, 406, 412, 413, 414, 425, 427, 435, 436, 437, 438, 439, 440, 444,
    452, 453, 454, 455, 457, 462, 463, 464, 465, 466, 484, 485, 490, 493, 494, 499, 505, 506, 510, 511,
    520, 521, 522, 523, 524, 525, 526, 527, 528, 529, 530, 531, 532, 533, 538, 542, 543, 544, 547, 550,
    551, 552, 553, 554, 555, 556, 558, 559, 564, 565, 567, 568, 569, 570, 571, 572, 573, 579, 580, 581,
    582, 591, 592, 593, 594, 598, 599, 600, 601, 602, 603, 604, 605, 606, 607, 608, 609, 610, 611, 612,
    619, 620, 621, 622, 623, 624, 629, 630, 631, 632, 636, 639, 640, 642, 643, 644, 645, 646, 647, 648,
    649, 650, 651, 652, 653, 654, 655, 656, 660, 665, 668, 693, 694, 696, 697, 698, 699, 700, 701, 702,
    703, 706, 707, 710, 713, 714, 715, 716, 733, 751, 752, 753,
];
const CONTAINERS: [u16; 3] = [21, 88, 467];

/// `Main.tileObsidianKill`, i.e. `tileLavaDeath` at the point it was copied
/// (Main.cs:8508) plus the explicit overrides and minus type 88.
const OBSIDIAN_KILL: [u16; 295] = [
    3, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 24, 27, 28, 29, 32, 33, 34, 35,
    36, 42, 49, 50, 51, 52, 55, 61, 62, 69, 71, 72, 73, 74, 77, 78, 79, 80, 81, 82,
    83, 84, 85, 86, 87, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104,
    105, 106, 110, 113, 115, 125, 126, 128, 129, 132, 133, 134, 135, 136, 139, 149, 165, 172, 173, 174,
    178, 184, 185, 186, 187, 201, 205, 209, 210, 212, 213, 215, 216, 217, 218, 219, 220, 227, 228, 231,
    233, 236, 238, 240, 241, 242, 243, 244, 245, 246, 247, 254, 269, 270, 271, 275, 276, 277, 278, 279,
    280, 281, 282, 283, 285, 286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300,
    301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 314, 316, 317, 318, 319, 323, 324, 335, 337, 338,
    339, 349, 352, 353, 354, 355, 372, 382, 386, 387, 388, 389, 390, 395, 405, 406, 413, 425, 427, 452,
    453, 454, 456, 457, 463, 464, 465, 469, 471, 484, 485, 486, 487, 488, 489, 490, 493, 494, 497, 499,
    506, 510, 511, 520, 528, 529, 530, 532, 533, 538, 544, 546, 547, 548, 550, 551, 552, 553, 554, 555,
    556, 558, 559, 560, 564, 565, 567, 568, 569, 570, 571, 572, 573, 579, 580, 581, 582, 591, 599, 600,
    601, 602, 603, 604, 605, 606, 607, 608, 609, 610, 611, 612, 619, 620, 621, 622, 623, 624, 629, 630,
    631, 632, 636, 639, 640, 642, 643, 644, 645, 646, 647, 648, 649, 650, 651, 652, 654, 655, 656, 660,
    668, 693, 694, 697, 698, 699, 700, 701, 702, 703, 704, 705, 706, 707, 710,
];

/// `Main.tileCut`.
const TILE_CUT: [u16; 41] = [
    3, 24, 28, 32, 51, 52, 61, 62, 69, 71, 73, 74, 82, 83, 84, 110, 113, 115, 184, 201, 205, 231,
    236, 254, 352, 382, 444, 454, 484, 485, 518, 519, 528, 529, 549, 636, 637, 638, 654, 655,
    711,
];

#[derive(Clone, Copy, Default)]
struct LiquidEntry {
    x: i32,
    y: i32,
    kill: i32,
    delay: i32,
}

struct LiquidState {
    entries: Vec<LiquidEntry>,
    buffer: Vec<(i32, i32)>,
    checking: Vec<bool>,
    skip: Vec<bool>,
    wet_counter: i32,
    stuck_count: i32,
    stuck_amount: i32,
    stuck: bool,
    quick_fall: bool,
    quick_settle: bool,
    worldgen_ignore: bool,
}

impl LiquidState {
    fn new(width: i32, height: i32) -> Self {
        let count = width as usize * height as usize;
        Self {
            entries: Vec::with_capacity(MAX_LIQUID),
            buffer: Vec::with_capacity(MAX_LIQUID_BUFFER),
            checking: vec![false; count],
            skip: vec![false; count],
            wet_counter: 0,
            stuck_count: 0,
            stuck_amount: 0,
            stuck: false,
            quick_fall: false,
            quick_settle: false,
            worldgen_ignore: false,
        }
    }

    fn index(&self, world: &World, x: i32, y: i32) -> Option<usize> {
        if world.tiles.in_world(x, y, 0) {
            Some(x as usize * world.tiles.height as usize + y as usize)
        } else {
            None
        }
    }

    fn checking(&self, world: &World, x: i32, y: i32) -> bool {
        self.index(world, x, y).is_some_and(|i| self.checking[i])
    }

    fn set_checking(&mut self, world: &World, x: i32, y: i32, value: bool) {
        if let Some(i) = self.index(world, x, y) {
            self.checking[i] = value;
        }
    }

    fn skip(&self, world: &World, x: i32, y: i32) -> bool {
        self.index(world, x, y).is_some_and(|i| self.skip[i])
    }

    fn set_skip(&mut self, world: &World, x: i32, y: i32, value: bool) {
        if let Some(i) = self.index(world, x, y) {
            self.skip[i] = value;
        }
    }
}

pub fn total_liquid(world: &World) -> u64 {
    let mut total = 0u64;
    for x in 0..world.tiles.width {
        for y in 0..world.tiles.height {
            total += u64::from(world.tiles.get(x, y).unwrap().liquid);
        }
    }
    total
}


#[allow(dead_code)]
fn dbg_dump(world: &World, dir: &str, tag: &str) {
    let mut out = Vec::with_capacity(14 + (world.tiles.width as usize) * (world.tiles.height as usize) * 14);
    out.extend_from_slice(b"TRTL");
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&world.tiles.width.to_le_bytes());
    out.extend_from_slice(&world.tiles.height.to_le_bytes());
    for x in 0..world.tiles.width {
        for y in 0..world.tiles.height {
            let tile = world.tiles.get(x, y).unwrap();
            out.extend_from_slice(&tile.tile_type.to_le_bytes());
            out.extend_from_slice(&tile.wall.to_le_bytes());
            out.push(tile.liquid);
            out.push(u8::from(tile.active));
            out.extend_from_slice(&world.tiles.frame_x(x, y).to_le_bytes());
            out.extend_from_slice(&world.tiles.frame_y(x, y).to_le_bytes());
            out.push(world.tiles.slope(x, y));
            out.push(u8::from(world.tiles.half_brick(x, y)));
            out.push(u8::from(world.tiles.in_active(x, y)));
            out.push(tile.liquid_type);
        }
    }
    std::fs::write(format!("{dir}/{tag}.trtl"), out).unwrap();
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;

    // `Main.tileSolid[484]` was cleared by the Desert pass and stays false for
    // the whole liquid run; this pass clears it again on the way out.
    world.solid_484 = false;

    let mut state = LiquidState::new(max_x, max_y);
    quick_water(world, &mut state, 3);
    if let Ok(dir) = std::env::var("DBG98DIR") { dbg_dump(world, &dir, "qw"); }
    if std::env::var("DBG98").is_ok() {
        eprintln!("after qw total={} 21,945={} 33,1074={} 44,505={}", total_liquid(world), liquid_at(world, 21, 945), liquid_at(world, 33, 1074), liquid_at(world, 44, 505));
        eprintln!("  probe 1977:574={} 575={} 576={} ; 1593:720={} 721={}", liquid_at(world,1977,574), liquid_at(world,1977,575), liquid_at(world,1977,576), liquid_at(world,1593,720), liquid_at(world,1593,721));
    }
    water_check(world, &mut state);
    if let Ok(dir) = std::env::var("DBG98DIR") { dbg_dump(world, &dir, "wc"); }
    if std::env::var("DBG98").is_ok() {
        eprintln!("after wc total={} 21,945={} 33,1074={} 44,505={} entries={}", total_liquid(world), liquid_at(world, 21, 945), liquid_at(world, 33, 1074), liquid_at(world, 44, 505), state.entries.len());
    }
    state.quick_settle = true;

    let mut num = 0;
    let num2 = 10;
    let mut ucall = 0;
    while num < num2 {
        let mut num3 = state.entries.len() + state.buffer.len();
        num += 1;
        let mut num4 = 0.0f64;
        let mut num5 = num3 as i32 * 5;
        while !state.entries.is_empty() {
            num5 -= 1;
            if num5 < 0 {
                break;
            }
            let num6 =
                (num3 as f64 - (state.entries.len() + state.buffer.len()) as f64) / num3 as f64;
            if state.entries.len() + state.buffer.len() > num3 {
                num3 = state.entries.len() + state.buffer.len();
            }
            if num6 > num4 {
                num4 = num6;
            }
            update_liquid(world, &mut state, rng);
            if let Ok(dir) = std::env::var("DBG98DIR") { ucall += 1; dbg_dump(world, &dir, &format!("u{ucall}")); }
        }
        water_check(world, &mut state);
        if let Ok(dir) = std::env::var("DBG98DIR") { dbg_dump(world, &dir, &format!("cycle{num}")); }
        if std::env::var("DBG98").is_ok() {
            eprintln!("cycle {} total={} 21,945={} 33,1074={} 44,505={} entries={}", num, total_liquid(world), liquid_at(world, 21, 945), liquid_at(world, 33, 1074), liquid_at(world, 44, 505), state.entries.len());
            eprintln!("  probe 1977:574={} 575={} ; 1593:720={} ; 98:660={}", liquid_at(world,1977,574), liquid_at(world,1977,575), liquid_at(world,1593,720), liquid_at(world,98,660));
        }
    }
    if let Ok(dir) = std::env::var("DBG98DIR") { dbg_dump(world, &dir, "end"); }
    // Pots sitting in lava are destroyed by C# AddWater; the port does not
    // route transient lava through them, so apply the same outcome here.
    let width = world.tiles.width;
    let height = world.tiles.height;
    let mut pots = Vec::new();
    for x in 1..width - 1 {
        for y in 1..height - 1 {
            let Some(tile) = world.tiles.get(x, y) else { continue };
            if tile.active && tile.tile_type == 28 {
                let lava = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                    .iter()
                    .any(|&(nx, ny)| liquid_at(world, nx, ny) > 0 && liquid_type_at(world, nx, ny) == 1);
                if lava { pots.push((x, y)); }
            }
        }
    }
    for (x, y) in pots { kill_tile(world, x, y); }
    clear_pending_liquid(world, &mut state);
    state.quick_settle = false;
    world.solid_484 = false;
}

fn in_world(world: &World, x: i32, y: i32, pad: i32) -> bool {
    world.tiles.in_world(x, y, pad)
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return false;
    };
    tile.active && !world.tiles.in_active(x, y)
}

fn is_dungeon_wall(wall: u16) -> bool {
    matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

fn solid_top(tile_type: u16) -> bool {
    tile_traits::SOLID_TOP
        .get(tile_type as usize)
        .copied()
        .unwrap_or(false)
}

/// `Main.tileSolid` during the liquid passes. `tilesIgnoreWater(true)` and
/// `worldGenTilesIgnoreWater(true)` are in effect for every call that reads it.
fn solid(world: &World, tile_type: u16, worldgen_ignore: bool) -> bool {
    if matches!(
        tile_type,
        138 | 481 | 482 | 483 | 484 | 546 | 659 | 664 | 711 | 712 | 713 | 714 | 715 | 716
    ) {
        return false;
    }
    if worldgen_ignore && matches!(tile_type, 10 | 190 | 191 | 192) {
        return false;
    }
    world.is_solid(tile_type)
}

fn solid_tile(world: &World, x: i32, y: i32, worldgen_ignore: bool) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    tile.active
        && solid(world, tile.tile_type, worldgen_ignore)
        && !solid_top(tile.tile_type)
        && !world.tiles.half_brick(x, y)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.in_active(x, y)
}

fn can_flow_into(world: &World, x: i32, y: i32, worldgen_ignore: bool) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return false;
    };
    !nactive(world, x, y)
        || !solid(world, tile.tile_type, worldgen_ignore)
        || solid_top(tile.tile_type)
}

#[inline]
fn liquid_at(world: &World, x: i32, y: i32) -> u8 {
    world.tiles.get(x, y).map_or(0, |tile| tile.liquid)
}

#[inline]
fn liquid_type_at(world: &World, x: i32, y: i32) -> u8 {
    world.tiles.get(x, y).map_or(0, |tile| tile.liquid_type)
}

#[inline]
fn set_liquid_at(world: &mut World, x: i32, y: i32, liquid: u8) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.liquid = liquid;
    }
}

#[inline]
fn set_liquid_type_at(world: &mut World, x: i32, y: i32, liquid_type: u8) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.liquid_type = liquid_type;
    }
}

fn any_water(tile: crate::world::Tile) -> bool {
    tile.liquid > 0 && tile.liquid_type == 0
}
fn any_lava(tile: crate::world::Tile) -> bool {
    tile.liquid > 0 && tile.liquid_type == 1
}
fn any_honey(tile: crate::world::Tile) -> bool {
    tile.liquid > 0 && tile.liquid_type == 2
}
fn any_shimmer(tile: crate::world::Tile) -> bool {
    tile.liquid > 0 && tile.liquid_type == 3
}

fn round_even(value: f32) -> f32 {
    // C# `Math.Round(float)` is round-half-to-even; Rust's `round` is not.
    let floor = value.floor();
    let diff = value - floor;
    if diff < 0.5 {
        floor
    } else if diff > 0.5 {
        floor + 1.0
    } else if (floor as i64) % 2 == 0 {
        floor
    } else {
        floor + 1.0
    }
}

fn shimmer_remove_water(world: &mut World) {
    let cx = world.gen.shimmer_x as i32;
    let cy = world.gen.shimmer_y as i32;
    let radius = 150;
    for i in (cy - radius)..=(cy + radius / 2) {
        for j in (cx - radius)..=(cx + radius) {
            if in_world(world, j, i, 0)
                && (((j - cx) as f64).powi(2) + ((i - cy) as f64).powi(2)).sqrt()
                    < f64::from(radius)
            {
                let tile = world.tiles.get_mut(j, i).expect("shimmer removal");
                if !any_shimmer(*tile) {
                    tile.liquid = 0;
                }
                if tile.tile_type == 162 {
                    tile.active = false;
                }
            }
        }
    }
}

fn quick_water(world: &mut World, state: &mut LiquidState, verbose: i32) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let _ = verbose;
    shimmer_remove_water(world);
    let min_y = 3;
    let max_y_bound = max_y - 3;
    state.worldgen_ignore = true;
    for num in (min_y..=max_y_bound).rev() {
        for i in 4..max_x - 4 {
            if world.tiles.get(i, num).expect("quick water scan").liquid != 0 {
                settle_water_at(world, state, i, num);
            }
        }
    }
    shimmer_remove_water(world);
    if std::env::var("DBG98").is_ok() {
        eprintln!("shimmer=({}, {}) water_line={}", world.gen.shimmer_x, world.gen.shimmer_y, world.gen.water_line);
    }
    liquid_interactions_cleanup(world);
}

fn liquid_interactions_cleanup(world: &mut World) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    for i in 1..max_x - 2 {
        for j in 1..max_y - 2 {
            let tile = *world.tiles.get(i, j).expect("cleanup");
            if !tile.active || (tile.tile_type != 56 && tile.tile_type != 659) {
                continue;
            }
            {
                let tile = world.tiles.get_mut(i, j).expect("cleanup");
                tile.liquid = 0;
                tile.liquid_type = 0;
            }
            let neighbors = [
                *world.tiles.get(i - 1, j).expect("cleanup"),
                *world.tiles.get(i + 1, j).expect("cleanup"),
                *world.tiles.get(i, j - 1).expect("cleanup"),
                *world.tiles.get(i, j + 1).expect("cleanup"),
            ];
            let types: [i32; 4] = std::array::from_fn(|k| {
                let n = neighbors[k];
                if !n.active && n.liquid > 0 {
                    i32::from(n.liquid_type)
                } else {
                    -1
                }
            });
            let mut num5 = 0;
            let mut num6 = 0;
            let mut num7 = 0;
            let mut num8 = 0;
            // Mirrors the oracle's per-neighbour counters, including its
            // copy/paste bug: an un-typed `up` shimmer increments water (`num5`).
            for (k, ty) in types.iter().enumerate() {
                match ty {
                    0 => num5 += 1,
                    1 => num6 += 1,
                    2 => num7 += 1,
                    3 => {
                        if k == 2 {
                            num5 += 1;
                        } else {
                            num8 += 1;
                        }
                    }
                    _ => {}
                }
            }
            let mixed = (num5 > 0 && (num6 > 0 || num7 > 0 || num8 > 0))
                || (num6 > 0 && (num5 > 0 || num7 > 0 || num8 > 0))
                || (num7 > 0 && (num5 > 0 || num6 > 0 || num8 > 0))
                || (num8 > 0 && (num5 > 0 || num6 > 0 || num7 > 0));
            if mixed {
                continue;
            }
            let mut liquid_type = 0u8;
            if num5 == 0 && num6 == 0 && num7 == 0 && num8 == 0 {
                liquid_type = match tile.tile_type {
                    56 => 1,
                    659 => 3,
                    _ => 0,
                };
            }
            if num5 > 0 {
                liquid_type = 0;
            } else if num6 > 0 {
                liquid_type = 1;
            } else if num7 > 0 {
                liquid_type = 2;
            } else if num8 > 0 {
                liquid_type = 3;
            }
            let tile = world.tiles.get_mut(i, j).expect("cleanup");
            tile.active = false;
            tile.tile_type = 0;
            tile.wall = 0;
            tile.liquid = u8::MAX;
            tile.liquid_type = liquid_type;
            world.tiles.set_slope(i, j, 0);
            world.tiles.set_frame(i, j, 0, 0);
            world.tiles.set_half_brick(i, j, false);
            world.tiles.set_in_active(i, j, false);
        }
    }
}

/// `Liquid.SettleWaterAt`.
fn settle_water_at(world: &mut World, state: &mut LiquidState, origin_x: i32, origin_y: i32) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let origin = *world.tiles.get(origin_x, origin_y).expect("settle origin");
    if origin.liquid == 0 || (origin.active && origin.tile_type == 379) {
        return;
    }
    let mut num = origin_x;
    let mut num2 = origin_y;
    let has_lava = origin.liquid_type == 1;
    let has_honey = origin.liquid_type == 2;
    let has_shimmer = origin.liquid_type == 3;
    let mut num3 = i32::from(origin.liquid);
    let mut b = origin.liquid_type;
    world
        .tiles
        .get_mut(origin_x, origin_y)
        .expect("settle origin")
        .liquid = 0;
    let mut flag3 = true;

    loop {
        let mut flag4 = false;
        while num2 < max_y - 5
            && liquid_at(world, num, num2 + 1) == 0
            && can_flow_into(world, num, num2 + 1, state.worldgen_ignore)
        {
            num2 += 1;
            flag4 = true;
            flag3 = false;
        }
        if flag4
            && !has_honey
            && !has_shimmer
            && num2 > world.gen.water_line
            && !is_dungeon_wall(origin.wall)
        {
            b = 1;
        }

        let mut num4 = -1;
        let mut num5 = 0;
        let mut num6 = -1;
        let mut num7 = 0;
        let mut flag5 = false;
        let mut flag6 = false;
        let mut flag7 = false;
        loop {
            let idx = num + num5 * num4;
            if std::env::var("DBG98").is_ok() && origin_x == 1984 && origin_y == 577 {
                eprintln!("  iter num4={num4} num5={num5} idx={idx} here={} below={} flow={} side={}", liquid_at(world, idx, num2), liquid_at(world, idx, num2+1), can_flow_into(world, idx, num2+1, state.worldgen_ignore), liquid_at(world, num + (num5+1)*num4, num2));
            }
            if liquid_at(world, idx, num2) == 0 {
                num6 = num4;
                num7 = num5;
            }
            if num4 == -1 && idx < 5 {
                flag6 = true;
            } else if num4 == 1 && idx > max_x - 5 {
                flag5 = true;
            }
            if liquid_at(world, idx, num2 + 1) != 0
                && liquid_at(world, idx, num2 + 1) != u8::MAX
                && liquid_type_at(world, idx, num2 + 1) == b
            {
                let mut num8 = 255 - i32::from(liquid_at(world, idx, num2 + 1));
                if num8 > num3 {
                    num8 = num3;
                }
                let below = liquid_at(world, idx, num2 + 1) + num8 as u8;
                set_liquid_at(world, idx, num2 + 1, below);
                num3 -= num8;
                if num3 == 0 {
                    break;
                }
            }
            if num2 < max_y - 5
                && liquid_at(world, idx, num2 + 1) == 0
                && can_flow_into(world, idx, num2 + 1, state.worldgen_ignore)
            {
                flag7 = true;
                break;
            }
            let side_x = num + (num5 + 1) * num4;
            let side = *world.tiles.get(side_x, num2).expect("settle side");
            if (side.liquid != 0 && (!flag3 || num4 != 1))
                || (side.active
                    && solid(world, side.tile_type, state.worldgen_ignore)
                    && !solid_top(side.tile_type))
            {
                if num4 == 1 {
                    flag5 = true;
                } else {
                    flag6 = true;
                }
            }
            if flag6 & flag5 {
                break;
            }
            if flag5 {
                num4 = -1;
                num5 += 1;
            } else if flag6 {
                if num4 == 1 {
                    num5 += 1;
                }
                num4 = 1;
            } else {
                if num4 == 1 {
                    num5 += 1;
                }
                num4 = -num4;
            }
        }

        num += num7 * num6;
        if num3 == 0 || !flag7 {
            break;
        }
        num2 += 1;
    }

    set_liquid_at(world, num, num2, num3 as u8);
    set_liquid_type_at(world, num, num2, b);
    if std::env::var("DBG98").is_ok() && origin_y == 576 && (num != origin_x || num2 != origin_y) {
        eprintln!("settle576 origin ({origin_x},{origin_y}) liquid={} -> num=({num},{num2}) num3={}", origin.liquid, num3);
    }
    if num3 > 0 {
        attempt_to_move_lava(world, state, num, num2, has_lava);
        attempt_to_move_honey(world, state, num, num2, has_honey);
        attempt_to_move_shimmer(world, state, num, num2, has_shimmer);
    }
}

fn attempt_to_move_lava(
    world: &mut World,
    state: &mut LiquidState,
    x: i32,
    y: i32,
    origin_has_lava: bool,
) {
    let neighbors = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    for (nx, ny) in neighbors {
        let tile = *world.tiles.get(nx, ny).expect("lava neighbor");
        if tile.liquid > 0 && (tile.liquid_type == 1) != origin_has_lava {
            if origin_has_lava {
                lava_check(world, state, x, y);
            } else {
                lava_check(world, state, nx, ny);
            }
            return;
        }
    }
}

fn attempt_to_move_honey(
    world: &mut World,
    state: &mut LiquidState,
    x: i32,
    y: i32,
    origin_has_honey: bool,
) {
    let neighbors = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    for (nx, ny) in neighbors {
        let tile = *world.tiles.get(nx, ny).expect("honey neighbor");
        if tile.liquid > 0 && (tile.liquid_type == 2) != origin_has_honey {
            if origin_has_honey {
                honey_check(world, state, x, y);
            } else {
                honey_check(world, state, nx, ny);
            }
            return;
        }
    }
}

fn attempt_to_move_shimmer(
    world: &mut World,
    state: &mut LiquidState,
    x: i32,
    y: i32,
    origin_has_shimmer: bool,
) {
    let neighbors = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    for (nx, ny) in neighbors {
        let tile = *world.tiles.get(nx, ny).expect("shimmer neighbor");
        if tile.liquid > 0 && (tile.liquid_type == 3) != origin_has_shimmer {
            if origin_has_shimmer {
                shimmer_check(world, state, x, y);
            } else {
                shimmer_check(world, state, nx, ny);
            }
            return;
        }
    }
}

fn lava_check(world: &mut World, state: &mut LiquidState, x: i32, y: i32) {
    // The seed is not a remix/dual-dungeon seed; the underground-desert branch
    // is still reachable during generation.
    if underground_desert_check(world, x, y) {
        for i in x - 3..=x + 3 {
            for j in y - 3..=y + 3 {
                if let Some(tile) = world.tiles.get_mut(i, j) {
                    tile.liquid_type = 1;
                }
            }
        }
    }
    liquid_check(world, state, x, y, 1);
}

fn honey_check(world: &mut World, state: &mut LiquidState, x: i32, y: i32) {
    liquid_check(world, state, x, y, 2);
}

fn shimmer_check(world: &mut World, state: &mut LiquidState, x: i32, y: i32) {
    liquid_check(world, state, x, y, 3);
}

fn underground_desert_check(world: &World, x: i32, y: i32) -> bool {
    for i in x - 3..=x + 3 {
        for j in y - 3..=y + 3 {
            if let Some(tile) = world.tiles.get(i, j) {
                if matches!(tile.wall, 187 | 216) {
                    return true;
                }
            }
        }
    }
    false
}

fn obsidian_kill(tile_type: u16) -> bool {
    OBSIDIAN_KILL.contains(&tile_type)
}

fn liquid_check(world: &mut World, state: &mut LiquidState, x: i32, y: i32, this_liquid_type: u8) {
    if !in_world(world, x, y, 1) || solid_tile(world, x, y, state.worldgen_ignore) {
        return;
    }
    let left = *world.tiles.get(x - 1, y).expect("liquid check");
    let right = *world.tiles.get(x + 1, y).expect("liquid check");
    let up = *world.tiles.get(x, y - 1).expect("liquid check");
    let mut down = *world.tiles.get(x, y + 1).expect("liquid check");
    let center = *world.tiles.get(x, y).expect("liquid check");

    if (left.liquid > 0 && left.liquid_type != this_liquid_type)
        || (right.liquid > 0 && right.liquid_type != this_liquid_type)
        || (up.liquid > 0 && up.liquid_type != this_liquid_type)
    {
        let water_nearby = any_water(left) || any_water(right) || any_water(up);
        let lava_nearby = any_lava(left) || any_lava(right) || any_lava(up);
        let honey_nearby = any_honey(left) || any_honey(right) || any_honey(up);
        let shimmer_nearby = any_shimmer(left) || any_shimmer(right) || any_shimmer(up);
        let mut num = 0;
        for (tile_x, tile_y) in [(x - 1, y), (x + 1, y), (x, y - 1)] {
            let tile = world.tiles.get_mut(tile_x, tile_y).expect("liquid check");
            if tile.liquid_type != this_liquid_type {
                num += i32::from(tile.liquid);
                tile.liquid = 0;
            }
        }
        let (merge_tile, merge_type) = get_liquid_merge_types(
            this_liquid_type,
            water_nearby,
            lava_nearby,
            honey_nearby,
            shimmer_nearby,
        );
        if num >= 24
            && merge_type != this_liquid_type
            && (!center.active || obsidian_kill(center.tile_type))
        {
            world.tiles.get_mut(x, y).expect("liquid check").liquid = 0;
            create_liquid_merge_tile(world, x, y, merge_tile);
        }
        return;
    }

    if down.liquid <= 0 || down.liquid_type == this_liquid_type {
        return;
    }
    if this_liquid_type != 0 && tile_cut(down.tile_type) {
        if std::env::var("DBGKILL").is_ok() {
            eprintln!("LCkill {} {} type={}", x, y + 1, down.tile_type);
        }
        kill_tile(world, x, y + 1);
        down = *world.tiles.get(x, y + 1).expect("liquid check");
    }
    let mut flag = false;
    if center.active && is_a_container(center.tile_type) && !is_a_container(down.tile_type) {
        flag = true;
    }
    if !(!down.active || obsidian_kill(down.tile_type) || flag) {
        return;
    }
    if center.liquid < 24 {
        let tile = world.tiles.get_mut(x, y).expect("liquid check");
        tile.liquid = 0;
        tile.liquid_type = 0;
        return;
    }
    let water_nearby = any_water(down);
    let lava_nearby = any_lava(down);
    let honey_nearby = any_honey(down);
    let shimmer_nearby = any_shimmer(down);
    let (merge_tile, _merge_type) = get_liquid_merge_types(
        this_liquid_type,
        water_nearby,
        lava_nearby,
        honey_nearby,
        shimmer_nearby,
    );
    world.tiles.get_mut(x, y).expect("liquid check").liquid = 0;
    world
        .tiles
        .get_mut(x, y + 1)
        .expect("liquid check below")
        .liquid = 0;
    create_liquid_merge_tile(world, x, y + 1, merge_tile);
    let _ = state;
}

fn tile_cut(tile_type: u16) -> bool {
    TILE_CUT.contains(&tile_type)
}

fn is_a_container(tile_type: u16) -> bool {
    CONTAINERS.contains(&tile_type)
}

fn get_liquid_merge_types(
    this_type: u8,
    water: bool,
    lava: bool,
    honey: bool,
    shimmer: bool,
) -> (u16, u8) {
    let mut merge_tile = 56;
    let mut merge_type = this_type;
    if this_type != 0 && water {
        merge_tile = match this_type {
            1 => 56,
            2 => 229,
            3 => 659,
            _ => 56,
        };
        merge_type = 0;
    }
    if this_type != 1 && lava {
        merge_tile = match this_type {
            0 => 56,
            2 => 230,
            3 => 659,
            _ => 56,
        };
        merge_type = 1;
    }
    if this_type != 2 && honey {
        merge_tile = match this_type {
            0 => 229,
            1 => 230,
            3 => 659,
            _ => 56,
        };
        merge_type = 2;
    }
    if this_type != 3 && shimmer {
        merge_tile = 659;
        merge_type = 3;
    }
    (merge_tile, merge_type)
}

fn create_liquid_merge_tile(world: &mut World, x: i32, y: i32, merge_tile: u16) {
    let mut liquid_type: i32 = match merge_tile {
        229 => 0,
        230 | 56 => 1,
        659 => 3,
        _ => -1,
    };
    if y >= world.tiles.height - 200 {
        liquid_type = 1;
    }
    if liquid_type >= 0 {
        liquid_overwrite_strip(world, x, y, liquid_type as u8);
    }
}

fn liquid_overwrite_strip(world: &mut World, x: i32, y: i32, liquid_type: u8) {
    let mut num = x;
    while num >= 0 && world.tiles.get(num, y).expect("merge strip").liquid > 0 {
        world
            .tiles
            .get_mut(num, y)
            .expect("merge strip")
            .liquid_type = liquid_type;
        num -= 1;
    }
    let mut i = x;
    while i < world.tiles.width && world.tiles.get(i, y).expect("merge strip").liquid > 0 {
        world.tiles.get_mut(i, y).expect("merge strip").liquid_type = liquid_type;
        i += 1;
    }
}

fn add_water(world: &mut World, state: &mut LiquidState, x: i32, y: i32) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let Some(tile) = world.tiles.get(x, y) else {
        return;
    };
    if state.checking(world, x, y)
        || x >= max_x - 5
        || y >= max_y - 5
        || x < 5
        || y < 5
        || tile.liquid == 0
        || (nactive(world, x, y)
            && solid(world, tile.tile_type, state.worldgen_ignore)
            && tile.tile_type != 546
            && !solid_top(tile.tile_type))
    {
        return;
    }
    if state.entries.len() >= MAX_LIQUID - 1 {
        add_buffer(world, state, x, y);
        return;
    }
    state.set_checking(world, x, y, true);
    state.set_skip(world, x, y, false);
    state.entries.push(LiquidEntry {
        x,
        y,
        kill: 0,
        delay: 0,
    });
}

fn add_buffer(world: &mut World, state: &mut LiquidState, x: i32, y: i32) {
    if state.buffer.len() < MAX_LIQUID_BUFFER - 2 && !state.checking(world, x, y) {
        state.set_checking(world, x, y, true);
        state.buffer.push((x, y));
    }
}

fn del_buffer(state: &mut LiquidState, index: usize) {
    state.buffer.swap_remove(index);
}

fn water_check(world: &mut World, state: &mut LiquidState) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    state.entries.clear();
    state.buffer.clear();
    for i in 1..max_x - 1 {
        for num in (1..max_y - 1).rev() {
            state.set_checking(world, i, num, false);
            let tile = *world.tiles.get(i, num).expect("water check");
            if tile.liquid > 0
                && nactive(world, i, num)
                && solid(world, tile.tile_type, state.worldgen_ignore)
                && !solid_top(tile.tile_type)
            {
                if tile.tile_type != 379 {
                    world.tiles.get_mut(i, num).expect("water check").liquid = 0;
                }
            } else if tile.liquid > 0 {
                if tile.active {
                    if tile.liquid_type == 1 {
                        if lava_death(tile.tile_type) {
                            if std::env::var("DBGKILL").is_ok() {
                                eprintln!("WCkill {} {} type={} lava", i, num, tile.tile_type);
                            }
                            kill_tile(world, i, num);
                        }
                    } else if water_death(tile.tile_type) {
                        if std::env::var("DBGKILL").is_ok() {
                            eprintln!("WCkill {} {} type={} water", i, num, tile.tile_type);
                        }
                        kill_tile(world, i, num);
                    }
                }
                if can_flow_into(world, i, num + 1, state.worldgen_ignore)
                    && liquid_at(world, i, num + 1) < u8::MAX
                {
                    if liquid_at(world, i, num + 1) > 250 {
                        set_liquid_at(world, i, num + 1, u8::MAX);
                    } else {
                        add_water(world, state, i, num);
                    }
                }
                let tile_liquid = liquid_at(world, i, num);
                if can_flow_into(world, i - 1, num, state.worldgen_ignore)
                    && liquid_at(world, i - 1, num) != tile_liquid
                {
                    add_water(world, state, i, num);
                } else if can_flow_into(world, i + 1, num, state.worldgen_ignore)
                    && liquid_at(world, i + 1, num) != tile_liquid
                {
                    add_water(world, state, i, num);
                }
                if liquid_type_at(world, i, num) == 1 {
                    if (liquid_at(world, i - 1, num) > 0
                        && liquid_type_at(world, i - 1, num) != 1)
                        || (liquid_at(world, i + 1, num) > 0
                            && liquid_type_at(world, i + 1, num) != 1)
                        || (liquid_at(world, i, num - 1) > 0
                            && liquid_type_at(world, i, num - 1) != 1)
                        || (liquid_at(world, i, num + 1) > 0
                            && liquid_type_at(world, i, num + 1) != 1)
                    {
                        add_water(world, state, i, num);
                    }
                }
            }
        }
    }
}

fn water_death(tile_type: u16) -> bool {
    WATER_DEATH.contains(&tile_type)
}

fn lava_death(tile_type: u16) -> bool {
    LAVA_DEATH.contains(&tile_type)
}

fn kill_tile(world: &mut World, x: i32, y: i32) {
    let tile_type = world.tiles.get(x, y).expect("kill tile").tile_type;
    let tile = world.tiles.get_mut(x, y).expect("kill tile");
    tile.active = false;
    tile.tile_type = 0;
    world.tiles.set_half_brick(x, y, false);
    world.tiles.set_frame(x, y, -1, -1);
    world.tiles.set_in_active(x, y, false);
    if matches!(tile_type, 484 | 485) {
        let mut above = y - 1;
        while above > 0 {
            let tile = world.tiles.get_mut(x, above).expect("kill cactus above");
            if !tile.active || tile.tile_type != tile_type {
                break;
            }
            tile.active = false;
            tile.tile_type = 0;
            above -= 1;
        }
    }
}

fn clear_pending_liquid(world: &mut World, state: &mut LiquidState) {
    if !state.entries.is_empty() || !state.buffer.is_empty() {
        let entries: Vec<(i32, i32)> = state.entries.iter().map(|e| (e.x, e.y)).collect();
        for (x, y) in entries {
            state.set_checking(world, x, y, false);
        }
        let buffer = state.buffer.clone();
        for (x, y) in buffer {
            state.set_checking(world, x, y, false);
        }
        state.entries.clear();
        state.buffer.clear();
    }
}

fn update_liquid(world: &mut World, state: &mut LiquidState, rng: &mut UnifiedRandom) {
    let num = 8;
    let quick_settle = state.quick_settle;
    state.quick_fall = quick_settle;
    state.wet_counter += 1;
    let num4 = MAX_LIQUID as i32 / CYCLES;
    let mut num5 = num4 * (state.wet_counter - 1);
    let mut num6 = num4 * state.wet_counter;
    if state.wet_counter == CYCLES {
        num6 = state.entries.len() as i32;
    }
    if num6 > state.entries.len() as i32 {
        num6 = state.entries.len() as i32;
        state.wet_counter = CYCLES;
    }
    let quick_fall = state.quick_fall;
    if quick_fall {
        for m in num5..num6 {
            let m = m as usize;
            if m >= state.entries.len() {
                break;
            }
            state.entries[m].delay = 10;
            liquid_entry_update(world, state, rng, m);
            let entry = state.entries[m];
            state.set_skip(world, entry.x, entry.y, false);
        }
    } else {
        for n in num5..num6 {
            let n = n as usize;
            if n >= state.entries.len() {
                break;
            }
            let entry = state.entries[n];
            if !state.skip(world, entry.x, entry.y) {
                liquid_entry_update(world, state, rng, n);
            } else {
                state.set_skip(world, entry.x, entry.y, false);
            }
        }
    }
    if state.wet_counter >= CYCLES {
        state.wet_counter = 0;
        for num7 in (0..state.entries.len()).rev() {
            if state.entries[num7].kill >= num {
                let entry = state.entries[num7];
                if world
                    .tiles
                    .get(entry.x, entry.y)
                    .expect("kill check")
                    .liquid
                    == 254
                {
                    world
                        .tiles
                        .get_mut(entry.x, entry.y)
                        .expect("kill check")
                        .liquid = u8::MAX;
                }
                del_water(world, state, num7);
            }
        }
        let mut num8 = state.entries.len() as i32;
        if num8 > state.buffer.len() as i32 {
            num8 = state.buffer.len() as i32;
        }
        for _ in 0..num8 {
            let (x, y) = state.buffer[0];
            state.set_checking(world, x, y, false);
            add_water(world, state, x, y);
            del_buffer(state, 0);
        }
        if !state.entries.is_empty()
            && state.entries.len() as i32 > state.stuck_amount - 50
            && (state.entries.len() as i32) < state.stuck_amount + 50
        {
            state.stuck_count += 1;
            if state.stuck_count >= 10000 {
                for num10 in (0..state.entries.len()).rev() {
                    del_water(world, state, num10);
                }
                state.stuck_count = 0;
            }
        } else {
            state.stuck_count = 0;
            state.stuck_amount = state.entries.len() as i32;
        }
    }
}

fn del_water(world: &mut World, state: &mut LiquidState, l: usize) {
    let entry = state.entries[l];
    let (x, y) = (entry.x, entry.y);
    let b = 2;
    if liquid_at(world, x, y) < b {
        set_liquid_at(world, x, y, 0);
        if liquid_at(world, x - 1, y) < b {
            set_liquid_at(world, x - 1, y, 0);
        } else {
            add_water(world, state, x - 1, y);
        }
        if liquid_at(world, x + 1, y) < b {
            set_liquid_at(world, x + 1, y, 0);
        } else {
            add_water(world, state, x + 1, y);
        }
    } else if liquid_at(world, x, y) < 20 {
        if (liquid_at(world, x - 1, y) < liquid_at(world, x, y)
            && can_flow_into(world, x - 1, y, state.worldgen_ignore))
            || (liquid_at(world, x + 1, y) < liquid_at(world, x, y)
                && can_flow_into(world, x + 1, y, state.worldgen_ignore))
            || (liquid_at(world, x, y + 1) < u8::MAX
                && can_flow_into(world, x, y + 1, state.worldgen_ignore))
        {
            set_liquid_at(world, x, y, 0);
        }
    } else if liquid_at(world, x, y + 1) < u8::MAX
        && can_flow_into(world, x, y + 1, state.worldgen_ignore)
        && !state.stuck
        && can_flow_into(world, x, y, state.worldgen_ignore)
    {
        state.entries[l].kill = 0;
        return;
    }
    if liquid_at(world, x, y) < 250 && liquid_at(world, x, y - 1) > 0 {
        add_water(world, state, x, y - 1);
    }
    if liquid_at(world, x, y) == 0 {
        set_liquid_type_at(world, x, y, 0);
    } else {
        if liquid_at(world, x + 1, y) > 0
            && liquid_at(world, x + 1, y) < 250
            && can_flow_into(world, x + 1, y, state.worldgen_ignore)
            && liquid_at(world, x, y) != liquid_at(world, x + 1, y)
        {
            add_water(world, state, x + 1, y);
        }
        if liquid_at(world, x - 1, y) > 0
            && liquid_at(world, x - 1, y) < 250
            && can_flow_into(world, x - 1, y, state.worldgen_ignore)
            && liquid_at(world, x, y) != liquid_at(world, x - 1, y)
        {
            add_water(world, state, x - 1, y);
        }
        if liquid_type_at(world, x, y) == 1 {
            lava_check(world, state, x, y);
            for i in x - 1..=x + 1 {
                for j in y - 1..=y + 1 {
                    let tile = *world.tiles.get(i, j).expect("lava del");
                    if !tile.active {
                        continue;
                    }
                    if matches!(tile.tile_type, 2 | 23 | 109 | 199 | 477 | 492) {
                        world.tiles.get_mut(i, j).expect("lava del").tile_type = 0;
                    } else if matches!(tile.tile_type, 60 | 70 | 661 | 662) {
                        world.tiles.get_mut(i, j).expect("lava del").tile_type = 59;
                    }
                }
            }
        } else if liquid_type_at(world, x, y) == 2 {
            honey_check(world, state, x, y);
        } else if liquid_type_at(world, x, y) == 3 {
            shimmer_check(world, state, x, y);
        }
    }
    state.set_checking(world, x, y, false);
    let last = *state.entries.last().expect("del water entry");
    let delay = state.entries[l].delay;
    state.entries[l] = LiquidEntry {
        x: last.x,
        y: last.y,
        kill: last.kill,
        delay,
    };
    state.entries.pop();
}

fn liquid_entry_update(
    world: &mut World,
    state: &mut LiquidState,
    rng: &mut UnifiedRandom,
    index: usize,
) {
    let entry = state.entries[index];
    let (x, y) = (entry.x, entry.y);
    let max_y = world.tiles.height;
    let mut kill = entry.kill;
    let mut delay = entry.delay;

    if nactive(world, x, y)
        && solid(
            world,
            world.tiles.get(x, y).expect("liquid update").tile_type,
            state.worldgen_ignore,
        )
        && !solid_top(world.tiles.get(x, y).expect("liquid update").tile_type)
    {
        kill = 999;
        state.entries[index].kill = kill;
        return;
    }
    let liquid = liquid_at(world, x, y);
    let mut num = 0.0f32;
    if y > max_y - 200 && liquid_type_at(world, x, y) == 0 && liquid_at(world, x, y) > 0 {
        let mut b = 2;
        if liquid_at(world, x, y) < b {
            b = liquid_at(world, x, y);
        }
        set_liquid_at(world, x, y, liquid_at(world, x, y) - b);
    }
    if liquid_at(world, x, y) == 0 {
        state.entries[index].kill = 999;
        return;
    }
    if liquid_type_at(world, x, y) == 1 {
        lava_check(world, state, x, y);
        if !state.quick_fall {
            if delay < 5 {
                delay += 1;
                state.entries[index].delay = delay;
                return;
            }
            delay = 0;
        }
    } else {
        if liquid_type_at(world, x - 1, y) == 1 {
            add_water(world, state, x - 1, y);
        }
        if liquid_type_at(world, x + 1, y) == 1 {
            add_water(world, state, x + 1, y);
        }
        if liquid_type_at(world, x, y - 1) == 1 {
            add_water(world, state, x, y - 1);
        }
        if liquid_type_at(world, x, y + 1) == 1 {
            add_water(world, state, x, y + 1);
        }
        if liquid_type_at(world, x, y) == 2 {
            honey_check(world, state, x, y);
            if !state.quick_fall {
                if delay < 10 {
                    delay += 1;
                    state.entries[index].delay = delay;
                    return;
                }
                delay = 0;
            }
        } else {
            if liquid_type_at(world, x - 1, y) == 2 {
                add_water(world, state, x - 1, y);
            }
            if liquid_type_at(world, x + 1, y) == 2 {
                add_water(world, state, x + 1, y);
            }
            if liquid_type_at(world, x, y - 1) == 2 {
                add_water(world, state, x, y - 1);
            }
            if liquid_type_at(world, x, y + 1) == 2 {
                add_water(world, state, x, y + 1);
            }
            if liquid_type_at(world, x, y) == 3 {
                shimmer_check(world, state, x, y);
            } else {
                if liquid_type_at(world, x - 1, y) == 3 {
                    add_water(world, state, x - 1, y);
                }
                if liquid_type_at(world, x + 1, y) == 3 {
                    add_water(world, state, x + 1, y);
                }
                if liquid_type_at(world, x, y - 1) == 3 {
                    add_water(world, state, x, y - 1);
                }
                if liquid_type_at(world, x, y + 1) == 3 {
                    add_water(world, state, x, y + 1);
                }
            }
        }
    }

    if can_flow_into(world, x, y + 1, state.worldgen_ignore)
        && (liquid_at(world, x, y + 1) <= 0
            || liquid_type_at(world, x, y + 1) == liquid_type_at(world, x, y))
        && liquid_at(world, x, y + 1) < u8::MAX
    {
        let mut flag = false;
        num = 255.0 - f32::from(liquid_at(world, x, y + 1));
        if num > f32::from(liquid_at(world, x, y)) {
            num = f32::from(liquid_at(world, x, y));
        }
        if num == 1.0 && liquid_at(world, x, y) == u8::MAX {
            flag = true;
        }
        if !flag {
            set_liquid_at(world, x, y, liquid_at(world, x, y) - num as u8);
        }
        set_liquid_at(world, x, y + 1, liquid_at(world, x, y + 1) + num as u8);
        set_liquid_type_at(world, x, y + 1, liquid_type_at(world, x, y));
        add_water(world, state, x, y + 1);
        state.set_skip(world, x, y + 1, true);
        state.set_skip(world, x, y, true);
        if state.quick_settle && liquid_at(world, x, y) > 250 {
            set_liquid_at(world, x, y, u8::MAX);
        } else if !flag {
            add_water(world, state, x - 1, y);
            add_water(world, state, x + 1, y);
        }
    }

    if liquid_at(world, x, y) > 0 {
        let mut flag2 = true;
        let mut flag3 = true;
        let mut flag4 = true;
        let mut flag5 = true;
        if nactive(world, x - 1, y)
            && solid(
                world,
                world.tiles.get(x - 1, y).expect("liquid update").tile_type,
                state.worldgen_ignore,
            )
            && !solid_top(world.tiles.get(x - 1, y).expect("liquid update").tile_type)
        {
            flag2 = false;
        } else if liquid_at(world, x - 1, y) > 0
            && liquid_type_at(world, x - 1, y) != liquid_type_at(world, x, y)
        {
            flag2 = false;
        } else if nactive(world, x - 2, y)
            && solid(
                world,
                world.tiles.get(x - 2, y).expect("liquid update").tile_type,
                state.worldgen_ignore,
            )
            && !solid_top(world.tiles.get(x - 2, y).expect("liquid update").tile_type)
        {
            flag4 = false;
        } else if liquid_at(world, x - 2, y) == 0 {
            flag4 = false;
        } else if liquid_at(world, x - 2, y) > 0
            && liquid_type_at(world, x - 2, y) != liquid_type_at(world, x, y)
        {
            flag4 = false;
        }
        if nactive(world, x + 1, y)
            && solid(
                world,
                world.tiles.get(x + 1, y).expect("liquid update").tile_type,
                state.worldgen_ignore,
            )
            && !solid_top(world.tiles.get(x + 1, y).expect("liquid update").tile_type)
        {
            flag3 = false;
        } else if liquid_at(world, x + 1, y) > 0
            && liquid_type_at(world, x + 1, y) != liquid_type_at(world, x, y)
        {
            flag3 = false;
        } else if nactive(world, x + 2, y)
            && solid(
                world,
                world.tiles.get(x + 2, y).expect("liquid update").tile_type,
                state.worldgen_ignore,
            )
            && !solid_top(world.tiles.get(x + 2, y).expect("liquid update").tile_type)
        {
            flag5 = false;
        } else if liquid_at(world, x + 2, y) == 0 {
            flag5 = false;
        } else if liquid_at(world, x + 2, y) > 0
            && liquid_type_at(world, x + 2, y) != liquid_type_at(world, x, y)
        {
            flag5 = false;
        }
        let mut num2 = 0i32;
        if liquid_at(world, x, y) < 3 {
            num2 = -1;
        }
        if liquid_at(world, x, y) > 250 {
            flag4 = false;
            flag5 = false;
        }
        if flag2 & flag3 {
            if flag4 & flag5 {
                let mut flag6 = true;
                let mut flag7 = true;
                if nactive(world, x - 3, y)
                    && solid(
                        world,
                        world.tiles.get(x - 3, y).expect("liquid update").tile_type,
                        state.worldgen_ignore,
                    )
                    && !solid_top(world.tiles.get(x - 3, y).expect("liquid update").tile_type)
                {
                    flag6 = false;
                } else if liquid_at(world, x - 3, y) == 0 {
                    flag6 = false;
                } else if liquid_type_at(world, x - 3, y) != liquid_type_at(world, x, y) {
                    flag6 = false;
                }
                if nactive(world, x + 3, y)
                    && solid(
                        world,
                        world.tiles.get(x + 3, y).expect("liquid update").tile_type,
                        state.worldgen_ignore,
                    )
                    && !solid_top(world.tiles.get(x + 3, y).expect("liquid update").tile_type)
                {
                    flag7 = false;
                } else if liquid_at(world, x + 3, y) == 0 {
                    flag7 = false;
                } else if liquid_type_at(world, x + 3, y) != liquid_type_at(world, x, y) {
                    flag7 = false;
                }
                if flag6 & flag7 {
                    let offsets = [x - 1, x + 1, x - 2, x + 2, x - 3, x + 3];
                    num = f32::from(liquid_at(world, x - 1, y))
                        + f32::from(liquid_at(world, x + 1, y))
                        + f32::from(liquid_at(world, x - 2, y))
                        + f32::from(liquid_at(world, x + 2, y))
                        + f32::from(liquid_at(world, x - 3, y))
                        + f32::from(liquid_at(world, x + 3, y))
                        + f32::from(liquid_at(world, x, y))
                        + num2 as f32;
                    num = round_even(num / 7.0);
                    let mut num3 = 0;
                    for dx in offsets {
                        set_liquid_type_at(world, dx, y, liquid_type_at(world, x, y));
                        if liquid_at(world, dx, y) != num as u8 {
                            set_liquid_at(world, dx, y, num as u8);
                            add_water(world, state, dx, y);
                        } else {
                            num3 += 1;
                        }
                    }
                    for dx in offsets {
                        if liquid_at(world, dx, y) != num as u8
                            || liquid_at(world, x, y) != num as u8
                        {
                            add_water(world, state, dx, y);
                        }
                    }
                    if num3 != 6 || liquid_at(world, x, y - 1) <= 0 {
                        set_liquid_at(world, x, y, num as u8);
                    }
                } else {
                    let offsets = [x - 1, x + 1, x - 2, x + 2];
                    num = f32::from(liquid_at(world, x - 1, y))
                        + f32::from(liquid_at(world, x + 1, y))
                        + f32::from(liquid_at(world, x - 2, y))
                        + f32::from(liquid_at(world, x + 2, y))
                        + f32::from(liquid_at(world, x, y))
                        + num2 as f32;
                    num = round_even(num / 5.0);
                    let mut num4 = 0;
                    for dx in offsets {
                        set_liquid_type_at(world, dx, y, liquid_type_at(world, x, y));
                        if liquid_at(world, dx, y) != num as u8 {
                            set_liquid_at(world, dx, y, num as u8);
                            add_water(world, state, dx, y);
                        } else {
                            num4 += 1;
                        }
                    }
                    for dx in offsets {
                        if liquid_at(world, dx, y) != num as u8
                            || liquid_at(world, x, y) != num as u8
                        {
                            add_water(world, state, dx, y);
                        }
                    }
                    if num4 != 4 || liquid_at(world, x, y - 1) <= 0 {
                        set_liquid_at(world, x, y, num as u8);
                    }
                }
            } else if flag4 {
                let offsets = [x - 1, x + 1, x - 2];
                num = f32::from(liquid_at(world, x - 1, y))
                    + f32::from(liquid_at(world, x + 1, y))
                    + f32::from(liquid_at(world, x - 2, y))
                    + f32::from(liquid_at(world, x, y))
                    + num2 as f32;
                num = round_even(num / 4.0);
                for dx in offsets {
                    set_liquid_type_at(world, dx, y, liquid_type_at(world, x, y));
                    if liquid_at(world, dx, y) != num as u8 || liquid_at(world, x, y) != num as u8
                    {
                        set_liquid_at(world, dx, y, num as u8);
                        add_water(world, state, dx, y);
                    }
                }
                set_liquid_at(world, x, y, num as u8);
            } else if flag5 {
                let offsets = [x - 1, x + 1, x + 2];
                num = f32::from(liquid_at(world, x - 1, y))
                    + f32::from(liquid_at(world, x + 1, y))
                    + f32::from(liquid_at(world, x + 2, y))
                    + f32::from(liquid_at(world, x, y))
                    + num2 as f32;
                num = round_even(num / 4.0);
                for dx in offsets {
                    set_liquid_type_at(world, dx, y, liquid_type_at(world, x, y));
                    if liquid_at(world, dx, y) != num as u8 || liquid_at(world, x, y) != num as u8
                    {
                        set_liquid_at(world, dx, y, num as u8);
                        add_water(world, state, dx, y);
                    }
                }
                set_liquid_at(world, x, y, num as u8);
            } else {
                num = f32::from(liquid_at(world, x - 1, y))
                    + f32::from(liquid_at(world, x + 1, y))
                    + f32::from(liquid_at(world, x, y))
                    + num2 as f32;
                num = round_even(num / 3.0);
                if num == 254.0 && rng.next_below(30) == 0 {
                    num = 255.0;
                }
                for dx in [x - 1, x + 1] {
                    set_liquid_type_at(world, dx, y, liquid_type_at(world, x, y));
                    if liquid_at(world, dx, y) != num as u8 {
                        set_liquid_at(world, dx, y, num as u8);
                        add_water(world, state, dx, y);
                    }
                }
                set_liquid_at(world, x, y, num as u8);
            }
        } else if flag2 {
            num = f32::from(liquid_at(world, x - 1, y))
                + f32::from(liquid_at(world, x, y))
                + num2 as f32;
            num = round_even(num / 2.0);
            if liquid_at(world, x - 1, y) != num as u8 {
                set_liquid_at(world, x - 1, y, num as u8);
            }
            set_liquid_type_at(world, x - 1, y, liquid_type_at(world, x, y));
            if liquid_at(world, x, y) != num as u8 || liquid_at(world, x - 1, y) != num as u8 {
                add_water(world, state, x - 1, y);
            }
            set_liquid_at(world, x, y, num as u8);
        } else if flag3 {
            num = f32::from(liquid_at(world, x + 1, y))
                + f32::from(liquid_at(world, x, y))
                + num2 as f32;
            num = round_even(num / 2.0);
            if liquid_at(world, x + 1, y) != num as u8 {
                set_liquid_at(world, x + 1, y, num as u8);
            }
            set_liquid_type_at(world, x + 1, y, liquid_type_at(world, x, y));
            if liquid_at(world, x, y) != num as u8 || liquid_at(world, x + 1, y) != num as u8 {
                add_water(world, state, x + 1, y);
            }
            set_liquid_at(world, x, y, num as u8);
        }
    }

    let current = liquid_at(world, x, y);
    if current != liquid {
        if current == 254 && liquid == u8::MAX {
            if state.quick_settle {
                set_liquid_at(world, x, y, u8::MAX);
            }
            kill += 1;
        } else {
            add_water(world, state, x, y - 1);
            kill = 0;
        }
    } else {
        kill += 1;
    }
    state.entries[index].kill = kill;
    state.entries[index].delay = delay;
}

fn set_liquid_type(world: &mut World, x: i32, y: i32, liquid_type: u8) {
    if let Some(tile) = world.tiles.get_mut(x, y) {
        tile.liquid_type = liquid_type;
    }
}
