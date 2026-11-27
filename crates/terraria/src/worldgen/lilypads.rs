//! Pass 102: `LilypadsCattailsBambooAndSeaweed`.
//!
//! Ports the inline callback plus the `WorldGen` helpers it reaches:
//! `PlaceLilyPad`/`CheckLilyPad`, `PlaceCatTail`/`GrowCatTail`/`CheckCatTail`,
//! `PlaceBamboo`/`CheckBamboo`, `GrowCheckSeaweed`, `PlaceUnderwaterPlant`/
//! `CanUnderwaterPlantGrowHere`/`CheckUnderwaterPlant`, and the frame paths
//! `SquareTileFrame` reaches for those four plant types.
//!
//! Normal-seed generation: `Skyblock.denyAllGeneration`, `remixWorldGen`, and
//! the net-mode/world-loading branches are off. Paint and coating are not part
//! of the dump, so the colour copies are omitted.

use super::World;
use crate::placement;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const LILYPAD: u16 = 518;
const CAT_TAIL: u16 = 519;
const SEAWEED: u16 = 549;
const BAMBOO: u16 = 571;
const MUSHROOM_PLANT: u16 = 71;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `WorldGen.catTailDistance`.
const CAT_TAIL_DISTANCE: i32 = 8;

/// `TileID.Sets.Platforms`.
const PLATFORMS: [u16; 7] = [19, 427, 435, 436, 437, 438, 439];
/// `TileID.Sets.Conversion.Sand`.
const SAND: [u16; 4] = [53, 112, 116, 234];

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

fn half_brick(world: &World, x: i32, y: i32) -> bool {
	world.tiles.half_brick(x, y)
}

fn in_active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.in_active(x, y)
}

fn frame_x(world: &World, x: i32, y: i32) -> i16 {
	world.tiles.frame_x(x, y)
}

fn frame_y(world: &World, x: i32, y: i32) -> i16 {
	world.tiles.frame_y(x, y)
}

fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(slope(world, x, y), 1 | 2)
}

fn solid(world: &World, tile_type: u16) -> bool {
	world.is_solid(tile_type)
}

fn solid_top(tile_type: u16) -> bool {
	tile_traits::SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}

fn is_platform(tile_type: u16) -> bool {
	PLATFORMS.contains(&tile_type)
}

fn is_sand(tile_type: u16) -> bool {
	SAND.contains(&tile_type)
}

fn is_cut(tile_type: u16) -> bool {
	placement::is_cut(tile_type)
}

fn is_frame_important(tile_type: u16) -> bool {
	placement::is_frame_important(tile_type)
}

/// `WorldGen.InWorld(x, y, fluff)`.
fn in_world(world: &World, x: i32, y: i32, fluff: i32) -> bool {
	world.tiles.in_world(x, y, fluff)
}

fn set_active(world: &mut World, x: i32, y: i32, value: bool) {
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.active = value;
	}
}

fn set_type(world: &mut World, x: i32, y: i32, value: u16) {
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.tile_type = value;
	}
}

fn set_frame_x(world: &mut World, x: i32, y: i32, value: i16) {
	let fy = frame_y(world, x, y);
	world.tiles.set_frame(x, y, value, fy);
}

fn set_frame_y(world: &mut World, x: i32, y: i32, value: i16) {
	let fx = frame_x(world, x, y);
	world.tiles.set_frame(x, y, fx, value);
}

/// `WorldGen.SolidTile(x, y)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(t) = world.tiles.get(x, y) else {
		return true;
	};
	t.active
		&& solid(world, t.tile_type)
		&& !solid_top(t.tile_type)
		&& !half_brick(world, x, y)
		&& slope(world, x, y) == 0
		&& !in_active(world, x, y)
}

/// `WorldGen.PlatformProperTopFrame`.
fn platform_proper_top_frame(fx: i32) -> bool {
	let num = fx / 18;
	(0..=7).contains(&num) || (12..=16).contains(&num) || (25..=26).contains(&num)
}

/// `WorldGen.TopEdgeCanBeAttachedTo`.
fn top_edge_can_be_attached_to(world: &World, x: i32, y: i32) -> bool {
	let Some(t) = world.tiles.get(x, y) else {
		return true;
	};
	t.active
		&& (solid(world, t.tile_type) || solid_top(t.tile_type))
		&& (!top_slope(world, x, y)
			|| (is_platform(t.tile_type)
				&& platform_proper_top_frame(i32::from(frame_x(world, x, y)))))
		&& !half_brick(world, x, y)
		&& !in_active(world, x, y)
}

/// `Tile.Clear(TileDataType.Tile | TileDataType.TilePaint | TileDataType.Slope)`.
fn clear_tile(world: &mut World, x: i32, y: i32) {
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.tile_type = 0;
		t.active = false;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// `WorldGen.KillTile` for the non-solid plants this pass can destroy.
fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if !in_world(world, x, y, 0) || !active(world, x, y) {
		return;
	}
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.active = false;
		t.tile_type = 0;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_in_active(x, y, false);
	square_tile_frame(world, rng, x, y);
}

/// `WorldGen.PlaceLilyPad`.
fn place_lily_pad(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut num = j;
	if x < 50 || x > max_x - 50 || num < 50 || num > max_y - 50 {
		return false;
	}
	if active(world, x, num) || liquid(world, x, num) == 0 || liquid_type(world, x, num) != 0 {
		return false;
	}
	while liquid(world, x, num) > 0 && num > 50 {
		num -= 1;
	}
	num += 1;
	if active(world, x, num)
		|| active(world, x, num - 1)
		|| liquid(world, x, num) == 0
		|| liquid_type(world, x, num) != 0
	{
		return false;
	}
	let kind = wall(world, x, num);
	if kind != 0 && kind != 15 && kind != 70 && (kind < 63 || kind > 68) {
		return false;
	}
	let num2 = 5;
	let mut num3 = 0;
	for i in x - num2..=x + num2 {
		for k in num - num2..=num + num2 {
			if active(world, i, k) && tile_type(world, i, k) == LILYPAD {
				num3 += 1;
			}
		}
	}
	if num3 > 3 {
		return false;
	}
	let mut l = num;
	while (!active(world, x, l) || !solid(world, tile_type(world, x, l)) || solid_top(tile_type(world, x, l)))
		&& l < max_y - 50
	{
		if active(world, x, l) && tile_type(world, x, l) == CAT_TAIL {
			return false;
		}
		l += 1;
	}
	let num4 = 12;
	if l - num > num4 {
		return false;
	}
	if l - num < 3 {
		return false;
	}
	let kind = tile_type(world, x, l);
	let mut num5: i16 = -1;
	if kind == 2 || kind == 477 {
		num5 = 0;
	}
	if kind == 109 || kind == 492 || kind == 116 {
		num5 = 18;
	}
	if kind == 60 {
		num5 = 36;
	}
	if num5 < 0 {
		return false;
	}
	set_active(world, x, num, true);
	set_type(world, x, num, LILYPAD);
	let fx = if rng.next_below(2) == 0 {
		(18 * rng.next_below(3)) as i16
	} else if rng.next_below(15) == 0 {
		(18 * rng.next_below(18)) as i16
	} else {
		let num6 = max_x / 5;
		let style = if x < num6 {
			rng.next_range(6, 9)
		} else if x < num6 * 2 {
			rng.next_range(9, 12)
		} else if x < num6 * 3 {
			rng.next_range(3, 6)
		} else if x < num6 * 4 {
			rng.next_range(15, 18)
		} else {
			rng.next_range(12, 15)
		};
		(18 * style) as i16
	};
	world.tiles.set_frame(x, num, fx, num5);
	world.tiles.set_half_brick(x, num, false);
	world.tiles.set_slope(x, num, 0);
	square_tile_frame(world, rng, x, num);
	true
}

/// `WorldGen.PlaceCatTail`.
fn place_cat_tail(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) -> (i32, i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut num = j;
	if x < 50 || x > max_x - 50 || num < 50 || num > max_y - 50 {
		return (-1, -1);
	}
	if (active(world, x, num) && tile_type(world, x, num) != MUSHROOM_PLANT)
		|| liquid(world, x, num) == 0
		|| liquid_type(world, x, num) != 0
	{
		return (-1, -1);
	}
	while liquid(world, x, num) > 0 && num > 50 {
		num -= 1;
	}
	num += 1;
	if active(world, x, num)
		|| active(world, x, num - 1)
		|| liquid(world, x, num) == 0
		|| liquid_type(world, x, num) != 0
	{
		return (-1, -1);
	}
	let kind = wall(world, x, num);
	if kind != 0 && kind != 80 && kind != 81 && kind != 69 && (kind < 63 || kind > 68) {
		return (-1, -1);
	}
	let num2 = 7;
	let mut num3 = 0;
	for i in x - num2..=x + num2 {
		for k in num - num2..=num + num2 {
			if active(world, i, k) && tile_type(world, i, k) == CAT_TAIL {
				num3 += 1;
				break;
			}
		}
	}
	if num3 > 3 {
		return (-1, -1);
	}
	let mut l = num;
	while (!active(world, x, l) || !solid(world, tile_type(world, x, l)) || solid_top(tile_type(world, x, l)))
		&& l < max_y - 50
	{
		if active(world, x, l) && tile_type(world, x, l) != MUSHROOM_PLANT {
			return (-1, -1);
		}
		l += 1;
	}
	let num4 = CAT_TAIL_DISTANCE - 1;
	if l - num > num4 {
		return (-1, -1);
	}
	if l - num < 2 {
		return (-1, -1);
	}
	let kind = tile_type(world, x, l);
	if !nactive(world, x, l) {
		return (-1, -1);
	}
	let mut num5: i16 = -1;
	match kind {
		2 | 477 => num5 = 0,
		53 => {
			if x < BEACH_DISTANCE || x > max_x - BEACH_DISTANCE {
				return (-1, -1);
			}
			num5 = 18;
		}
		199 | 234 | 662 => num5 = 54,
		23 | 112 | 661 => num5 = 72,
		70 => num5 = 90,
		_ => {}
	}
	if num5 < 0 {
		return (-1, -1);
	}
	if top_slope(world, x, l) {
		if rng.next_below(3) != 0 {
			world.tiles.set_slope(x, l, 0);
		} else {
			return (-1, -1);
		}
	} else if half_brick(world, x, l) {
		return (-1, -1);
	}
	num = l - 1;
	set_active(world, x, num, true);
	set_type(world, x, num, CAT_TAIL);
	world.tiles.set_frame(x, num, 0, num5);
	world.tiles.set_half_brick(x, num, false);
	world.tiles.set_slope(x, num, 0);
	square_tile_frame(world, rng, x, num);
	(x, num)
}

/// `WorldGen.GrowCatTail`.
fn grow_cat_tail(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
	let max_y = world.tiles.height;
	let mut num = j;
	while liquid(world, x, num) > 0 && num > 50 {
		num -= 1;
	}
	num += 1;
	let mut i = num;
	while (!active(world, x, i) || !solid(world, tile_type(world, x, i)) || solid_top(tile_type(world, x, i)))
		&& i < max_y - 50
	{
		i += 1;
	}
	num = i - 1;
	while active(world, x, num) && tile_type(world, x, num) == CAT_TAIL {
		num -= 1;
	}
	num += 1;
	if !active(world, x, num) || tile_type(world, x, num) != CAT_TAIL {
		return;
	}
	if frame_x(world, x, num) == 90
		&& active(world, x, num - 1)
		&& is_cut(tile_type(world, x, num - 1))
	{
		kill_tile(world, rng, x, num - 1);
	}
	if active(world, x, num - 1) {
		return;
	}
	if frame_x(world, x, num) == 0 {
		set_frame_x(world, x, num, 18);
		square_tile_frame(world, rng, x, num);
	} else if frame_x(world, x, num) == 18 {
		let fy = frame_y(world, x, num);
		set_frame_x(world, x, num, (18 * rng.next_range(2, 5)) as i16);
		set_active(world, x, num - 1, true);
		set_type(world, x, num - 1, CAT_TAIL);
		world.tiles.set_frame(x, num - 1, 90, fy);
		world.tiles.set_half_brick(x, num - 1, false);
		world.tiles.set_slope(x, num - 1, 0);
		square_tile_frame(world, rng, x, num);
	} else if frame_x(world, x, num) == 90 {
		if liquid(world, x, num - 1) == 0 {
			if !active(world, x, num - 2)
				&& (liquid(world, x, num) > 0
					|| liquid(world, x, num + 1) > 0
					|| liquid(world, x, num + 2) > 0)
				&& rng.next_below(3) == 0
			{
				set_frame_x(world, x, num, 108);
				let fy = frame_y(world, x, num);
				set_active(world, x, num - 1, true);
				set_type(world, x, num - 1, CAT_TAIL);
				world.tiles.set_frame(x, num - 1, 90, fy);
				world.tiles.set_half_brick(x, num - 1, false);
				world.tiles.set_slope(x, num - 1, 0);
				square_tile_frame(world, rng, x, num);
			} else {
				let num2 = rng.next_below(3);
				let fy = frame_y(world, x, num);
				set_frame_x(world, x, num, (126 + num2 * 18) as i16);
				set_active(world, x, num - 1, true);
				set_type(world, x, num - 1, CAT_TAIL);
				world.tiles.set_frame(x, num - 1, (180 + num2 * 18) as i16, fy);
				world.tiles.set_half_brick(x, num - 1, false);
				world.tiles.set_slope(x, num - 1, 0);
				square_tile_frame(world, rng, x, num);
			}
		} else {
			let fy = frame_y(world, x, num);
			set_frame_x(world, x, num, 108);
			set_active(world, x, num - 1, true);
			set_type(world, x, num - 1, CAT_TAIL);
			world.tiles.set_frame(x, num - 1, 90, fy);
			world.tiles.set_half_brick(x, num - 1, false);
			world.tiles.set_slope(x, num - 1, 0);
			square_tile_frame(world, rng, x, num);
		}
	}
	square_tile_frame(world, rng, x, num - 1);
}

/// `WorldGen.CheckCatTail`.
fn check_cat_tail(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
	let max_y = world.tiles.height;
	let mut flag = false;
	let mut num2 = j;
	while (!active(world, x, num2) || !solid(world, tile_type(world, x, num2)) || solid_top(tile_type(world, x, num2)))
		&& num2 < max_y - 50
	{
		if active(world, x, num2) && tile_type(world, x, num2) != CAT_TAIL {
			flag = true;
		}
		if !active(world, x, num2) {
			break;
		}
		num2 += 1;
	}
	let mut num = num2 - 1;
	while liquid(world, x, num) > 0 && num > 50 {
		if (active(world, x, num) && tile_type(world, x, num) != CAT_TAIL)
			|| liquid_type(world, x, num) != 0
		{
			flag = true;
		}
		num -= 1;
	}
	num += 1;
	let num3 = num;
	if num2 - num3 > CAT_TAIL_DISTANCE {
		flag = true;
	}
	let down = tile_type(world, x, num2);
	let mut num5: i16 = -1;
	match down {
		2 | 477 => num5 = 0,
		53 => num5 = 18,
		199 | 234 | 662 => num5 = 54,
		23 | 112 | 661 => num5 = 72,
		70 => num5 = 90,
		_ => {}
	}
	if !nactive(world, x, num2) {
		flag = true;
	}
	if num5 < 0 {
		flag = true;
	}
	num = num2 - 1;
	if !active(world, x, num) {
		for num6 in (num3..=num).rev() {
			if active(world, x, num6) && tile_type(world, x, num6) == CAT_TAIL {
				num = num6;
				break;
			}
		}
	}
	while active(world, x, num) && tile_type(world, x, num) == CAT_TAIL {
		num -= 1;
	}
	num += 1;
	if liquid(world, x, num2 - 1) < 127 {
		flag = true;
	}
	if frame_x(world, x, num) >= 180 && liquid(world, x, num) > 127 {
		flag = true;
	}
	if frame_x(world, x, num) > 18 {
		let above = frame_x(world, x, num2 - 1);
		if above < 36 || above > 72 {
			flag = true;
		} else if frame_x(world, x, num) < 90 {
			flag = true;
		} else if (108..=162).contains(&frame_x(world, x, num)) {
			set_frame_x(world, x, num, 90);
		}
	}
	if num2 > num + 4
		&& liquid(world, x, num + 4) == 0
		&& tile_type(world, x, num + 3) == CAT_TAIL
	{
		flag = true;
	}
	if flag {
		let mut num7 = num3;
		if num < num3 {
			num7 = num;
		}
		num7 -= 4;
		for i in num7..=num2 {
			if active(world, x, i) && tile_type(world, x, i) == CAT_TAIL {
				kill_tile(world, rng, x, i);
				square_tile_frame(world, rng, x, i);
			}
		}
	} else {
		if num5 == frame_y(world, x, num) {
			return;
		}
		for k in num..num2 {
			if active(world, x, k) && tile_type(world, x, k) == CAT_TAIL {
				set_frame_y(world, x, k, num5);
			}
		}
	}
}

/// `WorldGen.CheckLilyPad`.
fn check_lily_pad(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if liquid_type(world, x, y) != 0 {
		kill_tile(world, rng, x, y);
		return;
	}
	let max_y = world.tiles.height;
	let mut num = y;
	while (!active(world, x, num) || !solid(world, tile_type(world, x, num)) || solid_top(tile_type(world, x, num)))
		&& num < max_y - 50
	{
		num += 1;
	}
	let kind = tile_type(world, x, num);
	let mut num2 = -1i16;
	if kind == 2 || kind == 477 {
		num2 = 0;
	}
	if kind == 109 || kind == 116 {
		num2 = 18;
	}
	if kind == 60 {
		num2 = 36;
	}
	if num2 >= 0 {
		if num2 != frame_y(world, x, y) {
			set_frame_y(world, x, y, num2);
		}
		if liquid(world, x, y - 1) > 0 && !active(world, x, y - 1) {
			let fx = frame_x(world, x, y);
			let fy = frame_y(world, x, y);
			set_active(world, x, y - 1, true);
			set_type(world, x, y - 1, LILYPAD);
			world.tiles.set_frame(x, y - 1, fx, fy);
			world.tiles.set_half_brick(x, y - 1, false);
			world.tiles.set_slope(x, y - 1, 0);
			set_active(world, x, y, false);
			set_type(world, x, y, 0);
			square_tile_frame(world, rng, x, y - 1);
		} else {
			if liquid(world, x, y) != 0 {
				return;
			}
			if !active(world, x, y + 1) {
				let fx = frame_x(world, x, y);
				let fy = frame_y(world, x, y);
				set_active(world, x, y + 1, true);
				set_type(world, x, y + 1, LILYPAD);
				world.tiles.set_frame(x, y + 1, fx, fy);
				world.tiles.set_half_brick(x, y + 1, false);
				world.tiles.set_slope(x, y + 1, 0);
				set_active(world, x, y, false);
				set_type(world, x, y, 0);
				square_tile_frame(world, rng, x, y + 1);
			} else if active(world, x, y + 1)
				&& !is_platform(tile_type(world, x, y + 1))
				&& (!solid(world, tile_type(world, x, y + 1))
					|| solid_top(tile_type(world, x, y + 1)))
			{
				kill_tile(world, rng, x, y);
			}
		}
	} else {
		kill_tile(world, rng, x, y);
	}
}

/// `WorldGen.CanUnderwaterPlantGrowHere`.
fn can_underwater_plant_grow_here(
	world: &World,
	kind: u16,
	x: i32,
	y: i32,
	ignore_self: bool,
) -> bool {
	if !in_world(world, x, y, 50) {
		return false;
	}
	if !ignore_self && active(world, x, y) {
		return false;
	}
	for i in 0..3 {
		if liquid(world, x, y - i) == 0 || liquid_type(world, x, y - i) != 0 {
			return false;
		}
	}
	if !nactive(world, x, y + 1) {
		return false;
	}
	let below_type = tile_type(world, x, y + 1);
	if (!is_sand(below_type) || !top_edge_can_be_attached_to(world, x, y + 1)) && kind != below_type {
		return false;
	}
	let wall = wall(world, x, y);
	if wall != 0 && wall.wrapping_sub(63) > 6 && wall.wrapping_sub(80) > 1 {
		return false;
	}
	true
}

/// `WorldGen.CheckUnderwaterPlant`.
fn check_underwater_plant(world: &mut World, rng: &mut UnifiedRandom, kind: u16, x: i32, y: i32) {
	if !can_underwater_plant_grow_here(world, kind, x, y, true) {
		kill_tile(world, rng, x, y);
		square_tile_frame(world, rng, x, y);
		return;
	}
	let num = active(world, x, y - 1) && tile_type(world, x, y - 1) == kind;
	let flag = active(world, x, y + 1) && tile_type(world, x, y + 1) == kind;
	let num2 = i32::from(frame_x(world, x, y)) / 18;
	set_frame_y(world, x, y, 0);
	if num {
		if num2 < 1 || num2 > 7 {
			set_frame_x(world, x, y, (rng.next_range(1, 8) * 18) as i16);
		}
	} else if flag {
		if num2 < 7 || num2 > 12 {
			set_frame_x(world, x, y, (rng.next_range(7, 13) * 18) as i16);
		}
	} else if num2 != 0 {
		set_frame_x(world, x, y, 0);
	}
}

/// `WorldGen.PlaceUnderwaterPlant`.
fn place_underwater_plant(world: &mut World, rng: &mut UnifiedRandom, kind: u16, x: i32, y: i32) {
	if can_underwater_plant_grow_here(world, kind, x, y, false) {
		world.tiles.set_slope(x, y + 1, 0);
		world.tiles.set_half_brick(x, y + 1, false);
		set_active(world, x, y, true);
		set_type(world, x, y, kind);
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
		square_tile_frame(world, rng, x, y);
	}
}

/// `WorldGen.PlaceTile(x, y, 549)` for the seaweed tail.
fn place_tile_seaweed(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	// `PlaceTile` clears an inactive target before the type-549 arm.
	clear_tile(world, x, y);
	place_underwater_plant(world, rng, SEAWEED, x, y);
	if active(world, x, y) {
		square_tile_frame(world, rng, x, y);
	}
}

/// `WorldGen.GetWaterDepth`.
fn get_water_depth(world: &World, x: i32, y: i32) -> i32 {
	let max_y = world.tiles.height;
	let mut num = y;
	while !solid_tile(world, x, num) {
		num += 1;
		if num > max_y - 1 {
			return 0;
		}
	}
	num -= 1;
	let mut num2 = num;
	while liquid(world, x, num2) > 0 && !solid_tile(world, x, num2) {
		num2 -= 1;
	}
	num - num2
}

/// `WorldGen.CountGrowingPlantTiles`.
fn count_growing_plant_tiles(world: &World, x: i32, y: i32, range: i32, kind: u16) -> i32 {
	let mut num = 0;
	for i in x - range..=x + range {
		for j in y - range * 3..=y + range * 3 {
			if active(world, i, j) && tile_type(world, i, j) == kind {
				num += 1;
			}
		}
	}
	num
}

/// `WorldGen.PlaceBamboo`.
fn place_bamboo(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
	let max_y = world.tiles.height;
	let num = 2;
	let num2 = 5;
	let num3 = rng.next_range(1, 21);
	if wall(world, x, y) > 0 && f64::from(y) <= world.main_world_surface {
		return false;
	}
	if active(world, x, y) && tile_type(world, x, y) == 314 {
		return false;
	}
	let below_type = tile_type(world, x, y + 1);
	if active(world, x, y + 1) && (below_type == BAMBOO || below_type == 60) {
		let water_depth = get_water_depth(world, x, y);
		if water_depth < num || water_depth > num2 {
			return false;
		}
		let mut num4 = count_growing_plant_tiles(world, x, y, 5, BAMBOO);
		let mut i = 1;
		if below_type == BAMBOO {
			while !solid_tile(world, x, y + i) {
				i += 1;
			}
			if i + num4 / rng.next_range(1, 21) > num3 {
				return false;
			}
		} else {
			num4 += 25;
		}
		num4 += i * 2;
		if num4 > rng.next_range(40, 61) {
			return false;
		}
		set_active(world, x, y, true);
		set_type(world, x, y, BAMBOO);
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
		square_tile_frame(world, rng, x, y);
		return true;
	}
	false
}

/// `WorldGen.CheckBamboo`.
fn check_bamboo(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if tile(world, x, y + 1).is_none() {
		return;
	}
	let below = tile(world, x, y + 1).unwrap();
	if !below.active || (below.tile_type != 60 && below.tile_type != BAMBOO) {
		kill_tile(world, rng, x, y);
		square_tile_frame(world, rng, x, y);
		return;
	}
	if tile(world, x, y - 1).is_none() || tile(world, x, y).is_none() {
		return;
	}
	let above = tile(world, x, y - 1).unwrap();
	let num = above.active && above.tile_type == BAMBOO;
	let flag = below.active && below.tile_type == BAMBOO;
	let num2 = i32::from(frame_x(world, x, y)) / 18;
	set_frame_y(world, x, y, 0);
	if num {
		if flag {
			if num2 < 5 || num2 > 14 {
				set_frame_x(world, x, y, (rng.next_range(5, 15) * 18) as i16);
			}
		} else if num2 < 1 || num2 > 4 {
			set_frame_x(world, x, y, (rng.next_range(1, 5) * 18) as i16);
		}
	} else if flag {
		if num2 < 15 || num2 > 19 {
			set_frame_x(world, x, y, (rng.next_range(15, 20) * 18) as i16);
		}
	} else if num2 != 0 {
		set_frame_x(world, x, y, 0);
	}
}

/// `WorldGen.GrowCheckSeaweed`.
fn grow_check_seaweed(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let max_value = 1;
	if (20..=22).contains(&x) {
		eprintln!(
			"seaweed x={x} y={y} sx={:?} l1={} l2={} l3={} state={:?}",
			tile_type(world, x, y),
			liquid(world, x, y - 1),
			liquid(world, x, y - 2),
			liquid(world, x, y - 3),
			rng.state()
		);
	}
	if (tile_type(world, x, y) == SEAWEED && liquid(world, x, y) < 200)
		|| liquid(world, x, y - 1) < 200
	{
		if active(world, x, y) && tile_type(world, x, y) == SEAWEED && rng.next_below(2) == 0 {
			kill_tile(world, rng, x, y);
		}
	} else {
		if active(world, x, y - 1)
			|| active(world, x, y - 2)
			|| rng.next_below(max_value) != 0
			|| liquid(world, x, y - 2) != u8::MAX
			|| liquid(world, x, y - 3) != u8::MAX
		{
			return;
		}
		let num = 17;
		let num2 = 4;
		let num3 = 30;
		let mut num4 = 0;
		for i in x - num2..=x + num2 {
			for j in y..=y + num2 * 3 {
				if active(world, i, j) && tile_type(world, i, j) == SEAWEED {
					num4 += 1;
					if num4 > num3 {
						return;
					}
				}
			}
		}
		let max_y = world.tiles.height;
		let mut k = y;
		while !solid_tile(world, x, k) && k < max_y - 50 {
			k += 1;
		}
		if k - y < num - rng.next_below(20) {
			if (20..=22).contains(&x) {
				eprintln!("  place seaweed x={x} target_y={}", y - 1);
			}
			place_tile_seaweed(world, rng, x, y - 1);
		}
	}
}

/// `WorldGen.TileFrame` for the types this pass touches.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if x <= 5 || y <= 5 || x >= world.tiles.width - 5 || y >= world.tiles.height - 5 {
		return;
	}
	if !active(world, x, y) {
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_slope(x, y, 0);
		return;
	}
	if !is_frame_important(tile_type(world, x, y)) {
		return;
	}
	match tile_type(world, x, y) {
		LILYPAD => check_lily_pad(world, rng, x, y),
		CAT_TAIL => check_cat_tail(world, rng, x, y),
		SEAWEED => check_underwater_plant(world, rng, SEAWEED, x, y),
		BAMBOO => check_bamboo(world, rng, x, y),
		_ => {}
	}
}

/// `WorldGen.SquareTileFrame`.
fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	for ix in x - 1..=x + 1 {
		for iy in y - 1..=y + 1 {
			tile_frame(world, rng, ix, iy);
		}
	}
}

/// `GenPassNameID.LilypadsCattailsBambooAndSeaweed`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let num = world.main_world_surface as i32;
	eprintln!("surface={} start_state={:?}", world.main_world_surface, rng.state());
	for i in 20..max_x - 20 {
		if i <= 24 {
			eprintln!("col {i} start {:?}", rng.state());
		}
		for j in 1..num {
			if rng.next_below(5) == 0 && liquid(world, i, j) > 0 {
				if !active(world, i, j) {
					if rng.next_below(2) == 0 {
						place_lily_pad(world, rng, i, j);
					} else {
						let point = place_cat_tail(world, rng, i, j);
						if in_world(world, point.0, point.1, 0) {
							let num2 = rng.next_below(14);
							for _ in 0..num2 {
								grow_cat_tail(world, rng, point.0, point.1);
							}
							square_tile_frame(world, rng, point.0, point.1);
						}
					}
				}
				if (!active(world, i, j)
					|| tile_type(world, i, j) == 61
					|| tile_type(world, i, j) == 74)
					&& place_bamboo(world, rng, i, j)
				{
					let num3 = rng.next_range(10, 20);
					let mut l = 0;
					while l < num3 && place_bamboo(world, rng, i, j - l) {
						l += 1;
					}
				}
			}
		}
		let mut num4 = world.tiles.height - 200;
		while f64::from(num4) > world.main_world_surface {
			if active(world, i, num4) {
				if tile_type(world, i, num4) == 53 && rng.next_below(3) != 0 {
					grow_check_seaweed(world, rng, i, num4);
				} else if tile_type(world, i, num4) == SEAWEED {
					grow_check_seaweed(world, rng, i, num4);
				}
			}
			num4 -= 1;
		}
		if i <= 24 {
			eprintln!("col {i} end {:?}", rng.state());
		}
	}
}
