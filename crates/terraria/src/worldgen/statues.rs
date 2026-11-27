//! Pass 58: `Statues`.
//!
//! Ports the inline `GenPassNameID.Statues` callback. Only the normal-seed
//! branch runs: `noTrapsWorldGen`, `skyblockWorldGen`, `remixWorldGen` and
//! `Main.starGame` are off, so the count is `statueList.Length * 2` scaled by
//! width. `PlaceTile` is reduced to the paths this pass reaches: `Place2xX`
//! for statues and `Place1x1` for the dart traps.

use super::World;
use crate::placement;
use crate::utilities::UnifiedRandom;

/// `StatuesWithTraps` (`GenVars.cs`).
const STATUES_WITH_TRAPS: [usize; 4] = [4, 7, 10, 18];
/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;

/// `WorldGen.SetupStatueList`.
fn statue_list() -> Vec<(u16, i32)> {
    let mut list: Vec<(u16, i32)> = (0..44).map(|i| (105, i)).collect();
    list[34] = (349, 0);
    list[43] = (105, 50);
    for style in [
        63, 64, 65, 66, 68, 69, 70, 71, 72, 73, 75, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61,
        62, 77, 78, 67, 74, 37, 2,
    ] {
        list.push((105, style));
    }
    list
}

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
    let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
    if f64::from(y) > ocean_level {
        return false;
    }
    x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE
}

/// `WorldGen.PlaceStatueTrap`.
fn place_statue_trap(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
    if !world.tiles.in_world(x, y, 20) {
        return;
    }
    for i in -10..=10 {
        for j in -10..=10 {
            let below = world.tiles.get(x + i, y + j + 1).copied();
            let target = world.tiles.get(x + i, y + j).copied();
            let (Some(below), Some(target)) = (below, target) else {
                continue;
            };
            if !target.active
                && placement::solid_tile2_exact(&world.tiles, x + i, y + j + 1)
                && below.tile_type != 162
            {
                placement::place_tile_with_style_and_rng(
                    &mut world.tiles,
                    rng,
                    x + i,
                    y + j,
                    135,
                    0,
                    false,
                );
                if world
                    .tiles
                    .get(x + i, y + j)
                    .is_some_and(|tile| tile.active && tile.tile_type == 135)
                {
                    return;
                }
            }
        }
    }
}

/// The `GenPassNameID.Statues` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let statue_list = statue_list();
    let scale = f64::from(max_x) / 4200.0;
    let count = ((statue_list.len() * 2) as f64 * scale) as i32;
    let max_attempts = 10000;
    let min_y = ((world.main_world_surface * 2.0 + world.main_rock_layer) as i32) / 3;

    let mut num = 0usize;
    for _ in 0..count {
        if num >= statue_list.len() {
            num = 0;
        }
        let (tile_type, style) = statue_list[num];
        let mut done = false;
        let mut attempts = 0;
        while !done {
            let mut x = rng.next_range(20, max_x - 20);
            let mut y = rng.next_range(min_y, max_y - 300);
            let mut retries = 100;
            while ocean_depths(world, x, y) {
                retries -= 1;
                if retries <= 0 {
                    break;
                }
                x = rng.next_range(20, max_x - 20);
                y = rng.next_range(min_y, max_y - 300);
            }
            if retries <= 0 {
                done = true;
            } else {
                while !world
                    .tiles
                    .get(x, y)
                    .is_some_and(|tile| tile.active)
                {
                    y += 1;
                    if y >= max_y {
                        break;
                    }
                }
                if y >= max_y {
                    done = true;
                } else {
                    y -= 1;
                    let tile = world.tiles.get(x, y).copied().expect("in-world tile");
                    let mut place = true;
                    if tile.active
                        && placement::is_frame_important(tile.tile_type)
                        && !placement::is_cut(tile.tile_type)
                    {
                        place = false;
                    }
                    if place && tile.liquid > 0 && tile.liquid_type == 3 {
                        place = false;
                    }
                    if place {
                        placement::place_tile_with_style_and_rng(
                            &mut world.tiles,
                            rng,
                            x,
                            y,
                            tile_type,
                            style,
                            true,
                        );
                    }
                    let tile = world.tiles.get(x, y).copied().expect("in-world tile");
                    if tile.active && tile.tile_type == tile_type {
                        done = true;
                        if STATUES_WITH_TRAPS.contains(&num) {
                            place_statue_trap(world, rng, x, y);
                        }
                        num += 1;
                    } else {
                        attempts += 1;
                        if attempts >= max_attempts {
                            done = true;
                        }
                    }
                }
            }
        }
    }
}
