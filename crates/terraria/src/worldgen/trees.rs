//! Pass 82: `Trees`.
//!
//! Ports the inline `GenPassNameID.Trees` callback together with `AddTrees`,
//! `GrowEpicTree`, `GrowTree`, `GrowPalmTree` and
//! `GrowTreeWithSettings` for the normal seed. `Skyblock.denySomeGeneration`,
//! `drunkWorldGen`, `remixWorldGen`, `tenthAnniversaryWorld`, `notTheBees` and
//! the secret seeds are off.
//!
//! `RangeFrame` is not modelled: the recorded target differs from the base
//! only in the explicit tree tile fields, so framing leaves them untouched.

use super::World;
use crate::utilities::UnifiedRandom;

const TREE: u16 = 5;
const PALM: u16 = 323;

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

/// `TileID.Sets.CommonSapling`.
fn is_common_sapling(tile_type: u16) -> bool {
	matches!(tile_type, 20 | 590 | 595 | 615)
}

fn set_tree(world: &mut World, x: i32, y: i32, tile_type: u16, frame_x: i16, frame_y: i16) {
	let tile = world
		.tiles
		.get_mut(x, y)
		.expect("tree tile is inside the world");
	tile.active = true;
	tile.tile_type = tile_type;
	world.tiles.set_frame(x, y, frame_x, frame_y);
}

/// `WorldGen.EmptyTileCheck(..., ignoreID: 20)`.
fn empty_tile_check(world: &World, start_x: i32, end_x: i32, start_y: i32, end_y: i32) -> bool {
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
		0 | 63 | 64 | 65 | 66 | 67 | 68 | 69 | 70 | 74 | 80 | 81 | 106 | 107 | 138 | 139
			| 140 | 141 | 145 | 150 | 152 | 245 | 264 | 265 | 268 | 315 | 317
	)
}

/// `WorldGen.IsTileTypeFitForTree`.
fn is_tile_type_fit_for_tree(tile_type: u16) -> bool {
	matches!(
		tile_type,
		2 | 23 | 60 | 70 | 109 | 147 | 199 | 477 | 492 | 633 | 661 | 662
	)
}

/// `GrowTreeSettings.VanityTreeGroundTest`.
fn vanity_tree_ground_test(tile_type: u16) -> bool {
	matches!(tile_type, 2 | 109 | 477 | 492)
}

fn trunk_frame(num4: i32, num3: i32) -> (i16, i16) {
	let (x, y) = match num4 {
		1 => (0, 66),
		2 => (22, 0),
		3 => (44, 66),
		4 => (22, 66),
		5 => (88, 0),
		6 => (66, 66),
		7 => (110, 66),
		_ => (0, 0),
	};
	(x, y + 22 * num3 as i16)
}

/// The per-height trunk and side-branch loop shared by `GrowTree`,
/// `GrowEpicTree` and `GrowTreeWithSettings`.
fn grow_trunk(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	base: i32,
	height: i32,
	tile: u16,
) {
	let mut flag = false;
	let mut flag2 = false;
	for y in (base - height)..base {
		set_tree(world, x, y, tile, 0, 0);
		let num3 = rng.next_below(3);
		let mut num4 = rng.next_below(10);
		if y == base - 1 || y == base - height {
			num4 = 0;
		}
		while ((num4 == 5 || num4 == 7) && flag) || ((num4 == 6 || num4 == 7) && flag2)
		{
			num4 = rng.next_below(10);
		}
		flag = false;
		flag2 = false;
		if num4 == 5 || num4 == 7 {
			flag = true;
		}
		if num4 == 6 || num4 == 7 {
			flag2 = true;
		}
		let (frame_x, frame_y) = trunk_frame(num4, num3);
		world.tiles.set_frame(x, y, frame_x, frame_y);
		if num4 == 5 || num4 == 7 {
			let left = rng.next_below(3);
			let (frame_x, frame_y) = if rng.next_below(3) < 2 {
				(44, 198 + 22 * left as i16)
			} else {
				(66, 22 * left as i16)
			};
			set_tree(world, x - 1, y, tile, frame_x, frame_y);
		}
		if num4 == 6 || num4 == 7 {
			let right = rng.next_below(3);
			let (frame_x, frame_y) = if rng.next_below(3) < 2 {
				(66, 198 + 22 * right as i16)
			} else {
				(88, 66 + 22 * right as i16)
			};
			set_tree(world, x + 1, y, tile, frame_x, frame_y);
		}
	}
}

fn kill_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_in_active(x, y, false);
}

/// ``WorldGen.CheckTreeWithSettings`` for the vanity (`596`/`616`) trees this
/// pass grows. The settings only supply `VanityTreeGroundTest`.
fn check_tree_with_settings(world: &mut World, x: i32, y: i32) {
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	let ty = i32::from(tile.tile_type);
	let old_frame_x = world.tiles.frame_x(x, y);
	let old_frame_y = world.tiles.frame_y(x, y);
	let left = world
		.tiles
		.get(x - 1, y)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));
	let right = world
		.tiles
		.get(x + 1, y)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));
	let above = world
		.tiles
		.get(x, y - 1)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));
	let below = world
		.tiles
		.get(x, y + 1)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));

	let flag = below >= 0 && vanity_tree_ground_test(below as u16);
	let flag2 = right == ty;
	let flag3 = left == ty;

	let (frame_x, frame_y) = (world.tiles.frame_x(x, y), world.tiles.frame_y(x, y));
	if !flag
		&& below != ty
		&& ((frame_x == 0 && frame_y <= 130)
			|| (frame_x == 22 && frame_y <= 130)
			|| (frame_x == 44 && frame_y <= 130))
	{
		kill_tile(world, x, y);
		return;
	}
	let (frame_x, frame_y) = (world.tiles.frame_x(x, y), world.tiles.frame_y(x, y));
	if (22..=44).contains(&frame_x) && (132..=176).contains(&frame_y) {
		if !flag {
			kill_tile(world, x, y);
			return;
		}
		if !((frame_x == 22) & flag3) && !((frame_x == 44) & flag2) {
			kill_tile(world, x, y);
			return;
		}
	} else if (frame_x == 88 && (0..=44).contains(&frame_y))
		|| (frame_x == 66 && (66..=130).contains(&frame_y))
		|| (frame_x == 110 && (66..=110).contains(&frame_y))
		|| (frame_x == 132 && (0..=176).contains(&frame_y))
	{
		let num5 = frame_y % 66;
		let (new_x, new_y) = if flag3 & flag2 {
			(110, 66 + num5)
		} else if flag3 {
			(88, num5)
		} else if flag2 {
			(66, 66 + num5)
		} else {
			(0, num5)
		};
		world.tiles.set_frame(x, y, new_x, new_y);
	}
	let (frame_x, frame_y) = (world.tiles.frame_x(x, y), world.tiles.frame_y(x, y));
	if (132..=176).contains(&frame_y) && matches!(frame_x, 0 | 66 | 88) {
		let num6 = frame_y % 66;
		if !flag {
			kill_tile(world, x, y);
			return;
		}
		let (new_x, new_y) = if !flag3 && !flag2 {
			(0, num6)
		} else if !flag3 {
			(0, 132 + num6)
		} else if !flag2 {
			(66, 132 + num6)
		} else {
			(88, 132 + num6)
		};
		world.tiles.set_frame(x, y, new_x, new_y);
	}
	let (frame_x, frame_y) = (world.tiles.frame_x(x, y), world.tiles.frame_y(x, y));
	if (frame_x == 66 && matches!(frame_y, 0 | 22 | 44))
		|| (frame_x == 44 && matches!(frame_y, 198 | 220 | 242))
	{
		if !flag2 {
			kill_tile(world, x, y);
			return;
		}
	} else if (frame_x == 88 && matches!(frame_y, 66 | 88 | 110))
		|| (frame_x == 66 && matches!(frame_y, 198 | 220 | 242))
	{
		if !flag3 {
			kill_tile(world, x, y);
			return;
		}
	} else if below == -1 {
		kill_tile(world, x, y);
		return;
	} else if above != ty
		&& frame_y < 198
		&& ((frame_x != 22 && frame_x != 44) || frame_y < 132)
	{
		let num7 = frame_y % 66;
		let (new_x, new_y) = if flag3 | flag2 {
			if below == ty {
				if flag3 & flag2 {
					(132, 132 + num7)
				} else if flag3 {
					(132, num7)
				} else if flag2 {
					(132, 66 + num7)
				} else {
					(frame_x, frame_y)
				}
			} else if flag3 & flag2 {
				(154, 132 + num7)
			} else if flag3 {
				(154, num7)
			} else if flag2 {
				(154, 66 + num7)
			} else {
				(frame_x, frame_y)
			}
		} else {
			(110, num7)
		};
		world.tiles.set_frame(x, y, new_x, new_y);
	}
	if world.tiles.frame_x(x, y) != old_frame_x
		&& world.tiles.frame_y(x, y) != old_frame_y
		&& old_frame_x >= 0
		&& old_frame_y >= 0
	{
		for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
			if matches!(tile_type(world, nx, ny), 596 | 616) {
				check_tree_with_settings(world, nx, ny);
			}
		}
	}
}

/// The frame-important part of `WorldGen.RangeFrame` for vanity trees.
fn range_frame_vanity(world: &mut World, start_x: i32, start_y: i32, end_x: i32, end_y: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	for x in (start_x - 1)..=(end_x + 1) {
		for y in (start_y - 1)..=(end_y + 1) {
			if x <= 5 || y <= 5 || x >= max_x - 5 || y >= max_y - 5 {
				continue;
			}
			if matches!(tile_type(world, x, y), 596 | 616) {
				check_tree_with_settings(world, x, y);
			}
		}
	}
}

fn crown_frame(choice: i32, num3: i32) -> Option<(i16, i16)> {
	match choice {
		0 => Some((88, 132 + 22 * num3 as i16)),
		1 => Some((0, 132 + 22 * num3 as i16)),
		2 => Some((66, 132 + 22 * num3 as i16)),
		_ => None,
	}
}

fn top_frame(leafy: bool, num3: i32) -> (i16, i16) {
	if leafy {
		(22, 198 + 22 * num3 as i16)
	} else {
		(0, 198 + 22 * num3 as i16)
	}
}

/// `WorldGen.GrowEpicTree`.
fn grow_epic_tree(world: &mut World, rng: &mut UnifiedRandom, i: i32, y: i32) -> bool {
	let mut j = y;
	while active(world, i, j) && tile_type(world, i, j) == 20 {
		j += 1;
	}
	let left_fit = active(world, i - 1, j)
		&& matches!(tile_type(world, i - 1, j), 2 | 23 | 60 | 109);
	let right_fit = active(world, i + 1, j)
		&& matches!(tile_type(world, i + 1, j), 2 | 23 | 60 | 109);
	if !(active(world, i, j)
		&& !world.tiles.half_brick(i, j)
		&& world.tiles.slope(i, j) == 0
		&& tile_type(world, i, j) == 2
		&& wall(world, i, j - 1) == 0
		&& liquid(world, i, j - 1) == 0
		&& (left_fit || right_fit))
	{
		return false;
	}
	if !empty_tile_check(world, i - 2, i + 2, j - 55, j - 1) {
		return false;
	}

	let num2 = rng.next_range(20, 30);
	let mut num3;
	grow_trunk(world, rng, i, j, num2, TREE);

	let mut num5 = rng.next_below(3);
	let flag3 = active(world, i - 1, j)
		&& !world.tiles.half_brick(i - 1, j)
		&& world.tiles.slope(i - 1, j) == 0
		&& matches!(tile_type(world, i - 1, j), 2 | 23 | 60 | 109);
	let flag4 = active(world, i + 1, j)
		&& !world.tiles.half_brick(i + 1, j)
		&& world.tiles.slope(i + 1, j) == 0
		&& matches!(tile_type(world, i + 1, j), 2 | 23 | 60 | 109);
	if !flag3 {
		if num5 == 0 {
			num5 = 2;
		}
		if num5 == 1 {
			num5 = 3;
		}
	}
	if !flag4 {
		if num5 == 0 {
			num5 = 1;
		}
		if num5 == 2 {
			num5 = 3;
		}
	}
	if flag3 && !flag4 {
		num5 = 2;
	}
	if flag4 && !flag3 {
		num5 = 1;
	}
	if num5 == 0 || num5 == 1 {
		num3 = rng.next_below(3);
		set_tree(
			world,
			i + 1,
			j - 1,
			TREE,
			22,
			132 + 22 * num3 as i16,
		);
	}
	if num5 == 0 || num5 == 2 {
		num3 = rng.next_below(3);
		set_tree(
			world,
			i - 1,
			j - 1,
			TREE,
			44,
			132 + 22 * num3 as i16,
		);
	}
	num3 = rng.next_below(3);
	if let Some((frame_x, frame_y)) = crown_frame(num5, num3) {
		world.tiles.set_frame(i, j - 1, frame_x, frame_y);
	}
	let (frame_x, frame_y) = if rng.next_below(13) != 0 {
		num3 = rng.next_below(3);
		top_frame(true, num3)
	} else {
		num3 = rng.next_below(3);
		top_frame(false, num3)
	};
	world.tiles.set_frame(i, j - num2, frame_x, frame_y);
	true
}

/// `WorldGen.GrowTree`.
pub(super) fn grow_tree(world: &mut World, rng: &mut UnifiedRandom, i: i32, y: i32) -> bool {
	let mut j = y;
	while active(world, i, j) && tile_type(world, i, j) == 20 {
		j += 1;
	}
	if liquid(world, i - 1, j - 1) != 0
		|| liquid(world, i, j - 1) != 0
		|| liquid(world, i + 1, j - 1) != 0
	{
		return false;
	}
	if !(nactive(world, i, j)
		&& !world.tiles.half_brick(i, j)
		&& world.tiles.slope(i, j) == 0)
	{
		return false;
	}
	let flag = default_tree_wall_test(wall(world, i, j - 1));
	let fit = is_tile_type_fit_for_tree(tile_type(world, i, j))
		&& (wall(world, i, j - 1) == 0 || flag)
		&& ((active(world, i - 1, j) && is_tile_type_fit_for_tree(tile_type(world, i - 1, j)))
			|| (active(world, i + 1, j)
				&& is_tile_type_fit_for_tree(tile_type(world, i + 1, j))));
	if !fit {
		return false;
	}

	let num2 = rng.next_range(5, 17);
	let mut num3 = num2 + 4;
	if tile_type(world, i, j) == 60 {
		num3 += 5;
	}
	let mut flag2 = false;
	if tile_type(world, i, j) == 70
		&& empty_tile_check(world, i - 2, i + 2, j - num3, j - 3)
		&& empty_tile_check(world, i - 1, i + 1, j - 2, j - 1)
	{
		flag2 = true;
	}
	if empty_tile_check(world, i - 2, i + 2, j - num3, j - 1) {
		flag2 = true;
	}
	if !flag2 {
		return false;
	}

	grow_trunk(world, rng, i, j, num2, TREE);

	let mut num6 = rng.next_below(3);
	let flag6 = nactive(world, i - 1, j)
		&& !world.tiles.half_brick(i - 1, j)
		&& world.tiles.slope(i - 1, j) == 0
		&& is_tile_type_fit_for_tree(tile_type(world, i - 1, j));
	let flag7 = nactive(world, i + 1, j)
		&& !world.tiles.half_brick(i + 1, j)
		&& world.tiles.slope(i + 1, j) == 0
		&& is_tile_type_fit_for_tree(tile_type(world, i + 1, j));
	if !flag6 {
		if num6 == 0 {
			num6 = 2;
		}
		if num6 == 1 {
			num6 = 3;
		}
	}
	if !flag7 {
		if num6 == 0 {
			num6 = 1;
		}
		if num6 == 2 {
			num6 = 3;
		}
	}
	if flag6 && !flag7 {
		num6 = 2;
	}
	if flag7 && !flag6 {
		num6 = 1;
	}
	if num6 == 0 || num6 == 1 {
		let num4 = rng.next_below(3);
		set_tree(
			world,
			i + 1,
			j - 1,
			TREE,
			22,
			132 + 22 * num4 as i16,
		);
	}
	if num6 == 0 || num6 == 2 {
		let num4 = rng.next_below(3);
		set_tree(
			world,
			i - 1,
			j - 1,
			TREE,
			44,
			132 + 22 * num4 as i16,
		);
	}
	let num4 = rng.next_below(3);
	if let Some((frame_x, frame_y)) = crown_frame(num6, num4) {
		world.tiles.set_frame(i, j - 1, frame_x, frame_y);
	}
	let (frame_x, frame_y) = if rng.next_below(13) != 0 {
		top_frame(true, rng.next_below(3))
	} else {
		top_frame(false, rng.next_below(3))
	};
	world.tiles.set_frame(i, j - num2, frame_x, frame_y);
	true
}

/// `WorldGen.GrowPalmTree`.
fn grow_palm_tree(world: &mut World, rng: &mut UnifiedRandom, i: i32, y: i32) -> bool {
	if !world.tiles.in_world(i, y, 0) {
		return false;
	}
	let mut num = y;
	while active(world, i, num) && tile_type(world, i, num) == 20 {
		num += 1;
		if !world.tiles.in_world(i, num, 0) {
			return false;
		}
	}
	if !active(world, i, num)
		|| world.tiles.half_brick(i, num)
		|| world.tiles.slope(i, num) != 0
	{
		return false;
	}
	if !default_tree_wall_test(wall(world, i, num - 1)) || liquid(world, i, num - 1) != 0 {
		return false;
	}
	if !matches!(tile_type(world, i, num), 53 | 234 | 116 | 112) {
		return false;
	}
	let num2 = 20;
	if !empty_tile_check(world, i, i, num - 2, num - 1) {
		return false;
	}
	if !empty_tile_check(world, i - 1, i + 1, num - num2, num - 3) {
		return false;
	}
	let num3 = rng.next_range(10, 21);
	let num4 = rng.next_range(-8, 9) * 2;
	let mut num5: i16 = 0;
	for j in 0..num3 {
		let ty = num - 1 - j;
		if j == 0 {
			set_tree(world, i, ty, PALM, 66, 0);
			continue;
		}
		if j == num3 - 1 {
			set_tree(world, i, ty, PALM, 22 * rng.next_range(4, 7) as i16, num5);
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
		set_tree(
			world,
			i,
			ty,
			PALM,
			22 * rng.next_below(3) as i16,
			num5,
		);
	}
	true
}

/// `GrowTreeSettings` fields the normal-seed pass uses.
#[derive(Clone, Copy)]
struct GrowTreeSettings {
	wall_test: fn(u16) -> bool,
	ground_test: fn(u16) -> bool,
	tree_height_min: i32,
	tree_height_max: i32,
	tree_tile_type: u16,
	tree_top_padding_needed: i32,
	sapling_tile_type: u16,
}

const SAKURA: GrowTreeSettings = GrowTreeSettings {
	wall_test: default_tree_wall_test,
	ground_test: vanity_tree_ground_test,
	tree_height_min: 7,
	tree_height_max: 12,
	tree_tile_type: 596,
	tree_top_padding_needed: 4,
	sapling_tile_type: 595,
};

const WILLOW: GrowTreeSettings = GrowTreeSettings {
	wall_test: default_tree_wall_test,
	ground_test: vanity_tree_ground_test,
	tree_height_min: 7,
	tree_height_max: 12,
	tree_tile_type: 616,
	tree_top_padding_needed: 4,
	sapling_tile_type: 615,
};

/// `WorldGen.GrowTreeWithSettings`.
fn grow_tree_with_settings(
	world: &mut World,
	rng: &mut UnifiedRandom,
	checked_x: i32,
	checked_y: i32,
	settings: GrowTreeSettings,
) -> bool {
	let mut num = checked_y;
	while active(world, checked_x, checked_y)
		&& tile_type(world, checked_x, num) == settings.sapling_tile_type
	{
		num += 1;
	}
	if liquid(world, checked_x - 1, num - 1) != 0
		|| liquid(world, checked_x, num - 1) != 0
		|| liquid(world, checked_x + 1, num - 1) != 0
	{
		return false;
	}
	if !(nactive(world, checked_x, num)
		&& !world.tiles.half_brick(checked_x, num)
		&& world.tiles.slope(checked_x, num) == 0)
	{
		return false;
	}
	let flag = (settings.wall_test)(wall(world, checked_x, num - 1));
	if !(settings.ground_test)(tile_type(world, checked_x, num)) || !flag {
		return false;
	}
	let left_ground = active(world, checked_x - 1, num)
		&& (settings.ground_test)(tile_type(world, checked_x - 1, num));
	let right_ground = active(world, checked_x + 1, num)
		&& (settings.ground_test)(tile_type(world, checked_x + 1, num));
	if !left_ground && !right_ground {
		return false;
	}

	let num3 = rng.next_range(settings.tree_height_min, settings.tree_height_max + 1);
	let num4 = num3 + settings.tree_top_padding_needed;
	if !empty_tile_check(world, checked_x - 2, checked_x + 2, num - num4, num - 1) {
		return false;
	}

	grow_trunk(world, rng, checked_x, num, num3, settings.tree_tile_type);

	let mut flag4 = nactive(world, checked_x - 1, num)
		&& !world.tiles.half_brick(checked_x - 1, num)
		&& world.tiles.slope(checked_x - 1, num) == 0
		&& is_tile_type_fit_for_tree(tile_type(world, checked_x - 1, num));
	let mut flag5 = nactive(world, checked_x + 1, num)
		&& !world.tiles.half_brick(checked_x + 1, num)
		&& world.tiles.slope(checked_x + 1, num) == 0
		&& is_tile_type_fit_for_tree(tile_type(world, checked_x + 1, num));
	if rng.next_below(3) == 0 {
		flag4 = false;
	}
	if rng.next_below(3) == 0 {
		flag5 = false;
	}
	if flag5 {
		let num5 = rng.next_below(3);
		set_tree(
			world,
			checked_x + 1,
			num - 1,
			settings.tree_tile_type,
			22,
			132 + 22 * num5 as i16,
		);
	}
	if flag4 {
		let num5 = rng.next_below(3);
		set_tree(
			world,
			checked_x - 1,
			num - 1,
			settings.tree_tile_type,
			44,
			132 + 22 * num5 as i16,
		);
	}
	let num5 = rng.next_below(3);
	let (frame_x, frame_y) = if flag4 && flag5 {
		(88, 132 + 22 * num5 as i16)
	} else if flag4 {
		(0, 132 + 22 * num5 as i16)
	} else if flag5 {
		(66, 132 + 22 * num5 as i16)
	} else {
		// No side is grounded; the oracle leaves the crown frame untouched.
		(-1, -1)
	};
	if frame_x >= 0 {
		world.tiles.set_frame(checked_x, num - 1, frame_x, frame_y);
	}
	let (frame_x, frame_y) = if rng.next_below(13) != 0 {
		top_frame(true, rng.next_below(3))
	} else {
		top_frame(false, rng.next_below(3))
	};
	world
		.tiles
		.set_frame(checked_x, num - num3, frame_x, frame_y);
	range_frame_vanity(world, checked_x - 2, num - num3 - 1, checked_x + 2, num + 1);
	true
}

/// `WorldGen.TryGrowingTreeByType` for the types `AddTrees` uses.
fn try_growing_tree_by_type(
	world: &mut World,
	rng: &mut UnifiedRandom,
	tree_tile_type: u16,
	checked_x: i32,
	checked_y: i32,
) -> bool {
	match tree_tile_type {
		TREE => grow_tree(world, rng, checked_x, checked_y),
		PALM => grow_palm_tree(world, rng, checked_x, checked_y),
		596 => grow_tree_with_settings(world, rng, checked_x, checked_y, SAKURA),
		616 => grow_tree_with_settings(world, rng, checked_x, checked_y, WILLOW),
		_ => false,
	}
}

/// `WorldGen.AddTrees()`.
fn add_trees(world: &mut World, rng: &mut UnifiedRandom) {
	let num = 0.1 + rng.next_double() * 0.35;
	let num2 = 0.1 + rng.next_double() * 0.35;
	let num3 = 20;
	let num4 = world.main_world_surface as i32;
	let max_tiles_x = world.tiles.width;

	let mut i = 1;
	while i < max_tiles_x - 1 {
		let mut j = num3;
		while j < num4 {
			if i < 380 {
				if rng.next_double() < num && liquid(world, i, j) == 0 {
					let _ = try_growing_tree_by_type(world, rng, PALM, i, j);
				}
			} else if i > max_tiles_x - 380 && rng.next_double() < num2 && liquid(world, i, j) == 0 {
				let _ = try_growing_tree_by_type(world, rng, PALM, i, j);
			}
			if active(world, i, j) && tile_type(world, i, j) == 2 && rng.next_below(20) == 0 {
				if rng.next_below(2) == 0 {
					let _ = try_growing_tree_by_type(world, rng, 616, i, j);
				} else {
					let _ = try_growing_tree_by_type(world, rng, 596, i, j);
				}
			} else {
				let _ = try_growing_tree_by_type(world, rng, TREE, i, j);
			}
			j += 1;
		}
		if rng.next_below(3) == 0 {
			i += 1;
		}
		if rng.next_below(4) == 0 {
			i += 1;
		}
		i += 1;
	}
}

/// `GenPassNameID.Trees`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_tiles_x = world.tiles.width;
	let world_surface = world.main_world_surface;

	let count = f64::from(max_tiles_x) * 0.003;
	let mut i = 0;
	while f64::from(i) < count {
		let num = rng.next_range(50, max_tiles_x - 50);
		let num2 = rng.next_range(25, 50);
		for j in (num - num2)..(num + num2) {
			let mut k = 20;
			while f64::from(k) < world_surface {
				let _ = grow_epic_tree(world, rng, j, k);
				k += 1;
			}
		}
		i += 1;
	}
	add_trees(world, rng);
}

#[cfg(test)]
mod tests {
	use super::{empty_tile_check, trunk_frame};
	use crate::worldgen::World;

	#[test]
	fn trunk_frames_follow_style_and_row() {
		assert_eq!(trunk_frame(2, 0), (22, 0));
		assert_eq!(trunk_frame(2, 2), (22, 44));
		assert_eq!(trunk_frame(7, 1), (110, 88));
		assert_eq!(trunk_frame(0, 2), (0, 44));
	}

	#[test]
	fn empty_tile_check_allows_saplings_and_ignores_inactive() {
		let mut world = World::new(40, 40, 1);
		assert!(empty_tile_check(&world, 1, 3, 1, 3));
		world.tiles.get_mut(2, 2).unwrap().active = true;
		world.tiles.get_mut(2, 2).unwrap().tile_type = 20;
		assert!(empty_tile_check(&world, 1, 3, 1, 3));
		world.tiles.get_mut(2, 2).unwrap().tile_type = 1;
		assert!(!empty_tile_check(&world, 1, 3, 1, 3));
	}
}
