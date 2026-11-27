//! Pass 49: `SettleLiquids` (the 50th oracle pass).
//!
//! Ports the inline `GenPassNameID.SettleLiquids` callback plus the
//! `Liquid.QuickWater`/`SettleWaterAt` and `Liquid.UpdateLiquid` machinery it
//! drives, `WorldGen.WaterCheck`/`ClearPendingLiquid`, `ShimmerRemoveWater` and
//! `LiquidInteractionsCleanup`. The oracle records TRTL v1, which has no liquid
//! type; the replay reconstructs water/lava/shimmer from `GenVars` before
//! calling this pass.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const MAX_LIQUID: usize = 25_000;
const MAX_LIQUID_BUFFER: usize = 50_000;
const CYCLES: i32 = 10;

const WATER_DEATH: [u16; 10] = [215, 4, 51, 697, 93, 98, 552, 405, 646, 372];
const LAVA_DEATH: [u16; 4] = [4, 51, 484, 485];
const CONTAINERS: [u16; 3] = [21, 88, 467];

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

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
    let beach_distance = 380;

    for i in 0..max_x {
        for j in 0..max_y {
            if f64::from(j) <= ocean_level
                && (i < beach_distance || i > max_x - beach_distance)
                && world.tiles.get(i, j).expect("ocean scan").liquid > 0
                && world.tiles.get(i, j).expect("ocean scan").liquid_type != 0
            {
                world.tiles.get_mut(i, j).expect("ocean scan").liquid_type = 0;
            }
        }
    }

    let mut state = LiquidState::new(max_x, max_y);
    quick_water(world, &mut state, 3);
    water_check(world, &mut state);
    state.quick_settle = true;

    let mut num = 0;
    let num2 = 10;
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
        }
        water_check(world, &mut state);
    }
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
        137 | 138 | 481 | 482 | 483 | 484 | 546 | 659 | 664 | 711 | 712 | 713 | 714 | 715 | 716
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
            for ty in types {
                match ty {
                    0 => num5 += 1,
                    1 => num6 += 1,
                    2 => num7 += 1,
                    3 => num8 += 1,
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
        }
    }
}

/// `Liquid.SettleWaterAt`.
fn settle_water_at(world: &mut World, state: &mut LiquidState, origin_x: i32, origin_y: i32) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let water_line = world.gen.water_line;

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
        let mut tile2 = *world.tiles.get(num, num2 + 1).expect("settle below");
        let mut flag4 = false;
        while num2 < max_y - 5
            && tile2.liquid == 0
            && can_flow_into(world, num, num2 + 1, state.worldgen_ignore)
        {
            num2 += 1;
            flag4 = true;
            flag3 = false;
            tile2 = *world.tiles.get(num, num2 + 1).expect("settle below");
        }
        if flag4 && !has_honey && !has_shimmer && num2 > water_line && !is_dungeon_wall(origin.wall)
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
            let tile = *world.tiles.get(idx, num2).expect("settle horizontal");
            if tile.liquid == 0 {
                num6 = num4;
                num7 = num5;
            }
            if num4 == -1 && idx < 5 {
                flag6 = true;
            } else if num4 == 1 && idx > max_x - 5 {
                flag5 = true;
            }
            tile2 = *world
                .tiles
                .get(idx, num2 + 1)
                .expect("settle below horizontal");
            if tile2.liquid != 0 && tile2.liquid != u8::MAX && tile2.liquid_type == b {
                let mut num8 = 255 - i32::from(tile2.liquid);
                if num8 > num3 {
                    num8 = num3;
                }
                {
                    let below = world
                        .tiles
                        .get_mut(idx, num2 + 1)
                        .expect("settle below horizontal");
                    below.liquid += num8 as u8;
                }
                num3 -= num8;
                if num3 == 0 {
                    break;
                }
            }
            if num2 < max_y - 5
                && tile2.liquid == 0
                && can_flow_into(world, idx, num2 + 1, state.worldgen_ignore)
            {
                flag7 = true;
                break;
            }
            let tile3 = *world
                .tiles
                .get(num + (num5 + 1) * num4, num2)
                .expect("settle side");
            if (tile3.liquid != 0 && (!flag3 || num4 != 1))
                || (tile3.active
                    && solid(world, tile3.tile_type, state.worldgen_ignore)
                    && !solid_top(tile3.tile_type))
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

    let tile = world.tiles.get_mut(num, num2).expect("settle destination");
    tile.liquid = num3 as u8;
    tile.liquid_type = b;
    if tile.liquid > 0 {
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
    if matches!(tile_type, 21 | 77 | 78 | 82 | 83 | 84 | 88) {
        return false;
    }
    !solid_top(tile_type)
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
    // Only the grass/cactus family can reach the lava-kill branch here.
    matches!(
        tile_type,
        3 | 24
            | 32
            | 51
            | 61
            | 62
            | 69
            | 71
            | 73
            | 74
            | 82
            | 83
            | 84
            | 110
            | 113
            | 184
            | 201
            | 233
            | 352
            | 484
            | 485
            | 529
            | 530
            | 637
            | 655
    )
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
            let tile = *world.tiles.get(i, num).expect("water check");
            state.set_checking(world, i, num, false);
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
                            kill_tile(world, i, num);
                        }
                    } else if water_death(tile.tile_type) {
                        kill_tile(world, i, num);
                    }
                }
                let below = *world.tiles.get(i, num + 1).expect("water check");
                if can_flow_into(world, i, num + 1, state.worldgen_ignore) && below.liquid < u8::MAX
                {
                    if below.liquid > 250 {
                        world.tiles.get_mut(i, num + 1).expect("water check").liquid = u8::MAX;
                    } else {
                        add_water(world, state, i, num);
                    }
                }
                let left = *world.tiles.get(i - 1, num).expect("water check");
                let right = *world.tiles.get(i + 1, num).expect("water check");
                if can_flow_into(world, i - 1, num, state.worldgen_ignore)
                    && left.liquid != tile.liquid
                {
                    add_water(world, state, i, num);
                } else if can_flow_into(world, i + 1, num, state.worldgen_ignore)
                    && right.liquid != tile.liquid
                {
                    add_water(world, state, i, num);
                }
                if tile.liquid_type == 1 {
                    let up = *world.tiles.get(i, num - 1).expect("water check");
                    if (left.liquid > 0 && left.liquid_type != 1)
                        || (right.liquid > 0 && right.liquid_type != 1)
                        || (up.liquid > 0 && up.liquid_type != 1)
                        || (below.liquid > 0 && below.liquid_type != 1)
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
    let x = entry.x;
    let y = entry.y;
    let mut left = *world.tiles.get(x - 1, y).expect("del water");
    let mut right = *world.tiles.get(x + 1, y).expect("del water");
    let mut below = *world.tiles.get(x, y + 1).expect("del water");
    let mut current = *world.tiles.get(x, y).expect("del water");
    let b = 2;
    if current.liquid < b {
        world.tiles.get_mut(x, y).expect("del water").liquid = 0;
        current.liquid = 0;
        if left.liquid < b {
            world.tiles.get_mut(x - 1, y).expect("del water").liquid = 0;
            left.liquid = 0;
        } else {
            add_water(world, state, x - 1, y);
        }
        if right.liquid < b {
            world.tiles.get_mut(x + 1, y).expect("del water").liquid = 0;
            right.liquid = 0;
        } else {
            add_water(world, state, x + 1, y);
        }
    } else if current.liquid < 20 {
        if (left.liquid < current.liquid && can_flow_into(world, x - 1, y, state.worldgen_ignore))
            || (right.liquid < current.liquid
                && can_flow_into(world, x + 1, y, state.worldgen_ignore))
            || (below.liquid < u8::MAX && can_flow_into(world, x, y + 1, state.worldgen_ignore))
        {
            world.tiles.get_mut(x, y).expect("del water").liquid = 0;
            current.liquid = 0;
        }
    } else if below.liquid < u8::MAX
        && can_flow_into(world, x, y + 1, state.worldgen_ignore)
        && !state.stuck
        && can_flow_into(world, x, y, state.worldgen_ignore)
    {
        state.entries[l].kill = 0;
        return;
    }
    if current.liquid < 250 && world.tiles.get(x, y - 1).expect("del water").liquid > 0 {
        add_water(world, state, x, y - 1);
    }
    if current.liquid == 0 {
        world.tiles.get_mut(x, y).expect("del water").liquid_type = 0;
    } else {
        if right.liquid > 0
            && right.liquid < 250
            && can_flow_into(world, x + 1, y, state.worldgen_ignore)
            && current.liquid != right.liquid
        {
            add_water(world, state, x + 1, y);
        }
        if left.liquid > 0
            && left.liquid < 250
            && can_flow_into(world, x - 1, y, state.worldgen_ignore)
            && current.liquid != left.liquid
        {
            add_water(world, state, x - 1, y);
        }
        if current.liquid_type == 1 {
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
        } else if current.liquid_type == 2 {
            honey_check(world, state, x, y);
        } else if current.liquid_type == 3 {
            shimmer_check(world, state, x, y);
        }
    }
    state.set_checking(world, x, y, false);
    state.entries.swap_remove(l);
}

fn liquid_entry_update(
    world: &mut World,
    state: &mut LiquidState,
    rng: &mut UnifiedRandom,
    index: usize,
) {
    let entry = state.entries[index];
    let x = entry.x;
    let y = entry.y;
    let max_y = world.tiles.height;
    let mut kill = entry.kill;
    let mut delay = entry.delay;

    let mut tile5 = *world.tiles.get(x, y).expect("liquid update");
    if nactive(world, x, y)
        && solid(world, tile5.tile_type, state.worldgen_ignore)
        && !solid_top(tile5.tile_type)
    {
        kill = 999;
        state.entries[index].kill = kill;
        return;
    }
    let liquid = tile5.liquid;
    let mut num = 0.0f32;
    if y > max_y - 200 && tile5.liquid_type == 0 && tile5.liquid > 0 {
        let mut b = 2;
        if tile5.liquid < b {
            b = tile5.liquid;
        }
        tile5.liquid -= b;
    }
    world.tiles.get_mut(x, y).expect("liquid update").liquid = tile5.liquid;
    if tile5.liquid == 0 {
        state.entries[index].kill = 999;
        return;
    }
    let mut left = *world.tiles.get(x - 1, y).expect("liquid update");
    let mut right = *world.tiles.get(x + 1, y).expect("liquid update");
    let mut up = *world.tiles.get(x, y - 1).expect("liquid update");
    let mut below = *world.tiles.get(x, y + 1).expect("liquid update");
    if tile5.liquid_type == 1 {
        lava_check(world, state, x, y);
        if !state.quick_fall {
            if delay < 5 {
                state.entries[index].delay = delay + 1;
                return;
            }
            delay = 0;
        }
    } else {
        if left.liquid_type == 1 {
            add_water(world, state, x - 1, y);
        }
        if right.liquid_type == 1 {
            add_water(world, state, x + 1, y);
        }
        if up.liquid_type == 1 {
            add_water(world, state, x, y - 1);
        }
        if below.liquid_type == 1 {
            add_water(world, state, x, y + 1);
        }
        if tile5.liquid_type == 2 {
            honey_check(world, state, x, y);
            if !state.quick_fall {
                if delay < 10 {
                    state.entries[index].delay = delay + 1;
                    return;
                }
                delay = 0;
            }
        } else {
            if left.liquid_type == 2 {
                add_water(world, state, x - 1, y);
            }
            if right.liquid_type == 2 {
                add_water(world, state, x + 1, y);
            }
            if up.liquid_type == 2 {
                add_water(world, state, x, y - 1);
            }
            if below.liquid_type == 2 {
                add_water(world, state, x, y + 1);
            }
            if tile5.liquid_type == 3 {
                shimmer_check(world, state, x, y);
            } else {
                if left.liquid_type == 3 {
                    add_water(world, state, x - 1, y);
                }
                if right.liquid_type == 3 {
                    add_water(world, state, x + 1, y);
                }
                if up.liquid_type == 3 {
                    add_water(world, state, x, y - 1);
                }
                if below.liquid_type == 3 {
                    add_water(world, state, x, y + 1);
                }
            }
        }
    }

    // LiquidCheck may have zeroed the current tile or its neighbours; reload the
    // local copies that stand in for C#'s Tile references.
    tile5 = *world.tiles.get(x, y).expect("liquid update");
    left = *world.tiles.get(x - 1, y).expect("liquid update");
    right = *world.tiles.get(x + 1, y).expect("liquid update");
    up = *world.tiles.get(x, y - 1).expect("liquid update");
    below = *world.tiles.get(x, y + 1).expect("liquid update");
    if can_flow_into(world, x, y + 1, state.worldgen_ignore)
        && (below.liquid <= 0 || below.liquid_type == tile5.liquid_type)
        && below.liquid < u8::MAX
    {
        let mut flag = false;
        num = 255.0 - f32::from(below.liquid);
        if num > f32::from(tile5.liquid) {
            num = f32::from(tile5.liquid);
        }
        if num == 1.0 && tile5.liquid == u8::MAX {
            flag = true;
        }
        if !flag {
            tile5.liquid -= num as u8;
        }
        below.liquid += num as u8;
        below.liquid_type = tile5.liquid_type;
        world.tiles.get_mut(x, y + 1).expect("liquid update").liquid = below.liquid;
        world
            .tiles
            .get_mut(x, y + 1)
            .expect("liquid update")
            .liquid_type = below.liquid_type;
        world.tiles.get_mut(x, y).expect("liquid update").liquid = tile5.liquid;
        add_water(world, state, x, y + 1);
        state.set_skip(world, x, y + 1, true);
        state.set_skip(world, x, y, true);
        if state.quick_settle && tile5.liquid > 250 {
            tile5.liquid = u8::MAX;
            world.tiles.get_mut(x, y).expect("liquid update").liquid = tile5.liquid;
        } else if !flag {
            add_water(world, state, x - 1, y);
            add_water(world, state, x + 1, y);
        }
    }

    if tile5.liquid > 0 {
        let mut flag2 = true;
        let mut flag3 = true;
        let mut flag4 = true;
        let mut flag5 = true;
        if nactive(world, x - 1, y)
            && solid(world, left.tile_type, state.worldgen_ignore)
            && !solid_top(left.tile_type)
        {
            flag2 = false;
        } else if left.liquid > 0 && left.liquid_type != tile5.liquid_type {
            flag2 = false;
        } else {
            let t = *world.tiles.get(x - 2, y).expect("liquid update");
            if nactive(world, x - 2, y)
                && solid(world, t.tile_type, state.worldgen_ignore)
                && !solid_top(t.tile_type)
            {
                flag4 = false;
            } else if t.liquid == 0 {
                flag4 = false;
            } else if t.liquid > 0 && t.liquid_type != tile5.liquid_type {
                flag4 = false;
            }
        }
        if nactive(world, x + 1, y)
            && solid(world, right.tile_type, state.worldgen_ignore)
            && !solid_top(right.tile_type)
        {
            flag3 = false;
        } else if right.liquid > 0 && right.liquid_type != tile5.liquid_type {
            flag3 = false;
        } else {
            let t = *world.tiles.get(x + 2, y).expect("liquid update");
            if nactive(world, x + 2, y)
                && solid(world, t.tile_type, state.worldgen_ignore)
                && !solid_top(t.tile_type)
            {
                flag5 = false;
            } else if t.liquid == 0 {
                flag5 = false;
            } else if t.liquid > 0 && t.liquid_type != tile5.liquid_type {
                flag5 = false;
            }
        }
        let mut num2 = 0i32;
        if tile5.liquid < 3 {
            num2 = -1;
        }
        if tile5.liquid > 250 {
            flag4 = false;
            flag5 = false;
        }
        if flag2 & flag3 {
            if flag4 & flag5 {
                let t3l = *world.tiles.get(x - 3, y).expect("liquid update");
                let t3r = *world.tiles.get(x + 3, y).expect("liquid update");
                let mut flag6 = true;
                let mut flag7 = true;
                if nactive(world, x - 3, y)
                    && solid(world, t3l.tile_type, state.worldgen_ignore)
                    && !solid_top(t3l.tile_type)
                {
                    flag6 = false;
                } else if t3l.liquid == 0 {
                    flag6 = false;
                } else if t3l.liquid_type != tile5.liquid_type {
                    flag6 = false;
                }
                if nactive(world, x + 3, y)
                    && solid(world, t3r.tile_type, state.worldgen_ignore)
                    && !solid_top(t3r.tile_type)
                {
                    flag7 = false;
                } else if t3r.liquid == 0 {
                    flag7 = false;
                } else if t3r.liquid_type != tile5.liquid_type {
                    flag7 = false;
                }
                if flag6 & flag7 {
                    let t2l = *world.tiles.get(x - 2, y).expect("liquid update");
                    let t2r = *world.tiles.get(x + 2, y).expect("liquid update");
                    num = f32::from(left.liquid)
                        + f32::from(right.liquid)
                        + f32::from(t2l.liquid)
                        + f32::from(t2r.liquid)
                        + f32::from(t3l.liquid)
                        + f32::from(t3r.liquid)
                        + f32::from(tile5.liquid)
                        + num2 as f32;
                    num = round_even(num / 7.0);
                    let mut num3 = 0;
                    set_liquid_type(world, x - 1, y, tile5.liquid_type);
                    if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x - 1, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x - 1, y);
                    } else {
                        num3 += 1;
                    }
                    set_liquid_type(world, x + 1, y, tile5.liquid_type);
                    if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x + 1, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x + 1, y);
                    } else {
                        num3 += 1;
                    }
                    set_liquid_type(world, x - 2, y, tile5.liquid_type);
                    if world.tiles.get(x - 2, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x - 2, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x - 2, y);
                    } else {
                        num3 += 1;
                    }
                    set_liquid_type(world, x + 2, y, tile5.liquid_type);
                    if world.tiles.get(x + 2, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x + 2, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x + 2, y);
                    } else {
                        num3 += 1;
                    }
                    set_liquid_type(world, x - 3, y, tile5.liquid_type);
                    if world.tiles.get(x - 3, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x - 3, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x - 3, y);
                    } else {
                        num3 += 1;
                    }
                    set_liquid_type(world, x + 3, y, tile5.liquid_type);
                    if world.tiles.get(x + 3, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x + 3, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x + 3, y);
                    } else {
                        num3 += 1;
                    }
                    if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x - 1, y);
                    }
                    if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x + 1, y);
                    }
                    if world.tiles.get(x - 2, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x - 2, y);
                    }
                    if world.tiles.get(x + 2, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x + 2, y);
                    }
                    if world.tiles.get(x - 3, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x - 3, y);
                    }
                    if world.tiles.get(x + 3, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x + 3, y);
                    }
                    if num3 != 6 || up.liquid <= 0 {
                        tile5.liquid = num as u8;
                    }
                } else {
                    let t2l = *world.tiles.get(x - 2, y).expect("liquid update");
                    let t2r = *world.tiles.get(x + 2, y).expect("liquid update");
                    let mut num4 = 0;
                    num = f32::from(left.liquid)
                        + f32::from(right.liquid)
                        + f32::from(t2l.liquid)
                        + f32::from(t2r.liquid)
                        + f32::from(tile5.liquid)
                        + num2 as f32;
                    num = round_even(num / 5.0);
                    set_liquid_type(world, x - 1, y, tile5.liquid_type);
                    if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x - 1, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x - 1, y);
                    } else {
                        num4 += 1;
                    }
                    set_liquid_type(world, x + 1, y, tile5.liquid_type);
                    if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x + 1, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x + 1, y);
                    } else {
                        num4 += 1;
                    }
                    set_liquid_type(world, x - 2, y, tile5.liquid_type);
                    if world.tiles.get(x - 2, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x - 2, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x - 2, y);
                    } else {
                        num4 += 1;
                    }
                    set_liquid_type(world, x + 2, y, tile5.liquid_type);
                    if world.tiles.get(x + 2, y).expect("liquid update").liquid != num as u8 {
                        world.tiles.get_mut(x + 2, y).expect("liquid update").liquid = num as u8;
                        add_water(world, state, x + 2, y);
                    } else {
                        num4 += 1;
                    }
                    if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x - 1, y);
                    }
                    if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x + 1, y);
                    }
                    if world.tiles.get(x - 2, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x - 2, y);
                    }
                    if world.tiles.get(x + 2, y).expect("liquid update").liquid != num as u8
                        || tile5.liquid != num as u8
                    {
                        add_water(world, state, x + 2, y);
                    }
                    if num4 != 4 || up.liquid <= 0 {
                        tile5.liquid = num as u8;
                    }
                }
            } else if flag4 {
                let t2l = *world.tiles.get(x - 2, y).expect("liquid update");
                num = f32::from(left.liquid)
                    + f32::from(right.liquid)
                    + f32::from(t2l.liquid)
                    + f32::from(tile5.liquid)
                    + num2 as f32;
                num = round_even(num / 4.0);
                set_liquid_type(world, x - 1, y, tile5.liquid_type);
                if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8
                    || tile5.liquid != num as u8
                {
                    world.tiles.get_mut(x - 1, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x - 1, y);
                }
                set_liquid_type(world, x + 1, y, tile5.liquid_type);
                if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8
                    || tile5.liquid != num as u8
                {
                    world.tiles.get_mut(x + 1, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x + 1, y);
                }
                set_liquid_type(world, x - 2, y, tile5.liquid_type);
                if world.tiles.get(x - 2, y).expect("liquid update").liquid != num as u8
                    || tile5.liquid != num as u8
                {
                    world.tiles.get_mut(x - 2, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x - 2, y);
                }
                tile5.liquid = num as u8;
            } else if flag5 {
                let t2r = *world.tiles.get(x + 2, y).expect("liquid update");
                num = f32::from(left.liquid)
                    + f32::from(right.liquid)
                    + f32::from(t2r.liquid)
                    + f32::from(tile5.liquid)
                    + num2 as f32;
                num = round_even(num / 4.0);
                set_liquid_type(world, x - 1, y, tile5.liquid_type);
                if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8
                    || tile5.liquid != num as u8
                {
                    world.tiles.get_mut(x - 1, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x - 1, y);
                }
                set_liquid_type(world, x + 1, y, tile5.liquid_type);
                if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8
                    || tile5.liquid != num as u8
                {
                    world.tiles.get_mut(x + 1, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x + 1, y);
                }
                set_liquid_type(world, x + 2, y, tile5.liquid_type);
                if world.tiles.get(x + 2, y).expect("liquid update").liquid != num as u8
                    || tile5.liquid != num as u8
                {
                    world.tiles.get_mut(x + 2, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x + 2, y);
                }
                tile5.liquid = num as u8;
            } else {
                num = f32::from(left.liquid)
                    + f32::from(right.liquid)
                    + f32::from(tile5.liquid)
                    + num2 as f32;
                num = round_even(num / 3.0);
                if num == 254.0 && rng.next_below(30) == 0 {
                    num = 255.0;
                }
                set_liquid_type(world, x - 1, y, tile5.liquid_type);
                if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8 {
                    world.tiles.get_mut(x - 1, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x - 1, y);
                }
                set_liquid_type(world, x + 1, y, tile5.liquid_type);
                if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8 {
                    world.tiles.get_mut(x + 1, y).expect("liquid update").liquid = num as u8;
                    add_water(world, state, x + 1, y);
                }
                tile5.liquid = num as u8;
            }
        } else if flag2 {
            num = f32::from(left.liquid) + f32::from(tile5.liquid) + num2 as f32;
            num = round_even(num / 2.0);
            if world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8 {
                world.tiles.get_mut(x - 1, y).expect("liquid update").liquid = num as u8;
            }
            set_liquid_type(world, x - 1, y, tile5.liquid_type);
            if tile5.liquid != num as u8
                || world.tiles.get(x - 1, y).expect("liquid update").liquid != num as u8
            {
                add_water(world, state, x - 1, y);
            }
            tile5.liquid = num as u8;
        } else if flag3 {
            num = f32::from(right.liquid) + f32::from(tile5.liquid) + num2 as f32;
            num = round_even(num / 2.0);
            if world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8 {
                world.tiles.get_mut(x + 1, y).expect("liquid update").liquid = num as u8;
            }
            set_liquid_type(world, x + 1, y, tile5.liquid_type);
            if tile5.liquid != num as u8
                || world.tiles.get(x + 1, y).expect("liquid update").liquid != num as u8
            {
                add_water(world, state, x + 1, y);
            }
            tile5.liquid = num as u8;
        }
    }

    world.tiles.get_mut(x, y).expect("liquid update").liquid = tile5.liquid;
    if tile5.liquid != liquid {
        if tile5.liquid == 254 && liquid == u8::MAX {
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
