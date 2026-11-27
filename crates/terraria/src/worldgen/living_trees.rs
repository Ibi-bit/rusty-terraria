//! `LivingTrees` generation pass.
//!
//! Ports the inline `GenPassNameID.LivingTrees` callback plus
//! `WorldGen.GrowLivingTree` and its helpers for the normal seed. `skyblock`,
//! `remix`, `drunk`, `tenthAnniversary`, `notTheBees`, `extraLivingTrees`,
//! `extraFloatingIslands`, `noSurface`, `errorWorld` and `dualDungeons` are off.

use super::World;
use crate::ids::tile;
use crate::placement;
use crate::utilities::UnifiedRandom;

const BEACH_DISTANCE: i32 = 380;
const LIVING_WOOD: u16 = 191;
const LEAVES: u16 = 192;
const DIRT: u16 = 0;
const STONE: u16 = 1;
const GRASS: u16 = 2;
const WOOD: u16 = 40;
const LIVING_WOOD_WALL: u16 = 244;

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

/// `TileID.Sets.Ore`.
fn is_ore(tile_type: u16) -> bool {
	matches!(
		tile_type,
		7 | 166 | 6 | 167 | 9 | 168 | 8 | 169 | 22 | 204 | 37 | 58 | 107 | 221 | 108 | 222 | 111 | 223 | 211
	)
}

/// `TileID.Sets.Clouds`.
fn is_cloud(tile_type: u16) -> bool {
	matches!(tile_type, 189 | 196 | 460 | 717 | 718 | 719)
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(tile_type, 138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !crate::world::tile_traits::SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

fn set_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = tile_type;
		tile.active = true;
	}
}

fn clear_active(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
	}
}

fn set_wall(world: &mut World, x: i32, y: i32, wall: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.wall = wall;
	}
}

fn is_tile_nearby(world: &World, x: i32, y: i32, tile_type: u16, distance: i32) -> bool {
	for i in x - distance..=x + distance {
		for j in y - distance..=y + distance {
			if world.tiles.in_world(i, j, 0)
				&& world
					.tiles
					.get(i, j)
					.is_some_and(|tile| tile.active && tile.tile_type == tile_type)
			{
				return true;
			}
		}
	}
	false
}

fn invalid_tile_for_piles_or_speleothems(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 2) {
		return false;
	}
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && is_boulder(tile.tile_type))
}

/// The `GenPassNameID.LivingTrees` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;

	let num = 200;
	let num3 = f64::from(max_x) / 4200.0;
	let mut num4 = rng.next_below((2.0 * num3) as i32 + 1);
	if num4 == 0 && rng.next_below(2) == 0 {
		num4 += 1;
	}
	let num2 = 0;

	for _ in 0..num4 {
		let mut flag = false;
		let mut num5 = 0;
		while !flag {
			num5 += 1;
			if num5 > max_x / 2 {
				flag = true;
			}
			let num6 = rng.next_range(BEACH_DISTANCE, max_x - BEACH_DISTANCE);
			if num6 <= max_x / 2 - num || num6 >= max_x / 2 + num {
				let mut j = num2;
				while !active(world, num6, j) && f64::from(j) < world_surface {
					j += 1;
				}
				if f64::from(j) >= world_surface {
					continue;
				}
				if tile_type(world, num6, j) == DIRT {
					j -= 1;
					if j > 150 {
						let mut flag2 = true;
						if is_tile_nearby(world, num6, j, LIVING_WOOD, 10)
							|| is_tile_nearby(world, num6, j, LEAVES, 10)
						{
							flag2 = false;
						}
						if flag2 {
							for k in num6 - 50..num6 + 50 {
								for l in j - 50..j + 50 {
									if active(world, k, l) {
										if matches!(
											tile_type(world, k, l),
											41 | 43 | 44 | 481 | 482 | 483
										) {
											flag2 = false;
										} else if matches!(
											tile_type(world, k, l),
											189 | 196 | 460 | 717 | 718 | 719
										) {
											flag2 = false;
										}
									}
								}
							}
						}
						for m in 0..world.gen.num_m_caves {
							if num6 > world.gen.m_cave_x[m as usize] - 50
								&& num6 < world.gen.m_cave_x[m as usize] + 50
							{
								flag2 = false;
								break;
							}
						}
						if flag2 {
							flag = grow_living_tree(world, rng, num6, j, false);
							if flag {
														for n in -1..=1 {
									if n != 0 {
										let mut num7 = num6;
										let num8 = rng.next_below(4);
										for _ in 0..num8 {
											num7 += rng.next_range(13, 31) * n;
											if num7 <= max_x / 2 - num || num7 >= max_x / 2 + num {
												let mut num10 = j;
												if active(world, num7, num10) {
													while num10 > 0 && active(world, num7, num10) {
														num10 -= 1;
													}
												} else {
													while num10 < max_y - 1
														&& !active(world, num7, num10)
													{
														num10 += 1;
													}
													num10 -= 1;
												}
												let mut flag2 = true;
												for num11 in num6 - 50..num6 + 50 {
													for num12 in j - 50..j + 50 {
														if active(world, num11, num12) {
															if matches!(
																tile_type(world, num11, num12),
																41 | 43 | 44 | 481 | 482 | 483
															) {
																flag2 = false;
															} else if matches!(
																tile_type(world, num11, num12),
																189 | 196 | 460 | 717 | 718 | 719
															) {
																flag2 = false;
															}
														}
													}
												}
												if flag2 {
													grow_living_tree(world, rng, num7, num10, true);
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `WorldGen.GrowLivingTree`.
fn grow_living_tree(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, patch: bool) -> bool {
	let mut j = j;
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;

	if !solid_tile(world, i, j + 1) {
		return false;
	}
	if active(world, i, j) {
		return false;
	}
	let base = tile_type(world, i, j + 1);
	if base != DIRT && base != GRASS && base != STONE && base != WOOD && !is_ore(base) {
		return false;
	}
	if j < 150 {
		return false;
	}

	let mut num3 = i - rng.next_range(2, 3);
	let mut num4 = i + rng.next_range(2, 3);
	if rng.next_below(5) == 0 {
		if rng.next_below(2) == 0 {
			num3 -= 1;
		} else {
			num4 += 1;
		}
	}
	let num5 = num4 - num3;
	let mut flag = num5 >= 4;
	let mut num6 = i - 50;
	let mut num7 = i + 50;
	if patch {
		num6 = i - 20;
		num7 = i + 20;
		num3 = i - rng.next_range(1, 3);
		num4 = i + rng.next_range(1, 3);
		flag = num5 >= 4;
	}

	let num8 = 5;
	for k in num6..=num7 {
		for l in num8..j - 5 {
			if active(world, k, l) {
				if !patch {
					return false;
				}
				let t = tile_type(world, k, l);
				if t != GRASS && t != DIRT && t != STONE && t != LIVING_WOOD && t != LEAVES
					&& t != 383 && t != 384
				{
					return false;
				}
			}
		}
	}

	let mut num9 = num3;
	let mut num10 = num4;
	let mut minl = num3;
	let mut minr = num4;
	let mut num11 = j;
	let mut flag2 = true;
	let mut num12 = rng.next_range(-8, -4);
	let mut num13 = rng.next_below(2);
	let mut num14 = rng.next_range(5, 15);
	let max_value = 2;

	let mut array1: Vec<i32> = Vec::with_capacity(1000);
	let mut array2: Vec<i32> = Vec::with_capacity(1000);
	let mut array3: Vec<i32> = Vec::with_capacity(1000);
	let mut array4: Vec<i32> = Vec::with_capacity(1000);
	let mut num = 0usize;
	let mut array5: Vec<i32> = Vec::with_capacity(2000);
	let mut array6: Vec<i32> = Vec::with_capacity(2000);
	let mut array7: Vec<bool> = Vec::with_capacity(2000);
	let mut num2 = 0usize;

	while flag2 {
		num12 += 1;
		if num12 > num14 {
			num14 = rng.next_range(5, 15);
			num12 = 0;
			push(&mut array2, num, num11 + rng.next_below(5));
			if rng.next_below(5) == 0 {
				num13 = if num13 == 0 { 1 } else { 0 };
			}
			if num13 == 0 {
				push(&mut array3, num, -1);
				push(&mut array1, num, num3);
				push(&mut array4, num, num4 - num3);
				if rng.next_below(max_value) == 0 {
					num3 += 1;
				}
				num9 += 1;
				num13 = 1;
			} else {
				push(&mut array3, num, 1);
				push(&mut array1, num, num4);
				push(&mut array4, num, num4 - num3);
				if rng.next_below(max_value) == 0 {
					num4 -= 1;
				}
				num10 -= 1;
				num13 = 0;
			}
			if num9 == num10 {
				flag2 = false;
			}
			num += 1;
		}

		for m in num3..=num4 {
			if !wall_dungeon(wall(world, m, num11)) {
				set_tile(world, m, num11, LIVING_WOOD);
				world.tiles.set_half_brick(m, num11, false);
			}
		}
		num11 -= 1;
	}

	for num15 in 0..num.saturating_sub(1) {
		let num16 = array1[num15] + array3[num15];
		let mut num17 = array2[num15];
		let mut num18 = (f64::from(array4[num15])
			* (1.0 + f64::from(rng.next_range(20, 30)) * 0.1)) as i32;
		if !wall_dungeon(wall(world, num16, num17 + 1)) {
			set_tile(world, num16, num17 + 1, LIVING_WOOD);
			world.tiles.set_half_brick(num16, num17 + 1, false);
		}
		let mut num16 = num16;
		let mut num19 = rng.next_range(3, 5);
		while num18 > 0 {
			num18 -= 1;
			if !wall_dungeon(wall(world, num16, num17)) {
				set_tile(world, num16, num17, LIVING_WOOD);
				world.tiles.set_half_brick(num16, num17, false);
			}
			if rng.next_below(10) == 0 {
				num17 = if rng.next_below(2) != 0 {
					num17 + 1
				} else {
					num17 - 1
				};
			} else {
				num16 += array3[num15];
			}
			if num19 > 0 {
				num19 -= 1;
			} else if rng.next_below(2) == 0 {
				num19 = rng.next_range(2, 5);
				if !wall_dungeon(wall(world, num16, num17)) {
					if rng.next_below(2) == 0 {
						set_tile(world, num16, num17, LIVING_WOOD);
						set_tile(world, num16, num17 - 1, LIVING_WOOD);
						world.tiles.set_half_brick(num16, num17, false);
						world.tiles.set_half_brick(num16, num17 - 1, false);
						push(&mut array5, num2, num16);
						push(&mut array6, num2, num17);
						push(&mut array7, num2, false);
						num2 += 1;
					} else {
						set_tile(world, num16, num17, LIVING_WOOD);
						set_tile(world, num16, num17 + 1, LIVING_WOOD);
						world.tiles.set_half_brick(num16, num17, false);
						world.tiles.set_half_brick(num16, num17 + 1, false);
						push(&mut array5, num2, num16);
						push(&mut array6, num2, num17);
						push(&mut array7, num2, false);
						num2 += 1;
					}
				}
			}
			if num18 == 0 {
				push(&mut array5, num2, num16);
				push(&mut array6, num2, num17);
				push(&mut array7, num2, false);
				num2 += 1;
			}
		}
	}

	let mut num20 = (num3 + num4) / 2;
	let mut num21 = num11;
	let mut num22 = rng.next_range(num5 * 3, num5 * 5);
	let mut num23 = 0;
	let mut num24 = 0;
	while num22 > 0 && num21 >= 30 {
		if !wall_dungeon(wall(world, num20, num21)) {
			set_tile(world, num20, num21, LIVING_WOOD);
			world.tiles.set_half_brick(num20, num21, false);
		}
		if num23 > 0 {
			num23 -= 1;
		}
		if num24 > 0 {
			num24 -= 1;
		}
		for num25 in -1..2 {
			if num25 == 0
				|| ((num25 >= 0 || num23 != 0) && (num25 <= 0 || num24 != 0))
				|| rng.next_below(2) != 0
			{
				continue;
			}
			let mut num26 = num20;
			let mut num27 = num21;
			let mut num28 = rng.next_range(num5, num5 * 3);
			if num25 < 0 {
				num23 = rng.next_range(3, 5);
			}
			if num25 > 0 {
				num24 = rng.next_range(3, 5);
			}
			let mut num29 = 0;
			while num28 > 0 {
				num28 -= 1;
				num26 += num25;
				if !wall_dungeon(wall(world, num26, num27)) {
					set_tile(world, num26, num27, LIVING_WOOD);
					world.tiles.set_half_brick(num26, num27, false);
				}
				if num28 == 0 {
					push(&mut array5, num2, num26);
					push(&mut array6, num2, num27);
					push(&mut array7, num2, true);
					num2 += 1;
				}
				if rng.next_below(5) == 0 {
					num27 = if rng.next_below(2) != 0 {
						num27 + 1
					} else {
						num27 - 1
					};
					if !wall_dungeon(wall(world, num26, num27)) {
						set_tile(world, num26, num27, LIVING_WOOD);
						world.tiles.set_half_brick(num26, num27, false);
					}
				}
				if num29 > 0 {
					num29 -= 1;
				} else if rng.next_below(3) == 0 {
					num29 = rng.next_range(2, 4);
					let num30 = num26;
					let num31 = if rng.next_below(2) != 0 {
						num27 + 1
					} else {
						num27 - 1
					};
					if !wall_dungeon(wall(world, num30, num31)) {
						set_tile(world, num30, num31, LIVING_WOOD);
						world.tiles.set_half_brick(num30, num31, false);
					}
					push(&mut array5, num2, num30);
					push(&mut array6, num2, num31);
					push(&mut array7, num2, true);
					num2 += 1;
					push(&mut array5, num2, num30 + rng.next_range(-5, 6));
					push(&mut array6, num2, num31 + rng.next_range(-5, 6));
					push(&mut array7, num2, true);
					num2 += 1;
				}
			}
		}
		push(&mut array5, num2, num20);
		push(&mut array6, num2, num21);
		push(&mut array7, num2, false);
		num2 += 1;
		if rng.next_below(4) == 0 {
			num20 = if rng.next_below(2) != 0 {
				num20 + 1
			} else {
				num20 - 1
			};
			if !wall_dungeon(wall(world, num20, num21)) {
				set_tile(world, num20, num21, LIVING_WOOD);
				world.tiles.set_half_brick(num20, num21, false);
			}
		}
		num21 -= 1;
		num22 -= 1;
	}

	for num32 in minl..=minr {
		let mut num33 = rng.next_range(1, 6);
		let mut num34 = j + 1;
		while num33 > 0 {
			if solid_tile(world, num32, num34) {
				num33 -= 1;
			}
			set_tile(world, num32, num34, LIVING_WOOD);
			world.tiles.set_half_brick(num32, num34, false);
			num34 += 1;
		}
		let num35 = num34;
		let num36 = rng.next_range(2, num5 + 1);
		for _ in 0..num36 {
			num34 = num35;
			let num38 = (minl + minr) / 2;
			let mut num39 = if num32 >= num38 { 1 } else { -1 };
			if num32 == num38 || (num5 > 6 && (num32 == num38 - 1 || num32 == num38 + 1)) {
				num39 = 0;
			}
			let num41 = num39;
			let mut num42 = num32;
			num33 = rng.next_range((f64::from(num5) * 3.5) as i32, num5 * 6);
			let mut num40 = 1;
			while num33 > 0 {
				num33 -= 1;
				num42 += num39;
				if wall(world, num42, num34) != LIVING_WOOD_WALL {
					set_tile(world, num42, num34, LIVING_WOOD);
					world.tiles.set_half_brick(num42, num34, false);
				}
				num34 += num40;
				if wall(world, num42, num34) != LIVING_WOOD_WALL {
					set_tile(world, num42, num34, LIVING_WOOD);
					world.tiles.set_half_brick(num42, num34, false);
				}
				if !active(world, num42, num34 + 1) {
					num39 = 0;
					num40 = 1;
				}
				if rng.next_below(3) == 0 {
					if num41 < 0 {
						num39 = if num39 == 0 { -1 } else { 0 };
					} else {
						num39 = if num41 <= 0 {
							rng.next_range(-1, 2)
						} else if num39 == 0 {
							1
						} else {
							0
						};
					}
				}
				if rng.next_below(3) == 0 {
					num40 = if num40 == 0 { 1 } else { 0 };
				}
			}
		}
	}

	for num43 in 0..num2 {
		let mut num44 = rng.next_range(5, 8);
		num44 = (f64::from(num44) * (1.0 + f64::from(num5) * 0.05)) as i32;
		if array7[num43] {
			num44 = rng.next_range(6, 12) + num5;
		}
		let num45 = array5[num43] - num44 * 2;
		let num46 = array5[num43] + num44 * 2;
		let num47 = array6[num43] - num44 * 2;
		let num48 = array6[num43] + num44 * 2;
		let num49 = 2.0 - f64::from(rng.next_below(5)) * 0.1;
		for num50 in num45..=num46 {
			for num51 in num47..=num48 {
				if !can_place_leaves(world, num50, num51) {
					continue;
				}
				if array7[num43] {
					let dx = f64::from(array5[num43] - num50);
					let dy = f64::from(array6[num43] - num51);
					let length = (dx * dx + dy * dy).sqrt();
					if length < f64::from(num44) * 0.9 {
						set_tile(world, num50, num51, LEAVES);
						world.tiles.set_half_brick(num50, num51, false);
					}
				} else if (f64::from((array5[num43] - num50).abs())
					+ f64::from((array6[num43] - num51).abs()) * num49)
					< f64::from(num44)
				{
					set_tile(world, num50, num51, LEAVES);
					world.tiles.set_half_brick(num50, num51, false);
				}
			}
			if rng.next_below(30) == 0 {
				let mut num52 = num47;
				if world.tiles.in_world(num50, num52, 5) && !active(world, num50, num52) {
					while !active(world, num50, num52 + 1) && num52 < num48 {
						num52 += 1;
					}
					if tile_type(world, num50, num52 + 1) == LEAVES {
						let style = rng.next_range(50, 52);
						clear_place_target(world, num50, num52);
						place_3x2(world, num50, num52, 187, style);
						square_tile_frame_187(world, num50, num52);
					}
				}
			}
			if array7[num43] || rng.next_below(15) != 0 {
				continue;
			}
			let mut num53 = num48;
			let num54 = num53 + 100;
			if active(world, num50, num53) {
				continue;
			}
			while !active(world, num50, num53 + 1) && num53 < num54 {
				num53 += 1;
			}
			if tile_type(world, num50, num53 + 1) == LEAVES {
				continue;
			}
			if rng.next_below(2) == 0 {
				let style = rng.next_range(47, 50);
				clear_place_target(world, num50, num53);
				place_3x2(world, num50, num53, 187, style);
				square_tile_frame_187(world, num50, num53);
				continue;
			}
			let num55 = rng.next_below(2);
			let mut pile_style = 72;
			if num55 == 1 {
				pile_style = rng.next_range(59, 62);
			}
			place_small_pile(world, num50, num53, pile_style, num55, 185);
		}
	}

	if flag {
		let mut flag4 = false;
		let num56 = j;
		let num57 = j + 20;
		for num58 in num56..num57 {
			if f64::from(num58) >= world_surface - 2.0 {
				break;
			}
			for num59 in minl..=minr {
				if wall(world, num59, num58) == 0 && !solid_tile(world, num59, num58) {
					flag4 = true;
					break;
				}
			}
		}
		if !flag4 {
			make_passage(world, rng, j, num5, &mut minl, &mut minr, patch);
		}
	}

	true
}

fn push<T: Copy>(array: &mut Vec<T>, index: usize, value: T) {
	if index >= array.len() {
		array.resize(index + 1, value);
	}
	array[index] = value;
}

/// `WorldGen.GrowLivingTree_CanPlaceLeaves`.
fn can_place_leaves(world: &World, i: i32, j: i32) -> bool {
	if !world.tiles.in_world(i, j, 5) {
		return false;
	}
	let Some(tile) = world.tiles.get(i, j) else {
		return false;
	};
	if tile.wall == LIVING_WOOD_WALL || tile.wall == 78 || wall_dungeon(tile.wall) {
		return false;
	}
	if !tile.active {
		return true;
	}
	if tile.tile_type == LIVING_WOOD || is_cloud(tile.tile_type) {
		return false;
	}
	true
}

/// `WorldGen.GrowLivingTree_HorizontalTunnel`.
fn horizontal_tunnel(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;
	let mut num = i;
	let mut num2 = i;
	let num3 = 80;
	let mut flag;
	let mut num4 = 1;
	if rng.next_below(2) == 0 {
		num4 *= -1;
	}
	let mut k = 0;
	while k < 2 {
		flag = false;
		if num == i && num4 > 0 {
			let mut l = i + 5;
			while l < i + num3 {
				if !world.tiles.in_world(l, j, 10) {
					return false;
				}
				if f64::from(j) < world_surface {
					let mut m = j - 7;
					while m <= j + 7 && wall(world, l, m) != 0 {
						m += 1;
					}
				}
				if tile_type(world, l, j) == 48 {
					flag = true;
					break;
				}
				if tile_type(world, l, j) == LIVING_WOOD {
					for n in j - 2..=j {
						if wall(world, l + 2, n) != LIVING_WOOD_WALL {
							flag = true;
						}
					}
					if !flag {
						k = 2;
						num2 = l + 2;
					}
					break;
				}
				if active(world, l, j) {
					l += 1;
					continue;
				}
				let mut flag2 = true;
				for num5 in j - 2..=j {
					if f64::from(j) < world_surface + 3.0
						&& (wall(world, l + 1, num5) == 0
							|| wall(world, l + 2, num5) == 0
							|| wall(world, l + 3, num5) == 0)
					{
						return false;
					}
					if active(world, l, num5)
						|| active(world, l + 1, num5)
						|| active(world, l + 2, num5)
					{
						flag2 = false;
					}
				}
				if flag2 {
					k = 2;
					num2 = l;
					break;
				}
				l += 1;
			}
		}
		flag = false;
		if num2 == i && num4 < 0 {
			let mut num6 = i - 5;
			while num6 > i - num3 {
				if !world.tiles.in_world(num6, j, 10) {
					return false;
				}
				if f64::from(j) < world_surface {
					let mut num7 = j - 7;
					while num7 <= j + 7 && wall(world, num6, num7) != 0 {
						num7 += 1;
					}
				}
				if tile_type(world, num6, j) == 48 {
					flag = true;
					break;
				}
				if tile_type(world, num6, j) == LIVING_WOOD {
					for num8 in j - 2..=j {
						if wall(world, num6 - 3, num8) != LIVING_WOOD_WALL {
							flag = true;
						}
					}
					if !flag {
						k = 2;
						num = num6 - 2;
					}
					break;
				}
				if !active(world, num6, j) {
					let mut flag3 = true;
					for num9 in j - 2..=j {
						if f64::from(j) < world_surface + 3.0
							&& (wall(world, num6 - 1, num9) == 0
								|| wall(world, num6 - 2, num9) == 0
								|| wall(world, num6 - 3, num9) == 0)
						{
							return false;
						}
						if active(world, num6, num9)
							|| active(world, num6 - 1, num9)
							|| active(world, num6 - 2, num9)
						{
							flag3 = false;
						}
					}
					if flag3 {
						k = 2;
						num = num6;
						break;
					}
				}
				num6 -= 1;
			}
		}
		num4 *= -1;
		k += 1;
	}
	if num == num2 {
		return false;
	}
	let mut flag4 = false;
	let mut flag5 = false;
	for num10 in j - 5..=j + 1 {
		for num11 in num..=num2 {
			let mut num12 = 2;
			if (num11 - num2).abs() > 3 && (num11 - num).abs() > 3 {
				num12 = 4;
			}
			let t = tile_type(world, num11, num10);
			if wall(world, num11, num10) != LIVING_WOOD_WALL
				&& t != 19
				&& t != 15
				&& t != 304
				&& t != 21
				&& t != 10
			{
				if !wall_dungeon(wall(world, num11, num10))
					&& (!active(world, num11, num10)
						|| (!wall_dungeon(wall(world, num11, num10 - 1))
							&& !wall_dungeon(wall(world, num11, num10 + 1))))
					&& (active(world, num11, num10)
						|| wall(world, num11, num10) != 34)
				{
					set_tile(world, num11, num10, LIVING_WOOD);
					world.tiles.set_half_brick(num11, num10, false);
				}
				if tile_type(world, num11, num10 - 1) == WOOD {
					world.tiles.get_mut(num11, num10 - 1).unwrap().tile_type = 0;
				}
				if tile_type(world, num11, num10 + 1) == WOOD {
					world.tiles.get_mut(num11, num10 + 1).unwrap().tile_type = 0;
				}
			}
			let below_type = tile_type(world, num11, num10 - 1);
			let above_type = tile_type(world, num11, num10 + 1);
			if num10 >= j - num12
				&& num10 <= j
				&& t != 19
				&& t != 15
				&& t != 304
				&& t != 21
				&& t != 10
				&& below_type != 15
				&& below_type != 304
				&& below_type != 21
				&& below_type != 10
				&& above_type != 10
			{
				if !wall_dungeon(wall(world, num11, num10)) {
					set_wall(world, num11, num10, LIVING_WOOD_WALL);
				}
				if let Some(tile) = world.tiles.get_mut(num11, num10) {
					tile.liquid = 0;
					tile.active = false;
				}
			}
			if num10 != j {
				continue;
			}
			let mut style = 7;
			if wall_dungeon(wall(world, num11, num10))
				|| wall_dungeon(wall(world, num11, num10 - 1))
				|| wall_dungeon(wall(world, num11, num10 - 2))
			{
				style = 13;
			}
			if num11 <= num + 4 && !flag4 {
				if tile_type(world, num11 - 1, num10) == 10
					|| tile_type(world, num11 + 1, num10) == 10
				{
					flag4 = true;
				} else if rng.next_below(3) == 0 {
					placement::place_tile_with_rng(
						&mut world.tiles,
						rng,
						num11,
						num10,
						10,
						false,
					);
					if tile_type(world, num11, num10) == 10 {
						flag4 = true;
					}
				}
			}
			if num11 < num2 - 4 || flag5 {
				continue;
			}
			if tile_type(world, num11 - 1, num10) == 10
				|| tile_type(world, num11 + 1, num10) == 10
			{
				flag5 = true;
			} else if rng.next_below(3) == 0 {
				placement::place_tile_with_rng(&mut world.tiles, rng, num11, num10, 10, false);
				if tile_type(world, num11, num10) == 10 {
					flag5 = true;
				}
			}
		}
	}
	let _ = max_x;
	true
}

/// `WorldGen.GrowLivingTree_MakePassage`.
fn make_passage(
	world: &mut World,
	rng: &mut UnifiedRandom,
	j: i32,
	w: i32,
	minl: &mut i32,
	minr: &mut i32,
	no_secret_room: bool,
) {
	let world_surface = world.main_world_surface;
	let max_y = world.tiles.height;
	let underworld_layer = max_y - 200;
	let mut flag = no_secret_room;
	let num = *minl;
	let num2 = *minr;
	let mut flag2 = false;
	let num3 = 5;
	let mut num4 = j - 6;
	let mut num5 = 50;
	let mut num6 = rng.next_range(400, 700);
	let mut num8 = 0;
	let mut flag3 = true;
	let mut num9 = rng.next_range(5, 16);

	while num6 > 0 {
		let threshold = underworld_layer + rng.next_range(15, 31);
		if num4 > threshold {
			num6 = 0;
		}
		num4 += 1;
		num6 -= 1;
		num5 -= 1;
		let num10 = (*minl + *minr) / 2;
		if !active(world, *minl, num4)
			&& wall(world, *minl, num4) == LIVING_WOOD_WALL
			&& !active(world, *minr, num4)
			&& wall(world, *minr, num4) == LIVING_WOOD_WALL
		{
			num6 = 0;
			break;
		}
		let mut num11 = 1;
		if num4 > j && w <= 4 {
			num11 += 1;
		}
		for i in *minl - num11..=*minr + num11 {
			if wall_dungeon(wall(world, i, num4)) {
				flag = true;
				flag2 = true;
			}
			if i > num10 - 2 && i <= num10 + 1 {
				if num4 > j - 4 {
					let mut flag4 = true;
					if !active(world, i, num4 + 1) && wall(world, i, num4 + 1) == 34 {
						flag4 = false;
					}
					let t = tile_type(world, i, num4);
					if t != 19
						&& t != 15
						&& t != 304
						&& t != 21
						&& t != 10
						&& tile_type(world, i, num4 - 1) != 15
						&& tile_type(world, i, num4 - 1) != 304
						&& tile_type(world, i, num4 - 1) != 21
						&& tile_type(world, i, num4 - 1) != 10
						&& tile_type(world, i, num4 + 1) != 10
					{
						clear_active(world, i, num4);
					}
					if !wall_dungeon(wall(world, i, num4))
						&& wall(world, i, num4) != 3
						&& wall(world, i, num4) != 83
					{
						set_wall(world, i, num4, LIVING_WOOD_WALL);
					}
					if !wall_dungeon(wall(world, i - 1, num4))
						&& (wall(world, i - 1, num4) > 0
							|| f64::from(num4) >= world_surface)
					{
						set_wall(world, i - 1, num4, LIVING_WOOD_WALL);
					}
					if !wall_dungeon(wall(world, i + 1, num4))
						&& (wall(world, i + 1, num4) > 0
							|| f64::from(num4) >= world_surface)
					{
						set_wall(world, i + 1, num4, LIVING_WOOD_WALL);
					}
					if num4 == j && i > num10 - 2 && i <= num10 + 1 && flag4 {
						clear_active(world, i, num4 + 1);
						placement::place_tile_with_rng(
							&mut world.tiles,
							rng,
							i,
							num4 + 1,
							19,
							false,
						);
					}
				}
			} else {
				let t = tile_type(world, i, num4);
				if t != 15
					&& t != 304
					&& t != 21
					&& t != 10
					&& tile_type(world, i - 1, num4) != 10
					&& tile_type(world, i + 1, num4) != 10
				{
					if !wall_dungeon(wall(world, i, num4))
						&& wall(world, i, num4) != 3
						&& wall(world, i, num4) != 83
						&& (active(world, i, num4) || wall(world, i, num4) != 34)
					{
						set_tile(world, i, num4, LIVING_WOOD);
						world.tiles.set_half_brick(i, num4, false);
					}
					if tile_type(world, i - 1, num4) == WOOD {
						world.tiles.get_mut(i - 1, num4).unwrap().tile_type = 0;
					}
					if tile_type(world, i + 1, num4) == WOOD {
						world.tiles.get_mut(i + 1, num4).unwrap().tile_type = 0;
					}
				}
				if num4 <= j && num4 > j - 4 && i > *minl - num11 && i <= *minr + num11 - 1
				{
					set_wall(world, i, num4, LIVING_WOOD_WALL);
				}
			}
		}
		num8 += 1;
		if num8 >= 6 {
			num8 = 0;
			let mut num12 = rng.next_below(3);
			if num12 == 0 {
				num12 = -1;
			}
			if flag3 {
				num12 = 2;
			}
			if num12 == -1 && wall(world, *minl - num3, num4) == LIVING_WOOD_WALL {
				num12 = 1;
			} else if num12 == 1 && wall(world, *minr + num3, num4) == LIVING_WOOD_WALL {
				num12 = -1;
			}
			if num12 == 2 {
				flag3 = false;
				let mut style = 23;
				if wall_dungeon(wall(world, *minl, num4 + 1))
					|| wall_dungeon(wall(world, *minl + 1, num4 + 1))
					|| wall_dungeon(wall(world, *minl + 2, num4 + 1))
				{
					style = 12;
				}
				for k in *minl..=*minr {
					if k > num10 - 2 && k <= num10 + 1 {
						clear_active(world, k, num4 + 1);
						placement::place_tile_with_rng(
							&mut world.tiles,
							rng,
							k,
							num4 + 1,
							19,
							false,
						);
					}
				}
				let _ = style;
			} else {
				*minl += num12;
				*minr += num12;
			}
			if no_secret_room {
				num9 -= 1;
				if num9 <= 0 {
					num9 = if !horizontal_tunnel(world, rng, num10, num4) {
						rng.next_range(2, 11)
					} else {
						rng.next_range(5, 21)
					};
				}
			}
			if num5 <= 0 && !flag {
				flag = true;
				passage_room(world, rng, *minl, *minr, num4);
			}
		}
		if flag2 {
			let mut flag5 = true;
			for l in *minl..=*minr {
				for m in num4 + 1..=num4 + 2 {
					if solid_tile(world, l, m) {
						flag5 = false;
					}
				}
			}
			if flag5 {
				num6 = 0;
			}
		} else {
			if num5 > 0 {
				continue;
			}
			let mut flag6 = true;
			for n in *minl..=*minr {
				for num13 in num4 + 1..=num4 + 4 {
					if solid_tile(world, n, num13) {
						flag6 = false;
					}
				}
			}
			if flag6 {
				num6 = 0;
			}
		}
	}
	*minl = num;
	*minr = num2;
	for num14 in *minl..=*minr {
		for num15 in j - 3..=j {
			clear_active(world, num14, num15);
			let mut flag7 = true;
			for num16 in num14 - 1..=num14 + 1 {
				for num17 in num15 - 1..=num15 + 1 {
					if !active(world, num16, num17) && wall(world, num16, num17) == 0 {
						flag7 = false;
					}
				}
			}
			if flag7 && !wall_dungeon(wall(world, num14, num15)) {
				set_wall(world, num14, num15, LIVING_WOOD_WALL);
			}
		}
	}
}

/// `WorldGen.GrowLivingTreePassageRoom`.
fn passage_room(world: &mut World, rng: &mut UnifiedRandom, minl: i32, minr: i32, y: i32) {
	let world_surface = world.main_world_surface;
	let mut num = rng.next_below(2);
	if num == 0 {
		num = -1;
	}
	let mut num2 = y - 2;
	let mut num3 = (minl + minr) / 2;
	if num < 0 {
		num3 -= 1;
	}
	if num > 0 {
		num3 += 1;
	}
	let num4 = rng.next_range(15, 30);
	let mut num5 = num3 + num4;
	if num < 0 {
		num5 = num3;
		num3 -= num4;
	}
	for i in num3..num5 {
		for j in y - 20..y + 10 {
			if wall(world, i, j) == 0
				&& !active(world, i, j)
				&& f64::from(j) < world_surface
			{
				return;
			}
		}
	}
	for k in num3..=num5 {
		for l in num2 - 2..=y + 2 {
			if tile_type(world, k - 1, l) == WOOD {
				world.tiles.get_mut(k - 1, l).unwrap().tile_type = 0;
			}
			if tile_type(world, k + 1, l) == WOOD {
				world.tiles.get_mut(k + 1, l).unwrap().tile_type = 0;
			}
			if tile_type(world, k, l - 1) == WOOD {
				world.tiles.get_mut(k, l - 1).unwrap().tile_type = 0;
			}
			if tile_type(world, k, l + 1) == WOOD {
				world.tiles.get_mut(k, l + 1).unwrap().tile_type = 0;
			}
			if wall(world, k, l) != LIVING_WOOD_WALL && tile_type(world, k, l) != 19 {
				set_tile(world, k, l, LIVING_WOOD);
				world.tiles.set_half_brick(k, l, false);
			}
			if l >= num2 && l <= y {
				if let Some(tile) = world.tiles.get_mut(k, l) {
					tile.liquid = 0;
					tile.wall = LIVING_WOOD_WALL;
					tile.active = false;
				}
			}
		}
	}
	let mut i2 = (minl + minr) / 2 + 3 * num;
	placement::place_tile_with_rng(&mut world.tiles, rng, i2, y, 10, false);
	let num6 = rng.next_range(5, 9);
	let num7 = rng.next_range(4, 6);
	if num < 0 {
		num5 = num3 + num6;
		num3 -= num6;
	} else {
		num3 = num5 - num6;
		num5 += num6;
	}
	num2 = y - num7;
	for m in num3 - 2..=num5 + 2 {
		for n in num2 - 2..=y + 2 {
			if tile_type(world, m - 1, n) == WOOD {
				world.tiles.get_mut(m - 1, n).unwrap().tile_type = WOOD;
			}
			if tile_type(world, m + 1, n) == WOOD {
				world.tiles.get_mut(m + 1, n).unwrap().tile_type = WOOD;
			}
			if tile_type(world, m, n - 1) == WOOD {
				world.tiles.get_mut(m, n - 1).unwrap().tile_type = WOOD;
			}
			if tile_type(world, m, n + 1) == WOOD {
				world.tiles.get_mut(m, n + 1).unwrap().tile_type = WOOD;
			}
			if wall(world, m, n) != LIVING_WOOD_WALL && tile_type(world, m, n) != 19 {
				set_tile(world, m, n, LIVING_WOOD);
				world.tiles.set_half_brick(m, n, false);
			}
			if n >= num2 && n <= y && m >= num3 && m <= num5 {
				if let Some(tile) = world.tiles.get_mut(m, n) {
					tile.liquid = 0;
					tile.wall = LIVING_WOOD_WALL;
					tile.active = false;
				}
			}
		}
	}
	i2 = num3 - 2;
	if num < 0 {
		i2 = num5 + 2;
	}
	placement::place_tile_with_rng(&mut world.tiles, rng, i2, y, 10, false);
	let mut num8 = num5;
	if num < 0 {
		num8 = num3;
	}
	let mut num9 = 2;
	if rng.next_below(num9) == 0 {
		num9 += 2;
		placement::place_tile_with_rng(&mut world.tiles, rng, num8, y, 15, false);
	}
	num8 = num5 - 2;
	if num < 0 {
		num8 = num3 + 2;
	}
	clear_place_target(world, num8, y);
	place_3x3(world, num8, y, 304);
	square_tile_frame_187(world, num8, y);
	num8 = num5 - 4;
	if num < 0 {
		num8 = num3 + 4;
	}
	if rng.next_below(num9) == 0 {
		placement::place_tile_with_rng(&mut world.tiles, rng, num8, y, 15, false);
	}
	num8 = num5 - 7;
	if num < 0 {
		num8 = num3 + 8;
	}
	let mut main_item_in_chest = 832;
	if rng.next_below(3) == 0 {
		main_item_in_chest = 4281;
	}
	add_buried_chest(world, rng, num8, y, main_item_in_chest);
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& (world.is_solid(tile.tile_type)
			|| crate::world::tile_traits::SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false))
		&& !matches!(world.tiles.slope(x, y), 1 | 2)
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.Check3x2` for the `187` living-wood piles.
fn check_3x2_187(world: &mut World, i: i32, j: i32) {
	let Some(tile) = world.tiles.get(i, j) else {
		return;
	};
	if !tile.active || tile.tile_type != 187 {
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
	let num5 = i - num5;
	let num7 = num6 * 54;
	let num3 = frame_y / 36;
	let num8 = num + 2;
	let mut flag = false;
	for k in num5..num5 + 3 {
		if !solid_tile_allow_bottom_slope(world, k, num8) {
			flag = true;
		}
		if invalid_tile_for_piles_or_speleothems(world, k, num8) {
			flag = true;
		}
		for l in num..num + 2 {
			let Some(tile) = world.tiles.get(k, l) else {
				flag = true;
				continue;
			};
			if !tile.active
				|| tile.tile_type != 187
				|| i32::from(world.tiles.frame_x(k, l)) != (k - num5) * 18 + num7
				|| i32::from(world.tiles.frame_y(k, l)) != (l - num) * 18 + num3 * 36
			{
				flag = true;
			}
		}
	}
	if !flag {
		return;
	}
	for k in num5..num5 + 3 {
		for l in num..num + 2 {
			if let Some(tile) = world.tiles.get_mut(k, l) {
				if tile.active && tile.tile_type == 187 {
					tile.active = false;
					tile.tile_type = 0;
				}
			}
		}
	}
}

/// The `SquareTileFrame` side effect of placing a `187` pile.
fn square_tile_frame_187(world: &mut World, x: i32, y: i32) {
	for i in x - 1..=x + 1 {
		for j in y - 1..=y + 1 {
			check_3x2_187(world, i, j);
		}
	}
}

/// The `tile.Clear(Tile | TilePaint | Slope)` at the top of `PlaceTile`.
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

/// `WorldGen.PlaceSmallPile`.
fn place_small_pile(world: &mut World, i: i32, j: i32, pile_style: i32, pile_size: i32, ty: u16) {
	let frame_y = (pile_size * 18) as i16;
	let frame_x = (pile_style * 18) as i16;
	if world.tiles.get(i, j).is_some_and(|t| t.liquid_type == 1 && t.liquid > 0) {
		return;
	}
	if pile_size == 1 {
		let frame_x = (pile_style * 36) as i16;
		let mut flag =
			solid_tile2(world, i, j + 1) && solid_tile2(world, i + 1, j + 1)
				&& !active(world, i, j)
				&& !active(world, i + 1, j);
		if flag
			&& ty == 185
			&& (invalid_tile_for_piles_or_speleothems(world, i, j + 1)
				|| invalid_tile_for_piles_or_speleothems(world, i + 1, j + 1))
		{
			flag = false;
		}
		if flag {
			if let Some(tile) = world.tiles.get_mut(i, j) {
				tile.active = true;
				tile.tile_type = ty;
			}
			world.tiles.set_frame(i, j, frame_x, frame_y);
			if let Some(tile) = world.tiles.get_mut(i + 1, j) {
				tile.active = true;
				tile.tile_type = ty;
			}
			world.tiles.set_frame(i + 1, j, frame_x + 18, frame_y);
		}
	} else if solid_tile2(world, i, j + 1) && !active(world, i, j) {
		if let Some(tile) = world.tiles.get_mut(i, j) {
			tile.active = true;
			tile.tile_type = ty;
		}
		world.tiles.set_frame(i, j, frame_x, frame_y);
	}
}

/// `WorldGen.Place3x2` for the large-pile type `187`.
fn place_3x2(world: &mut World, x: i32, y: i32, ty: u16, style: i32) {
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
		if (ty == 186 || ty == 187) && invalid_tile_for_piles_or_speleothems(world, i, y + 1) {
			flag2 = false;
		}
		if !solid_tile2(world, i, y + 1) {
			flag2 = false;
		}
	}
	if flag2 {
		let base_x = (54 * style) as i16;
		for i in x - 1..x + 2 {
			for j in y - 1..y + 1 {
				if let Some(tile) = world.tiles.get_mut(i, j) {
					tile.active = true;
					tile.tile_type = ty;
				}
				world
					.tiles
					.set_frame(i, j, base_x + (i - (x - 1)) as i16 * 18, (j - (y - 1)) as i16 * 18);
			}
		}
	}
}

/// `WorldGen.Place3x3` for the `300..=308` branch (`304` living loom).
fn place_3x3(world: &mut World, x: i32, y: i32, ty: u16) {
	let mut flag = true;
	for i in x - 1..x + 2 {
		for j in y - 2..y + 1 {
			if active(world, i, j) {
				flag = false;
			}
		}
	}
	for k in x - 1..x + 2 {
		if !solid_tile2(world, k, y + 1) {
			flag = false;
		}
	}
	if flag {
		for i in x - 1..x + 2 {
			for j in y - 2..y + 1 {
				if let Some(tile) = world.tiles.get_mut(i, j) {
					tile.active = true;
					tile.tile_type = ty;
				}
			}
		}
	}
}

/// The normal-seed `WorldGen.AddBuriedChest` for chest style 12.
fn add_buried_chest(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	main_item_in_chest: i32,
) {
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let mut k = j;
	while k < max_y - 10 {
		for n in i - 2..=i + 2 {
			for num6 in k - 2..=k + 2 {
				if world.tiles.in_world(n, num6, 100)
					&& world.tiles.get(n, num6).is_some_and(|tile| {
						tile.active
							&& (is_boulder(tile.tile_type)
								|| tile.tile_type == 26
								|| tile.tile_type == 237)
					})
				{
					return;
				}
			}
		}
		if !solid_tile(world, i, k) {
			k += 1;
			continue;
		}
		let num7 = k;
		let num10 = main_item_in_chest;
		let flag6 = wall(world, i - 1, num7 - 1) == LIVING_WOOD_WALL;
		if !flag6 {
			k += 1;
			continue;
		}
		if place_chest(world, i - 1, num7 - 1, 21) {
			// `flag23 && flag6`: the surface chest loot branch.
			debug_assert!(f64::from(num7) < world_surface + 25.0);
			let _ = num10;
			let _ = rng.next_below(3);
			if rng.next_below(6) == 0 {
				let _ = rng.next_below(2);
			}
			let _ = rng.next_below(3);
			if rng.next_below(6) == 0 {
				let _ = rng.next_range(40, 76);
			}
			if rng.next_below(6) == 0 {
				let _ = rng.next_range(150, 301);
			}
			if rng.next_below(6) == 0 {
				if rng.next_below(5) == 0 {
					let _ = rng.next_below(2);
				}
				if rng.next_below(10) == 0 {
					let _ = rng.next_below(3);
				}
			}
			if rng.next_below(6) == 0 {
				if rng.next_below(5) == 0 {
					let _ = rng.next_below(2);
				}
				if rng.next_below(10) == 0 {
					let _ = rng.next_below(3);
				}
			}
			if rng.next_below(3) == 0 {
				let _ = rng.next_range(3, 6);
			}
			if rng.next_below(2) == 0 {
				let _ = rng.next_below(2);
				let _ = rng.next_below(8);
			}
			if rng.next_below(2) == 0 {
				let _ = rng.next_range(50, 101);
			}
			if rng.next_below(3) != 0 {
				let _ = rng.next_below(2);
				let _ = rng.next_below(26);
			}
			if rng.next_below(2) == 0 {
				let _ = rng.next_below(3);
			}
			if rng.next_below(3) != 0 {
				let _ = rng.next_range(3, 6);
			}
			if rng.next_below(3) > 0 {
				let _ = rng.next_below(6);
				let _ = rng.next_range(1, 3);
			}
			if rng.next_below(2) == 0 {
				let _ = rng.next_below(2);
				let _ = rng.next_below(11);
			}
			if rng.next_below(2) == 0 {
				let _ = rng.next_range(10, 30);
			}
			if rng.next_below(2) == 0 {
				let _ = rng.next_range(50, 100);
			}
			// `if (genRand.Next(12) == 0) AddVoiceChangeItemToChest`. The
			// vampire `else if` is short-circuited off.
			let _ = rng.next_below(12);
			return;
		}
		k += 1;
	}
}

/// `WorldGen.PlaceChest` for the 2x2 chest object.
fn place_chest(world: &mut World, x: i32, y: i32, ty: u16) -> bool {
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
	for k in 0..2 {
		for l in 0..2 {
			if let Some(tile) = world.tiles.get_mut(x + k, top + l) {
				tile.active = true;
				tile.tile_type = ty;
			}
		}
	}
	true
}

#[cfg(test)]
mod tests {
	use super::{is_cloud, is_ore, wall_dungeon};

	#[test]
	fn tile_sets_match_the_oracle() {
		for t in [189u16, 196, 460, 717, 718, 719] {
			assert!(is_cloud(t));
		}
		assert!(!is_cloud(191));
		for t in [7u16, 166, 6, 167, 9, 168, 8, 169, 22, 204, 37, 58, 107, 221, 108, 222, 111, 223, 211] {
			assert!(is_ore(t));
		}
		assert!(!is_ore(0));
		for w in [7u16, 8, 9, 94, 95, 96, 97, 98, 99] {
			assert!(wall_dungeon(w));
		}
		assert!(!wall_dungeon(244));
	}
}
