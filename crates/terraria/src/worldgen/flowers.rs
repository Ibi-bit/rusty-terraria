//! Pass 90: `Flowers`.
//!
//! Ports the inline `GenPassNameID.Flowers` callback for normal-seed
//! generation (`Skyblock.denySomeGeneration` and `remixWorldGen` off), plus
//! the `WorldGen.PlaceTile`/`KillTile` paths it reaches and the frame checks
//! that removing a multi-tile pile or a tree triggers.
//!
//! The frame helpers only reproduce the parts that can change tile identity
//! for this pass: `CheckTree`, `CheckTreeWithSettings` (vanity sakura),
//! `Check3x2` (large piles) and `CheckPile`/`Check2x1` (small piles).

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

const PLANT: u16 = 3;
const PLANTS2: u16 = 73;
const TREES: u16 = 5;
const CLAY_BLOCK: u16 = 40;
const STONE: u16 = 1;
const FALLEN_LOG: u16 = 488;
const SMALL_PILES: u16 = 185;
const LARGE_PILES: u16 = 186;
const LARGE_PILES2: u16 = 187;
const VANITY_TREE_SAKURA: u16 = 596;

/// `TileID.Sets.Ore`.
const ORE: [u16; 19] = [
	7, 166, 6, 167, 9, 168, 8, 169, 22, 204, 37, 58, 107, 221, 108, 222, 111, 223, 211,
];

/// `genRand.NextFromList(6, 7, ... 42)` used by `PlaceTile` for type 3.
const FLOWER_FRAMES: [i32; 22] = [
	6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 24, 27, 30, 33, 36, 39, 42,
];

/// The generic wall-branch list used by `PlaceTile` for type 3.
const PLANT_FRAMES: [i32; 14] = [6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20];

const WALLS_ALLOWING_PLANTS: [u16; 27] = [
	0, 150, 138, 145, 107, 152, 140, 139, 141, 106, 245, 315, 317, 63, 64, 65, 66, 67, 68, 69,
	81, 70, 264, 268, 265, 74, 80,
];

const BOULDERS: [u16; 10] = [138, 484, 664, 665, 711, 712, 713, 714, 715, 716];
const PLATFORMS: [u16; 7] = [19, 427, 435, 436, 437, 438, 439];
const MUD: [u16; 1] = [59];
const CONVERSION_SNOW: [u16; 1] = [147];
const CONVERSION_ICE: [u16; 4] = [161, 163, 164, 200];
const CONVERSION_SAND: [u16; 4] = [53, 112, 116, 234];
const CONVERSION_HARDENED_SAND: [u16; 4] = [397, 398, 402, 399];
const CONVERSION_SANDSTONE: [u16; 4] = [396, 400, 403, 401];
const VANITY_GRASS: [u16; 4] = [2, 109, 477, 492];

fn is_ore(kind: u16) -> bool {
	ORE.contains(&kind)
}

fn is_mud(kind: u16) -> bool {
	MUD.contains(&kind)
}

fn is_snow(kind: u16) -> bool {
	CONVERSION_SNOW.contains(&kind)
}

fn is_ice(kind: u16) -> bool {
	CONVERSION_ICE.contains(&kind)
}

fn is_sand(kind: u16) -> bool {
	CONVERSION_SAND.contains(&kind)
}

fn is_hardened_sand(kind: u16) -> bool {
	CONVERSION_HARDENED_SAND.contains(&kind)
}

fn is_sandstone(kind: u16) -> bool {
	CONVERSION_SANDSTONE.contains(&kind)
}

fn is_boulder(kind: u16) -> bool {
	BOULDERS.contains(&kind)
}

fn is_platform(kind: u16) -> bool {
	PLATFORMS.contains(&kind)
}

fn tile_at(world: &World, x: i32, y: i32) -> Option<crate::world::Tile> {
	world.tiles.get(x, y).copied()
}

fn active(world: &World, x: i32, y: i32) -> bool {
	tile_at(world, x, y).is_some_and(|t| t.active)
}

fn kind(world: &World, x: i32, y: i32) -> u16 {
	tile_at(world, x, y).map_or(0, |t| t.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	tile_at(world, x, y).map_or(0, |t| t.wall)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
	tile_at(world, x, y).map_or(0, |t| t.liquid)
}

fn frame_x(world: &World, x: i32, y: i32) -> i32 {
	i32::from(world.tiles.frame_x(x, y))
}

fn frame_y(world: &World, x: i32, y: i32) -> i32 {
	i32::from(world.tiles.frame_y(x, y))
}

fn slope(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.slope(x, y)
}

fn half_brick(world: &World, x: i32, y: i32) -> bool {
	world.tiles.half_brick(x, y)
}

fn in_active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.in_active(x, y)
}

fn is_solid_kind(world: &World, x: i32, y: i32) -> bool {
	world.is_solid(kind(world, x, y))
}

fn neighbor_type(world: &World, x: i32, y: i32) -> i32 {
	if active(world, x, y) {
		i32::from(kind(world, x, y))
	} else {
		-1
	}
}

fn set_frame(world: &mut World, x: i32, y: i32, fx: i32, fy: i32) {
	world.tiles.set_frame(x, y, fx as i16, fy as i16);
}

fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(slope(world, x, y), 1 | 2)
}

fn platform_proper_top_frame(fx: i32) -> bool {
	let num = fx / 18;
	(0..=7).contains(&num) || (12..=16).contains(&num) || (25..=26).contains(&num)
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return true;
	}
	let Some(t) = tile_at(world, x, y) else {
		return true;
	};
	t.active
		&& (world.is_solid(t.tile_type)
			|| SOLID_TOP.get(t.tile_type as usize).copied().unwrap_or(false))
		&& (!top_slope(world, x, y)
			|| (is_platform(t.tile_type) && platform_proper_top_frame(frame_x(world, x, y))))
		&& !half_brick(world, x, y)
		&& !in_active(world, x, y)
}

/// `WorldGen.InvalidTileForPilesOrSpeleothems`.
fn invalid_tile_for_piles(world: &World, x: i32, y: i32) -> bool {
	world.tiles.in_world(x, y, 2) && active(world, x, y) && is_boulder(kind(world, x, y))
}

fn clear_tile(world: &mut World, x: i32, y: i32) {
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.tile_type = 0;
		t.active = false;
	}
	set_frame(world, x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// `WorldGen.KillTile` final state, followed by `SquareTileFrame`.
fn kill_tile(world: &mut World, x: i32, y: i32, destroy: &mut bool) {
	let Some(t) = tile_at(world, x, y) else {
		return;
	};
	if !t.active {
		return;
	}
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.active = false;
		t.tile_type = 0;
	}
	set_frame(world, x, y, -1, -1);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_in_active(x, y, false);
	square_tile_frame(world, x, y, destroy);
}

fn square_tile_frame(world: &mut World, x: i32, y: i32, destroy: &mut bool) {
	for dx in -1..=1 {
		for dy in -1..=1 {
			tile_frame(world, x + dx, y + dy, destroy);
		}
	}
}

fn tile_frame(world: &mut World, x: i32, y: i32, destroy: &mut bool) {
	let Some(t) = tile_at(world, x, y) else {
		return;
	};
	if !t.active {
		return;
	}
	match t.tile_type {
		SMALL_PILES => check_pile(world, x, y, destroy),
		LARGE_PILES | LARGE_PILES2 => check3x2(world, x, y, t.tile_type, destroy),
		TREES => check_tree(world, x, y, destroy),
		VANITY_TREE_SAKURA => check_tree_with_settings(world, x, y, destroy),
		_ => {}
	}
}

/// `WorldGen.CheckPile`: only the parts that can kill a broken small pile.
fn check_pile(world: &mut World, x: i32, y: i32, destroy: &mut bool) {
	let t = tile_at(world, x, y).expect("pile in world");
	if world.tiles.frame_y(x, y) == 18 || t.tile_type == 649 {
		check2x1(world, x, y, t.tile_type, destroy);
	} else if !solid_tile_allow_bottom_slope(world, x, y + 1) {
		kill_tile(world, x, y, destroy);
	}
}

/// `WorldGen.Check2x1` for type 185: kill both halves when the pair broke.
fn check2x1(world: &mut World, x: i32, y: i32, pile_type: u16, destroy: &mut bool) {
	if *destroy {
		return;
	}
	let fx = frame_x(world, x, y) / 18;
	let left = x - fx % 2;
	let l = tile_at(world, left, y);
	let r = tile_at(world, left + 1, y);
	let mut pair_ok = true;
	if l.is_some_and(|t| t.active)
		&& r.is_some_and(|t| t.active)
		&& world.tiles.frame_x(left + 1, y) == world.tiles.frame_x(left, y) + 18
		&& l.unwrap().tile_type == pile_type
		&& r.unwrap().tile_type == pile_type
	{
		pair_ok = false;
	}
	if !pair_ok {
		return;
	}
	if !solid_tile_allow_bottom_slope(world, left, y + 1)
		|| !solid_tile_allow_bottom_slope(world, left + 1, y + 1)
	{
		pair_ok = true;
	}
	let style = fx / 2 + (frame_y(world, x, y) / 18 - 1) * 52;
	if (25..=30).contains(&style) || (41..=46).contains(&style) || (62..=64).contains(&style) {
		for c in left..left + 2 {
			let below = kind(world, c, y + 1);
			if (25..=30).contains(&style)
				&& !is_snow(below)
				&& !is_ice(below)
				&& below != 162
				&& below != 224
			{
				pair_ok = true;
			}
			if ((41..=46).contains(&style) || (62..=64).contains(&style))
				&& !is_sand(below)
				&& !is_hardened_sand(below)
				&& !is_sandstone(below)
			{
				pair_ok = true;
			}
		}
	}
	if !pair_ok {
		return;
	}
	*destroy = true;
	if kind(world, left, y) == pile_type {
		kill_tile(world, left, y, destroy);
	}
	if kind(world, left + 1, y) == pile_type {
		kill_tile(world, left + 1, y, destroy);
	}
	*destroy = false;
}

/// `WorldGen.Check3x2` for large piles (`186`/`187`).
fn check3x2(world: &mut World, i: i32, j: i32, tile_type: u16, destroy: &mut bool) {
	if *destroy {
		return;
	}
	let mut flag = false;
	let num3 = frame_y(world, i, j) / 36;
	let num4 = frame_y(world, i, j) % 36;
	let anchor_y = j - num4 / 18;
	let mut style_index = frame_x(world, i, j) / 18;
	let mut num6 = 0;
	while style_index > 2 {
		style_index -= 3;
		num6 += 1;
	}
	let anchor_x = i - style_index;
	let num7 = num6 * 54;
	let num8 = anchor_y + 2;
	for k in anchor_x..anchor_x + 3 {
		for l in anchor_y..num8 {
			let Some(t) = tile_at(world, k, l) else {
				flag = true;
				continue;
			};
			if !t.active
				|| t.tile_type != tile_type
				|| frame_x(world, k, l) != (k - anchor_x) * 18 + num7
				|| frame_y(world, k, l) != (l - anchor_y) * 18 + num3 * 36
			{
				flag = true;
			}
		}
		if tile_type == LARGE_PILES {
			if !solid_tile_allow_bottom_slope(world, k, num8) {
				flag = true;
			}
			if invalid_tile_for_piles(world, k, num8) {
				flag = true;
			}
			let below = kind(world, k, num8);
			if !active(world, k, num8) {
				continue;
			}
			if (26..=31).contains(&num6)
				&& !is_snow(below)
				&& !is_ice(below)
				&& below != 162
				&& below != 224
			{
				flag = true;
			}
			if (32..=34).contains(&num6) && !is_mud(below) && below != 70 {
				flag = true;
			}
		} else {
			if !solid_tile_allow_bottom_slope(world, k, num8) {
				flag = true;
				continue;
			}
			if invalid_tile_for_piles(world, k, num8) {
				flag = true;
				continue;
			}
			let below = kind(world, k, num8);
			if !active(world, k, num8) {
				continue;
			}
			if (0..=5).contains(&num6) && !is_mud(below) && below != 60 && below != 226 {
				flag = true;
			}
			if (6..=8).contains(&num6)
				&& below != 57
				&& below != 58
				&& below != 75
				&& below != 76
			{
				flag = true;
			}
			if (29..=34).contains(&num6)
				&& !is_sand(below)
				&& !is_hardened_sand(below)
				&& !is_sandstone(below)
			{
				flag = true;
			}
		}
	}
	if tile_type == LARGE_PILES2
		&& frame_x(world, anchor_x, anchor_y) >= 756
		&& frame_x(world, anchor_x, anchor_y) <= 900
		&& kind(world, anchor_x, anchor_y + 2) != 2
		&& kind(world, anchor_x + 1, anchor_y + 2) != 2
		&& kind(world, anchor_x + 2, anchor_y + 2) != 2
		&& kind(world, anchor_x, anchor_y + 2) != 477
		&& kind(world, anchor_x + 1, anchor_y + 2) != 477
		&& kind(world, anchor_x + 2, anchor_y + 2) != 477
		&& kind(world, anchor_x, anchor_y + 2) != 492
		&& kind(world, anchor_x + 1, anchor_y + 2) != 492
		&& kind(world, anchor_x + 2, anchor_y + 2) != 492
	{
		for m in anchor_x..anchor_x + 3 {
			for n in anchor_y..anchor_y + 2 {
				let fx = frame_x(world, m, n) - 378;
				set_frame(world, m, n, fx, frame_y(world, m, n));
			}
		}
		for m in anchor_x..anchor_x + 3 {
			for n in anchor_y..anchor_y + 2 {
				if let Some(t) = world.tiles.get_mut(m, n) {
					t.tile_type = LARGE_PILES;
				}
			}
		}
	}
	if !flag {
		return;
	}
	*destroy = true;
	for m in anchor_x..anchor_x + 3 {
		for n in anchor_y..num8 {
			if active(world, m, n) && kind(world, m, n) == tile_type {
				kill_tile(world, m, n, destroy);
			}
		}
	}
	*destroy = false;
}

fn convert_tree_ground(below: i32) -> i32 {
	match below {
		23 | 661 | 477 | 60 | 70 | 109 | 147 | 199 | 662 | 492 => 2,
		_ => below,
	}
}

/// `WorldGen.CheckTree` for type `5`.
fn check_tree(world: &mut World, i: i32, j: i32, destroy: &mut bool) {
	let Some(t) = tile_at(world, i, j) else {
		return;
	};
	if !t.active {
		return;
	}
	let tree_type = i32::from(t.tile_type);
	let frame_x0 = frame_x(world, i, j);
	let frame_y0 = frame_y(world, i, j);
	let num2 = neighbor_type(world, i - 1, j);
	let num3 = neighbor_type(world, i + 1, j);
	let num = neighbor_type(world, i, j - 1);
	let num4 = convert_tree_ground(neighbor_type(world, i, j + 1));

	let fx = |w: &World| frame_x(w, i, j);
	let fy = |w: &World| frame_y(w, i, j);
	if num4 != 2
		&& num4 != tree_type
		&& ((fx(world) == 0 && fy(world) <= 130)
			|| (fx(world) == 22 && fy(world) <= 130)
			|| (fx(world) == 44 && fy(world) <= 130))
	{
		kill_tile(world, i, j, destroy);
	}
	if (22..=44).contains(&fx(world)) && (132..=176).contains(&fy(world)) {
		if num4 != 2 {
			kill_tile(world, i, j, destroy);
		} else if (fx(world) != 22 || num2 != tree_type) && (fx(world) != 44 || num3 != tree_type) {
			kill_tile(world, i, j, destroy);
		}
	} else if (fx(world) == 88 && (0..=44).contains(&fy(world)))
		|| (fx(world) == 66 && (66..=130).contains(&fy(world)))
		|| (fx(world) == 110 && (66..=110).contains(&fy(world)))
		|| (fx(world) == 132 && (0..=176).contains(&fy(world)))
	{
		let num5 = fy(world) % 66;
		if num2 == tree_type && num3 == tree_type {
			set_frame(world, i, j, 110, 66 + num5);
		} else if num2 == tree_type {
			set_frame(world, i, j, 88, num5);
		} else if num3 == tree_type {
			set_frame(world, i, j, 66, 66 + num5);
		} else {
			set_frame(world, i, j, 0, num5);
		}
	}
	if (132..=176).contains(&fy(world)) && matches!(fx(world), 0 | 66 | 88) {
		let num6 = fy(world) % 66;
		if num4 != 2 {
			kill_tile(world, i, j, destroy);
		}
		if num2 != tree_type && num3 != tree_type {
			set_frame(world, i, j, 0, num6);
		} else if num2 != tree_type {
			set_frame(world, i, j, 0, 132 + num6);
		} else if num3 != tree_type {
			set_frame(world, i, j, 66, 132 + num6);
		} else {
			set_frame(world, i, j, 88, 132 + num6);
		}
	}
	if (fx(world) == 66 && matches!(fy(world), 0 | 22 | 44))
		|| (fx(world) == 44 && matches!(fy(world), 198 | 220 | 242))
	{
		if num3 != tree_type {
			kill_tile(world, i, j, destroy);
		}
	} else if (fx(world) == 88 && matches!(fy(world), 66 | 88 | 110))
		|| (fx(world) == 66 && matches!(fy(world), 198 | 220 | 242))
	{
		if num2 != tree_type {
			kill_tile(world, i, j, destroy);
		}
	} else if num4 == -1 || num4 == 23 {
		kill_tile(world, i, j, destroy);
	} else if num != tree_type
		&& fy(world) < 198
		&& ((fx(world) != 22 && fx(world) != 44) || fy(world) < 132)
	{
		let num7 = fy(world) % 66;
		if num2 == tree_type || num3 == tree_type {
			if num4 == tree_type {
				if num2 == tree_type && num3 == tree_type {
					set_frame(world, i, j, 132, 132 + num7);
				} else if num2 == tree_type {
					set_frame(world, i, j, 132, num7);
				} else if num3 == tree_type {
					set_frame(world, i, j, 132, 66 + num7);
				}
			} else if num2 == tree_type && num3 == tree_type {
				set_frame(world, i, j, 154, 132 + num7);
			} else if num2 == tree_type {
				set_frame(world, i, j, 154, num7);
			} else if num3 == tree_type {
				set_frame(world, i, j, 154, 66 + num7);
			}
		} else {
			set_frame(world, i, j, 110, num7);
		}
	}
	if frame_x(world, i, j) != frame_x0
		&& frame_y(world, i, j) != frame_y0
		&& frame_x0 >= 0
		&& frame_y0 >= 0
	{
		tile_frame(world, i - 1, j, destroy);
		tile_frame(world, i + 1, j, destroy);
		tile_frame(world, i, j - 1, destroy);
		tile_frame(world, i, j + 1, destroy);
	}
}

fn vanity_ground_test(below: i32) -> bool {
	below >= 0 && VANITY_GRASS.contains(&(below as u16))
}

/// `WorldGen.CheckTreeWithSettings` with the vanity-tree ground test.
fn check_tree_with_settings(world: &mut World, x: i32, y: i32, destroy: &mut bool) {
	let Some(t) = tile_at(world, x, y) else {
		return;
	};
	if !t.active {
		return;
	}
	let tree_type = i32::from(t.tile_type);
	let frame_x0 = frame_x(world, x, y);
	let frame_y0 = frame_y(world, x, y);
	let num2 = neighbor_type(world, x - 1, y);
	let num3 = neighbor_type(world, x + 1, y);
	let num = neighbor_type(world, x, y - 1);
	let num4 = neighbor_type(world, x, y + 1);
	let ground_valid = vanity_ground_test(num4);
	let flag2 = num3 == tree_type;
	let flag3 = num2 == tree_type;

	let fx = |w: &World| frame_x(w, x, y);
	let fy = |w: &World| frame_y(w, x, y);
	if !ground_valid
		&& num4 != tree_type
		&& ((fx(world) == 0 && fy(world) <= 130)
			|| (fx(world) == 22 && fy(world) <= 130)
			|| (fx(world) == 44 && fy(world) <= 130))
	{
		kill_tile(world, x, y, destroy);
	}
	if (22..=44).contains(&fx(world)) && (132..=176).contains(&fy(world)) {
		if !ground_valid {
			kill_tile(world, x, y, destroy);
		} else if !(fx(world) == 22 && flag3) && !(fx(world) == 44 && flag2) {
			kill_tile(world, x, y, destroy);
		}
	} else if (fx(world) == 88 && (0..=44).contains(&fy(world)))
		|| (fx(world) == 66 && (66..=130).contains(&fy(world)))
		|| (fx(world) == 110 && (66..=110).contains(&fy(world)))
		|| (fx(world) == 132 && (0..=176).contains(&fy(world)))
	{
		let num5 = fy(world) % 66;
		if flag3 && flag2 {
			set_frame(world, x, y, 110, 66 + num5);
		} else if flag3 {
			set_frame(world, x, y, 88, num5);
		} else if flag2 {
			set_frame(world, x, y, 66, 66 + num5);
		} else {
			set_frame(world, x, y, 0, num5);
		}
	}
	if (132..=176).contains(&fy(world)) && matches!(fx(world), 0 | 66 | 88) {
		let num6 = fy(world) % 66;
		if !ground_valid {
			kill_tile(world, x, y, destroy);
		} else if !flag3 && !flag2 {
			set_frame(world, x, y, 0, num6);
		} else if !flag3 {
			set_frame(world, x, y, 0, 132 + num6);
		} else if !flag2 {
			set_frame(world, x, y, 66, 132 + num6);
		} else {
			set_frame(world, x, y, 88, 132 + num6);
		}
	}
	if (fx(world) == 66 && matches!(fy(world), 0 | 22 | 44))
		|| (fx(world) == 44 && matches!(fy(world), 198 | 220 | 242))
	{
		if !flag2 {
			kill_tile(world, x, y, destroy);
		}
	} else if (fx(world) == 88 && matches!(fy(world), 66 | 88 | 110))
		|| (fx(world) == 66 && matches!(fy(world), 198 | 220 | 242))
	{
		if !flag3 {
			kill_tile(world, x, y, destroy);
		}
	} else if num4 == -1 {
		kill_tile(world, x, y, destroy);
	} else if num != tree_type
		&& fy(world) < 198
		&& ((fx(world) != 22 && fx(world) != 44) || fy(world) < 132)
	{
		let num7 = fy(world) % 66;
		if flag3 || flag2 {
			if num4 == tree_type {
				if flag3 && flag2 {
					set_frame(world, x, y, 132, 132 + num7);
				} else if flag3 {
					set_frame(world, x, y, 132, num7);
				} else if flag2 {
					set_frame(world, x, y, 132, 66 + num7);
				}
			} else if flag3 && flag2 {
				set_frame(world, x, y, 154, 132 + num7);
			} else if flag3 {
				set_frame(world, x, y, 154, num7);
			} else if flag2 {
				set_frame(world, x, y, 154, 66 + num7);
			}
		} else {
			set_frame(world, x, y, 110, num7);
		}
	}
	if frame_x(world, x, y) != frame_x0
		&& frame_y(world, x, y) != frame_y0
		&& frame_x0 >= 0
		&& frame_y0 >= 0
	{
		tile_frame(world, x - 1, y, destroy);
		tile_frame(world, x + 1, y, destroy);
		tile_frame(world, x, y - 1, destroy);
		tile_frame(world, x, y + 1, destroy);
	}
}

/// `WorldGen.IsFitToPlaceFlowerIn` for type `3`.
fn is_fit_to_place_flower(world: &World, x: i32, y: i32) -> bool {
	if y < 1 || y > world.tiles.height - 1 {
		return false;
	}
	if !active(world, x, y + 1) {
		return false;
	}
	if slope(world, x, y + 1) != 0 || half_brick(world, x, y + 1) {
		return false;
	}
	matches!(kind(world, x, y + 1), 2 | 78 | 380 | 477 | 579)
}

fn next_from_list(rng: &mut UnifiedRandom, list: &[i32]) -> i32 {
	list[rng.next_below(list.len() as i32) as usize]
}

/// The `WorldGen.PlaceTile(m, n, 3)` slice reachable from this pass.
fn place_tile(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
	if active(world, i, j) && kind(world, i, j) == FALLEN_LOG {
		return false;
	}
	if !world.tiles.in_world(i, j, 0) {
		return false;
	}
	if liquid(world, i, j) > 0 {
		return false;
	}
	if !active(world, i, j) {
		clear_tile(world, i, j);
	}
	if is_fit_to_place_flower(world, i, j) {
		let below = kind(world, i, j + 1);
		if matches!(below, 78 | 380 | 579) {
			if let Some(t) = world.tiles.get_mut(i, j) {
				t.active = true;
				t.tile_type = PLANT;
			}
			let mut frame = next_from_list(rng, &FLOWER_FRAMES);
			if matches!(frame, 21 | 24 | 27 | 30 | 33 | 36 | 39 | 42) {
				frame += rng.next_below(3);
			}
			set_frame(world, i, j, frame * 18, 0);
		} else if WALLS_ALLOWING_PLANTS.contains(&wall(world, i, j))
			&& WALLS_ALLOWING_PLANTS.contains(&wall(world, i, j + 1))
		{
			if rng.next_below(50) == 0 {
				if let Some(t) = world.tiles.get_mut(i, j) {
					t.active = true;
					t.tile_type = PLANT;
				}
				set_frame(world, i, j, 144, 0);
			} else if rng.next_below(35) == 0 || (63..=70).contains(&wall(world, i, j)) {
				if let Some(t) = world.tiles.get_mut(i, j) {
					t.active = true;
					t.tile_type = PLANT;
				}
				let frame = next_from_list(rng, &PLANT_FRAMES);
				set_frame(world, i, j, frame * 18, 0);
			} else {
				if let Some(t) = world.tiles.get_mut(i, j) {
					t.active = true;
					t.tile_type = PLANT;
				}
				set_frame(world, i, j, rng.next_below(6) * 18, 0);
			}
		}
	}
	if active(world, i, j) {
		square_tile_frame(world, i, j, &mut false);
	}
	active(world, i, j)
}

/// `GenPassNameID.Flowers` (normal seed).
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let count = (f64::from(max_x) * 0.004) as i32;
	let mut destroy = false;
	for _ in 0..count {
		let mut num2 = rng.next_range(100, max_x - 100);
		let num3 = rng.next_range(15, 30);
		let num4 = rng.next_range(15, 30);
		let mut l = num4;
		while f64::from(l) < world.main_world_surface - f64::from(num4) - 1.0 {
			if active(world, num2, l) {
				if world.gen.log_x >= 0 {
					num2 = world.gen.log_x;
					l = world.gen.log_y;
					world.gen.log_x = -1;
				}
				let num7 = next_from_list(rng, &[21, 24, 27, 30, 33, 36, 39, 42]);
				for m in (num2 - num3)..(num2 + num3) {
					for n in (l - num4)..(l + num4) {
						if !world.tiles.in_world(m, n, 5) {
							continue;
						}
						let tile4_active = active(world, m, n);
						let type4 = kind(world, m, n);
						let type5 = kind(world, m, n + 1);
						let type6 = kind(world, m, n + 2);
						if (tile4_active && type4 == FALLEN_LOG)
							|| (tile4_active && is_solid_kind(world, m, n))
						{
							continue;
						}
						if tile4_active && type4 == PLANT {
							let frame = (num7 + rng.next_below(3)) * 18;
							set_frame(world, m, n, frame, frame_y(world, m, n));
							if rng.next_below(3) != 0 {
								if let Some(t) = world.tiles.get_mut(m, n) {
									t.tile_type = PLANTS2;
								}
							}
						} else if wall(world, m, n + 1) == 0
							&& active(world, m, n + 1)
							&& (type5 == 2
								|| ((type5 == CLAY_BLOCK || type5 == STONE || is_ore(type5))
									&& !tile4_active))
							&& (!tile4_active
								|| type4 == SMALL_PILES
								|| type4 == LARGE_PILES
								|| type4 == LARGE_PILES2
								|| (type4 == TREES && f64::from(m) < f64::from(max_x) * 0.48)
								|| f64::from(m) > f64::from(max_x) * 0.52)
						{
							if type5 == CLAY_BLOCK || type5 == STONE || is_ore(type5) {
								if let Some(t) = world.tiles.get_mut(m, n + 1) {
									t.tile_type = 2;
								}
								if type6 == CLAY_BLOCK || type6 == STONE || is_ore(type6) {
									if let Some(t) = world.tiles.get_mut(m, n + 2) {
										t.tile_type = 2;
									}
								}
							}
							kill_tile(world, m, n, &mut destroy);
							if rng.next_below(2) == 0 {
								world.tiles.set_slope(m, n + 1, 0);
								world.tiles.set_half_brick(m, n + 1, false);
							}
							place_tile(world, rng, m, n);
							if active(world, m, n) && kind(world, m, n) == PLANT {
								let frame = (num7 + rng.next_below(3)) * 18;
								set_frame(world, m, n, frame, frame_y(world, m, n));
								if rng.next_below(3) != 0 {
									if let Some(t) = world.tiles.get_mut(m, n) {
										t.tile_type = PLANTS2;
									}
								}
							}
							let type6 = kind(world, m, n + 2);
							if type6 == CLAY_BLOCK || type6 == STONE || is_ore(type6) {
								if let Some(t) = world.tiles.get_mut(m, n + 2) {
									t.tile_type = 0;
								}
							}
						}
					}
				}
				break;
			}
			l += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{is_fit_to_place_flower, place_tile};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn flowers_need_plain_grass_below() {
		let mut world = World::new(16, 16, 1);
		let below = world.tiles.get_mut(4, 9).unwrap();
		below.active = true;
		below.tile_type = 2;
		assert!(is_fit_to_place_flower(&world, 4, 8));
		world.tiles.get_mut(4, 9).unwrap().tile_type = 1;
		assert!(!is_fit_to_place_flower(&world, 4, 8));
	}

	#[test]
	fn place_tile_consumes_the_wall_branch_draws() {
		let mut world = World::new(16, 16, 1);
		let below = world.tiles.get_mut(4, 9).unwrap();
		below.active = true;
		below.tile_type = 2;
		let mut rng = UnifiedRandom::new(7);
		assert!(place_tile(&mut world, &mut rng, 4, 8));
		assert_eq!(world.tiles.get(4, 8).unwrap().tile_type, 3);
	}
}
