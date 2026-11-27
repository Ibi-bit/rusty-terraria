//! Pass 100 (the 101st executed pass): `TileCleanup`.
//!
//! Ports the normal-seed inline `GenPassNameID.TileCleanup` callback. The
//! world has 100 completed passes in `wg100-v2-a.trtl`; `Skyblock`,
//! `drunkWorldGen` and `SecretSeed.extraLiquid` are off, `crimson` comes from
//! `Reset`, and `Main.tileSolid[379]` is cleared for the duration of the
//! per-tile loop and restored after it.
//!
//! `Main.tileSolid` overrides left by earlier passes at this point are `481`,
//! `482`, `483`, `484` and `659` non-solid; the boulder and cloud restores ran
//! in `Piles` and `BeeLarvaInBeehives` restored `162`/`232`. The chest branch
//! rewrites the same frame coordinates the pass already recorded; the special
//! first-item styles (`23`-`27`) are all absent from this world, so
//! `Chest.FindChest` returning `-1` is enough for the replay.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

/// `TileID.Sets.SaveSlopes`: computed once from the default solidity table.
fn save_slopes(tile_type: u16) -> bool {
    is_solid(tile_type) || matches!(tile_type, 131 | 336 | 340 | 341 | 342 | 343 | 344 | 351)
}

/// `TileID.Sets.SlowlyDiesInWater`.
fn slowly_dies_in_water(tile_type: u16) -> bool {
    matches!(
        tile_type,
        3 | 20 | 24 | 27 | 73 | 80 | 110 | 201 | 529 | 530 | 590 | 595 | 615 | 637
    )
}

/// `TileID.Sets.Platforms`.
fn is_platform(tile_type: u16) -> bool {
    matches!(tile_type, 19 | 427 | 435 | 436 | 437 | 438 | 439)
}

/// `TileID.Sets.BasicChest`.
fn basic_chest(tile_type: u16) -> bool {
    matches!(tile_type, 21 | 467)
}

/// `TileID.Sets.Conversion.Sandstone`.
fn sandstone(tile_type: u16) -> bool {
    matches!(tile_type, 396 | 400 | 401 | 403)
}

/// `TileID.Sets.Conversion.HardenedSand`.
fn hardened_sand(tile_type: u16) -> bool {
    matches!(tile_type, 397 | 398 | 399 | 402)
}

/// `WallID.Sets.WallTypeToTerrainTileType`.
fn wall_terrain_tile(wall: u16) -> u16 {
    match wall {
        40 => 147,
        71 => 161,
        15 => 59,
        86 => 225,
        3 => 25,
        83 => 203,
        178 => 367,
        180 => 368,
        _ => 0,
    }
}

/// `Main.tileSolid[type]` while `TileCleanup` runs; `SolidTile` sees `379`
/// cleared by the pass itself.
fn tile_solid(world: &World, tile_type: u16) -> bool {
    match tile_type {
        379 | 481 | 482 | 483 | 659 => false,
        484 => world.solid_484,
        _ => is_solid(tile_type),
    }
}

/// `Main.tileSolidTop[type]`.
fn tile_solid_top(tile_type: u16) -> bool {
    SOLID_TOP.get(tile_type as usize).copied().unwrap_or(false)
}

/// `WorldGen.SolidTile(x, y)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    tile.active
        && tile_solid(world, tile.tile_type)
        && !tile_solid_top(tile.tile_type)
        && !world.tiles.half_brick(x, y)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.in_active(x, y)
}

fn active(world: &World, x: i32, y: i32) -> bool {
    world.tiles.get(x, y).expect("tile cleanup cell").active
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
    world.tiles.get(x, y).expect("tile cleanup cell").tile_type
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
    world.tiles.get(x, y).expect("tile cleanup cell").wall
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
    world.tiles.get(x, y).expect("tile cleanup cell").liquid
}

fn liquid_kind(world: &World, x: i32, y: i32) -> u8 {
    world
        .tiles
        .get(x, y)
        .expect("tile cleanup cell")
        .liquid_type
}

fn set_active(world: &mut World, x: i32, y: i32, value: bool) {
    world.tiles.get_mut(x, y).expect("tile cleanup cell").active = value;
}

fn set_type(world: &mut World, x: i32, y: i32, value: u16) {
    world
        .tiles
        .get_mut(x, y)
        .expect("tile cleanup cell")
        .tile_type = value;
}

fn set_liquid(world: &mut World, x: i32, y: i32, value: u8) {
    world.tiles.get_mut(x, y).expect("tile cleanup cell").liquid = value;
}

fn set_frames(world: &mut World, x: i32, y: i32, frame_x: i16, frame_y: i16) {
    world.tiles.set_frame(x, y, frame_x, frame_y);
}

fn set_slope(world: &mut World, x: i32, y: i32, value: u8) {
    world.tiles.set_slope(x, y, value);
}

fn set_half_brick(world: &mut World, x: i32, y: i32, value: bool) {
    world.tiles.set_half_brick(x, y, value);
}

/// `Tile.ClearSlope()`.
fn clear_slope(world: &mut World, x: i32, y: i32) {
    set_slope(world, x, y, 0);
    set_half_brick(world, x, y, false);
}

/// `Tile.topSlope()`.
fn top_slope(slope: u8) -> bool {
    matches!(slope, 1 | 2)
}

/// `Tile.leftSlope()`.
fn left_slope(slope: u8) -> bool {
    matches!(slope, 2 | 4)
}

/// `Tile.rightSlope()`.
fn right_slope(slope: u8) -> bool {
    matches!(slope, 1 | 3)
}

/// `Tile.halfBrick()`.
fn half_brick(world: &World, x: i32, y: i32) -> bool {
    world.tiles.half_brick(x, y)
}

/// `WorldGen.KillTile`'s durable effect for the simple plants this pass
/// reaches: deactivate, clear the half brick and write `-1` frames.
fn kill_tile(world: &mut World, x: i32, y: i32) {
    if !active(world, x, y) {
        return;
    }
    set_active(world, x, y, false);
    set_half_brick(world, x, y, false);
    set_frames(world, x, y, -1, -1);
    set_in_active(world, x, y, false);
    set_type(world, x, y, 0);
}

fn set_in_active(world: &mut World, x: i32, y: i32, value: bool) {
    world.tiles.set_in_active(x, y, value);
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let crimson = world.gen.crimson;

    for i in 0..max_x {
        for j in 0..max_y {
            let tile = world.tiles.get(i, j).expect("tile cleanup cell");
            if !tile.active || !save_slopes(tile.tile_type) {
                clear_slope(world, i, j);
            }
        }
    }

    for k in 40..max_x - 40 {
        for l in 40..max_y - 40 {
            let slope = world.tiles.slope(k, l);
            if active(world, k, l)
                && top_slope(slope)
                && ((left_slope(slope) && active(world, k + 1, l) && half_brick(world, k + 1, l))
                    || (right_slope(slope)
                        && active(world, k - 1, l)
                        && half_brick(world, k - 1, l)))
            {
                set_slope(world, k, l, 0);
                set_half_brick(world, k, l, true);
            }

            if active(world, k, l)
                && liquid(world, k, l) > 0
                && slowly_dies_in_water(tile_type(world, k, l))
            {
                kill_tile(world, k, l);
            }

            if !active(world, k, l)
                && liquid(world, k, l) == 0
                && rng.next_below(3) != 0
                && solid_tile(world, k, l - 1)
            {
                let num = rng.next_range(15, 21);
                for num2 in (l - num..=l - 2).rev() {
                    if liquid(world, k, num2) >= 128 && liquid_kind(world, k, num2) != 3 {
                        let mut num3 = 373;
                        if liquid_kind(world, k, num2) == 1 {
                            num3 = 374;
                        } else if liquid_kind(world, k, num2) == 2 {
                            num3 = 375;
                        } else if liquid_kind(world, k, num2) == 3 {
                            num3 = 709;
                        }
                        let max_value = l - num2;
                        if rng.next_below(max_value) <= 1 {
                            if wall(world, k, l) == 86 {
                                num3 = 375;
                            }
                            set_type(world, k, l, num3);
                            set_frames(world, k, l, 0, 0);
                            set_active(world, k, l, true);
                            break;
                        }
                    }
                }

                if !active(world, k, l) {
                    let num = rng.next_range(3, 11);
                    for m in l + 1..=l + num {
                        if liquid(world, k, m) >= 200 && liquid_kind(world, k, m) != 3 {
                            let mut num4 = 373;
                            if liquid_kind(world, k, m) == 1 {
                                num4 = 374;
                            } else if liquid_kind(world, k, m) == 2 {
                                num4 = 375;
                            } else if liquid_kind(world, k, m) == 3 {
                                num4 = 709;
                            }
                            let num5 = m - l;
                            if rng.next_below(num5 * 3) <= 1 {
                                set_type(world, k, l, num4);
                                set_frames(world, k, l, 0, 0);
                                set_active(world, k, l, true);
                                break;
                            }
                        }
                    }
                }

                if !active(world, k, l) && rng.next_below(4) == 0 {
                    let above = tile_type(world, k, l - 1);
                    if sandstone(above) || hardened_sand(above) {
                        set_type(world, k, l, 461);
                        set_frames(world, k, l, 0, 0);
                        set_active(world, k, l, true);
                    }
                }
            }

            if wall(world, k, l) == 13 || wall(world, k, l) == 14 {
                set_liquid(world, k, l, 0);
            }

            if wall(world, k, l) == 87 {
                // `SecretSeed.extraLiquid` is off for a numeric seed.
                set_liquid(world, k, l, 0);
            }

            if active(world, k, l) {
                if tile_type(world, k, l) == 137 {
                    let num6 = i32::from(world.tiles.frame_y(k, l)) / 18;
                    if num6 <= 2 || num6 == 5 {
                        let mut num7 = -1;
                        if world.tiles.frame_x(k, l) >= 18 {
                            num7 = 1;
                        }
                        if half_brick(world, k + num7, l) || world.tiles.slope(k + num7, l) != 0 {
                            set_active(world, k + num7, l, false);
                        }
                    }
                } else if tile_type(world, k, l) == 162 {
                    let above_active = active(world, k, l - 1);
                    let below_active = active(world, k, l + 1);
                    let below_liquid = liquid(world, k, l + 1);
                    if !above_active
                        && !below_active
                        && below_liquid == 0
                        && wall(world, k, l) != 350
                    {
                        set_active(world, k, l, false);
                    }
                }

                if tile_type(world, k, l) == 31 {
                    let mut num8 = i32::from(world.tiles.frame_x(k, l)) / 18;
                    let mut num10 = k;
                    let num9 = if crimson { 1 } else { 0 };
                    num8 %= 2;
                    num10 -= num8;
                    let mut num11 = i32::from(world.tiles.frame_y(k, l)) / 18;
                    let mut num12 = 0;
                    let mut num13 = l;
                    num12 += num11 / 2;
                    num11 %= 2;
                    num13 -= num11;
                    for n in 0..2 {
                        for m in 0..2 {
                            let tx = num10 + n;
                            let ty = num13 + m;
                            set_active(world, tx, ty, true);
                            set_slope(world, tx, ty, 0);
                            set_half_brick(world, tx, ty, false);
                            set_type(world, tx, ty, 31);
                            set_frames(
                                world,
                                tx,
                                ty,
                                (n * 18 + 36 * num9) as i16,
                                (m * 18 + 36 * num12) as i16,
                            );
                        }
                    }
                }

                if tile_type(world, k, l) == 12 || tile_type(world, k, l) == 639 {
                    let kind = tile_type(world, k, l);
                    let mut num17 = i32::from(world.tiles.frame_x(k, l)) / 18;
                    let mut num18 = 0;
                    let mut num19 = k;
                    num18 += num17 / 2;
                    num17 %= 2;
                    num19 -= num17;
                    let mut num20 = i32::from(world.tiles.frame_y(k, l)) / 18;
                    let mut num21 = 0;
                    let mut num22 = l;
                    num21 += num20 / 2;
                    num20 %= 2;
                    num22 -= num20;
                    for a in 0..2 {
                        for b in 0..2 {
                            let tx = num19 + a;
                            let ty = num22 + b;
                            set_active(world, tx, ty, true);
                            set_slope(world, tx, ty, 0);
                            set_half_brick(world, tx, ty, false);
                            set_type(world, tx, ty, kind);
                            set_frames(
                                world,
                                tx,
                                ty,
                                (a * 18 + 36 * num18) as i16,
                                (b * 18 + 36 * num21) as i16,
                            );
                        }
                        let tx = num19 + a;
                        let ty = num22 + 2;
                        if !active(world, tx, ty) {
                            set_active(world, tx, ty, true);
                            set_type(world, tx, ty, wall_terrain_tile(wall(world, tx, ty)));
                        }
                        set_slope(world, tx, ty, 0);
                        set_half_brick(world, tx, ty, false);
                    }
                }

                if basic_chest(tile_type(world, k, l)) {
                    let mut num37 = i32::from(world.tiles.frame_x(k, l)) / 18;
                    let mut num38 = 0;
                    let kind = tile_type(world, k, l);
                    let mut num39 = k;
                    let num40 = l - i32::from(world.tiles.frame_y(k, l)) / 18;
                    while num37 >= 2 {
                        num38 += 1;
                        num37 -= 2;
                    }
                    num39 -= num37;
                    // `Chest.FindChest` special styles are absent from this world.
                    for a in 0..2 {
                        for b in 0..2 {
                            let tx = num39 + a;
                            let ty = num40 + b;
                            set_active(world, tx, ty, true);
                            set_slope(world, tx, ty, 0);
                            set_half_brick(world, tx, ty, false);
                            set_type(world, tx, ty, kind);
                            set_frames(
                                world,
                                tx,
                                ty,
                                (a * 18 + 36 * num38) as i16,
                                (b * 18) as i16,
                            );
                        }
                        let tx = num39 + a;
                        let ty = num40 + 2;
                        if !active(world, tx, ty) {
                            set_active(world, tx, ty, true);
                            set_type(world, tx, ty, wall_terrain_tile(wall(world, tx, ty)));
                        }
                        set_slope(world, tx, ty, 0);
                        set_half_brick(world, tx, ty, false);
                    }
                }

                if tile_type(world, k, l) == 28 {
                    let mut num46 = i32::from(world.tiles.frame_x(k, l)) / 18;
                    let mut num47 = 0;
                    let mut num48 = k;
                    while num46 >= 2 {
                        num47 += 1;
                        num46 -= 2;
                    }
                    num48 -= num46;
                    let mut num49 = i32::from(world.tiles.frame_y(k, l)) / 18;
                    let mut num50 = 0;
                    let mut num51 = l;
                    while num49 >= 2 {
                        num50 += 1;
                        num49 -= 2;
                    }
                    num51 -= num49;
                    for a in 0..2 {
                        for b in 0..2 {
                            let tx = num48 + a;
                            let ty = num51 + b;
                            set_active(world, tx, ty, true);
                            set_slope(world, tx, ty, 0);
                            set_half_brick(world, tx, ty, false);
                            set_type(world, tx, ty, 28);
                            set_frames(
                                world,
                                tx,
                                ty,
                                (a * 18 + 36 * num47) as i16,
                                (b * 18 + 36 * num50) as i16,
                            );
                        }
                        let tx = num48 + a;
                        let ty = num51 + 2;
                        if !active(world, tx, ty) {
                            set_active(world, tx, ty, true);
                            set_type(world, tx, ty, wall_terrain_tile(wall(world, tx, ty)));
                        }
                        set_slope(world, tx, ty, 0);
                        set_half_brick(world, tx, ty, false);
                    }
                }

                if tile_type(world, k, l) == 26 {
                    let mut num56 = i32::from(world.tiles.frame_x(k, l)) / 18;
                    let mut num58 = k;
                    let num59 = l - i32::from(world.tiles.frame_y(k, l)) / 18;
                    while num56 >= 3 {
                        num56 -= 3;
                    }
                    num58 -= num56;
                    // `drunkWorldGen` is off; only the crimson style matters.
                    let num57 = if crimson { 1 } else { 0 };
                    for num60 in 0..3 {
                        for num61 in 0..2 {
                            let tx = num58 + num60;
                            let ty = num59 + num61;
                            set_active(world, tx, ty, true);
                            set_slope(world, tx, ty, 0);
                            set_half_brick(world, tx, ty, false);
                            set_type(world, tx, ty, 26);
                            set_frames(
                                world,
                                tx,
                                ty,
                                (num60 * 18 + 54 * num57) as i16,
                                (num61 * 18) as i16,
                            );
                        }
                        let tx = num58 + num60;
                        let ty = num59 + 2;
                        if !active(world, tx, ty) {
                            set_active(world, tx, ty, true);
                            set_type(world, tx, ty, wall_terrain_tile(wall(world, tx, ty)));
                        }
                        let below_type = tile_type(world, tx, ty);
                        if (!tile_solid(world, below_type) || tile_solid_top(below_type))
                            && !is_platform(below_type)
                        {
                            set_type(world, tx, ty, wall_terrain_tile(wall(world, tx, ty)));
                        }
                        set_slope(world, tx, ty, 0);
                        set_half_brick(world, tx, ty, false);
                        let ty3 = num59 + 3;
                        if tile_type(world, tx, ty3) == 28
                            && i32::from(world.tiles.frame_y(tx, ty3)) % 36 >= 18
                        {
                            set_type(world, tx, ty3, 0);
                            set_active(world, tx, ty3, false);
                        }
                    }
                    for num64 in 0..3 {
                        let left_x = num58 - 1;
                        let left_y = num59 + num64;
                        let left_type = tile_type(world, left_x, left_y);
                        if (left_type == 28 || left_type == 12 || left_type == 639)
                            && i32::from(world.tiles.frame_x(left_x, left_y)) % 36 < 18
                        {
                            set_type(world, left_x, left_y, 0);
                            set_active(world, left_x, left_y, false);
                        }
                        let right_x = num58 + 3;
                        let right_y = num59 + num64;
                        let right_type = tile_type(world, right_x, right_y);
                        if (right_type == 28 || right_type == 12 || left_type == 639)
                            && i32::from(world.tiles.frame_x(right_x, right_y)) % 36 >= 18
                        {
                            set_type(world, right_x, right_y, 0);
                            set_active(world, right_x, right_y, false);
                        }
                    }
                }

                if tile_type(world, k, l) == 237 && tile_type(world, k, l + 1) == 232 {
                    set_type(world, k, l + 1, 226);
                }
            }
        }
    }
}
