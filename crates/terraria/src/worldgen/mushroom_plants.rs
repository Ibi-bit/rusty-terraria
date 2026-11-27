//! Pass 87: `GlowingMushroomPlantsUndergroundAndJunglePlants`.
//!
//! Ports the callback plus the normal-seed `WorldGen.PlaceTile` paths for
//! mushroom plants (`71`) and jungle plants (`61`), `GrowTree`, `PlaceCatTail`,
//! `GrowCatTail`, `CheckCatTail`, `PlantCheck` and the `CheckSuper` geyser case
//! reached from `SquareTileFrame`.
//!
//! Normal generation: `Skyblock.denySomeGeneration` is off and the remix,
//! secret and anniversary worlds are off.

use super::{trees, World};
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const MUSHROOM_GRASS: u16 = 70;
const MUSHROOM_PLANT: u16 = 71;
const JUNGLE_GRASS: u16 = 60;
const JUNGLE_GRASS_ALT: u16 = 226;
const JUNGLE_PLANT: u16 = 61;
const JUNGLE_FLOWER: u16 = 69;
const CAT_TAIL: u16 = 519;
const GEYSER: u16 = 443;
const TILE_488: u16 = 488;

const CAT_TAIL_DISTANCE: i32 = 8;
const BEACH_DISTANCE: i32 = 380;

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

fn frame_x(world: &World, x: i32, y: i32) -> i16 {
	world.tiles.frame_x(x, y)
}

fn frame_y(world: &World, x: i32, y: i32) -> i16 {
	world.tiles.frame_y(x, y)
}

fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(slope(world, x, y), 1 | 2)
}

fn bottom_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(slope(world, x, y), 3 | 4)
}

fn solid(world: &World, tile_type: u16) -> bool {
	// The Piles pass clears `Main.tileSolid[229]` and BeeLarvaInBeehives does
	// not restore it until after this pass.
	tile_type != 229 && world.is_solid(tile_type)
}

fn solid_top(tile_type: u16) -> bool {
	tile_traits::SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}

fn is_cut(tile_type: u16) -> bool {
	crate::placement::is_cut(tile_type)
}

fn is_frame_important(tile_type: u16) -> bool {
	crate::placement::is_frame_important(tile_type)
}

/// `Tile.Clear(TileDataType.Tile | TileDataType.TilePaint | TileDataType.Slope)`.
fn clear_tile(world: &mut World, x: i32, y: i32) {
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.active = false;
		t.tile_type = 0;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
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

fn set_frame(world: &mut World, x: i32, y: i32, fx: i16, fy: i16) {
	world.tiles.set_frame(x, y, fx, fy);
}

fn set_slope(world: &mut World, x: i32, y: i32, value: u8) {
	world.tiles.set_slope(x, y, value);
}

fn set_half_brick(world: &mut World, x: i32, y: i32, value: bool) {
	world.tiles.set_half_brick(x, y, value);
}

fn set_in_active(world: &mut World, x: i32, y: i32, value: bool) {
	world.tiles.set_in_active(x, y, value);
}

/// `WorldGen.KillTile` for the non-solid plants this pass can destroy.
fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if !active(world, x, y) {
		return;
	}
	if let Some(t) = world.tiles.get_mut(x, y) {
		t.active = false;
		t.tile_type = 0;
	}
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	set_in_active(world, x, y, false);
	square_tile_frame(world, rng, x, y);
}

/// `WorldGen.AnchorValid` for `AnchorType.SolidTile | SolidWithTop | SolidSide`.
fn anchor_bottom(world: &World, x: i32, y: i32) -> bool {
	nactive(world, x, y) && solid(world, tile_type(world, x, y))
}

/// `WorldGen.AnchorValid` for `AnchorType.SolidBottom`.
fn anchor_top(world: &World, x: i32, y: i32) -> bool {
	if !nactive(world, x, y) {
		return false;
	}
	let kind = tile_type(world, x, y);
	let top = top_slope(world, x, y);
	let hb = half_brick(world, x, y);
	let platform = matches!(kind, 19 | 427 | 435 | 436 | 437 | 438 | 439);
	(solid(world, kind) && (!solid_top(kind) || (platform && (hb || top))) || top || hb)
		&& !bottom_slope(world, x, y)
}

/// `WorldGen.CheckSuper` for the 2x1 horizontal geyser (`443`).
fn check_super_geyser(world: &mut World, x: i32, y: i32) {
	let fx = frame_x(world, x, y);
	let style = i32::from(fx) / 36;
	let origin_x = x - (i32::from(fx) / 18) % 2;
	let origin_y = y - (i32::from(frame_y(world, x, y)) / 18) % 1;
	let mut invalid = false;
	for i in 0..2 {
		let tx = origin_x + i;
		let t = tile(world, tx, origin_y);
		let Some(t) = t else {
			return;
		};
		if !t.active
			|| t.tile_type != GEYSER
			|| i32::from(frame_x(world, tx, origin_y)) != style * 36 + i * 18
			|| frame_y(world, tx, origin_y) != 0
		{
			invalid = true;
		}
	}

	let mut bottom_valid = true;
	let mut top_valid = true;
	for i in 0..2 {
		if !anchor_bottom(world, origin_x + i, origin_y + 1) {
			bottom_valid = false;
		}
		if !anchor_top(world, origin_x + i, origin_y - 1) {
			top_valid = false;
		}
	}
	if !top_valid && !bottom_valid {
		invalid = true;
	}
	if invalid {
		return;
	}
	if bottom_valid {
		for i in 0..2 {
			set_frame(world, origin_x + i, origin_y, (i * 18 + style / 2 * 36) as i16, 0);
		}
	} else {
		for i in 0..2 {
			set_frame(
				world,
				origin_x + i,
				origin_y,
				(i * 18 + (style - 2) / 2 * 36 + 72) as i16,
				0,
			);
		}
	}
}

/// `WorldGen.PlantCheck_IsBadTypeMatch`.
fn plant_bad_type_match(down: i32, kind: i32) -> bool {
	if (kind != 3 || down == 2 || down == 477 || down == 78 || down == 380 || down == 579)
		&& (kind != 73 || down == 2 || down == 477 || down == 78 || down == 380 || down == 579)
		&& (kind != 24 || down == 23 || down == 661)
		&& (kind != 61 || down == 60 || down == 226)
		&& (kind != 74 || down == 60 || down == 226)
		&& (kind != 71 || down == 70)
		&& (kind != 110 || down == 109 || down == 492)
		&& (kind != 113 || down == 109 || down == 492)
		&& (kind != 201 || down == 199 || down == 662)
	{
		if kind == 637 {
			return down != 633;
		}
		return false;
	}
	true
}

/// `WorldGen.PlantCheck_TryGetNewType`.
fn plant_try_get_new_type(down: i32, kind: i32, frame_x: i16) -> (i32, i16, bool) {
	let mut kind = kind;
	let mut frame_x = frame_x;
	let mut is_mushroom_or_spore = false;
	if kind == 3 || kind == 61 || kind == 110 || kind == 24 {
		is_mushroom_or_spore = frame_x == 144;
	}
	if kind == 201 {
		is_mushroom_or_spore = frame_x == 270;
	}
	if (kind == 3 || kind == 73) && down != 2 && down != 477 && frame_x >= 162 {
		frame_x = 126;
	}
	if kind == 74 && down != 60 && down != 226 && frame_x >= 162 {
		frame_x = 126;
	}
	match down {
		23 | 661 => {
			kind = 24;
			if frame_x >= 162 {
				frame_x = 126;
			}
		}
		199 | 662 => kind = 201,
		2 | 477 => {
			kind = if kind == 113 { 73 } else { 3 };
		}
		109 | 492 => {
			kind = if kind == 73 { 113 } else { 110 };
		}
		60 | 226 => {
			kind = 61;
			while frame_x > 126 {
				frame_x -= 126;
			}
		}
		70 => {
			kind = 71;
			while frame_x > 72 {
				frame_x -= 72;
			}
		}
		_ => {}
	}
	(kind, frame_x, is_mushroom_or_spore)
}

/// `WorldGen.PlantCheck`.
fn plant_check(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let x = x.clamp(1, world.tiles.width - 2);
	let y = y.clamp(1, world.tiles.height - 2);
	let kind = tile_type(world, x, y);
	let mut down = -1i32;
	if y + 1 >= world.tiles.height {
		down = i32::from(kind);
	} else if nactive(world, x, y + 1) && !half_brick(world, x, y + 1) && slope(world, x, y + 1) == 0 {
		down = i32::from(tile_type(world, x, y + 1));
	}
	if kind == 703 {
		return;
	}
	if !plant_bad_type_match(down, i32::from(kind)) {
		return;
	}
	let old_frame = frame_x(world, x, y);
	let (new_kind, new_frame, is_mushroom) =
		plant_try_get_new_type(down, i32::from(kind), old_frame);
	if new_kind != i32::from(kind) {
		set_type(world, x, y, new_kind as u16);
		let mut new_frame = new_frame;
		if is_mushroom {
			new_frame = 144;
			if new_kind == 201 {
				new_frame = 270;
			}
		}
		set_frame(world, x, y, new_frame, frame_y(world, x, y));
	} else {
		kill_tile(world, rng, x, y);
	}
}

/// `WorldGen.CheckCatTail`.
fn check_cat_tail(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
	let max_y = world.tiles.height;
	let mut num;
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
	num = num2 - 1;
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
			set_frame(world, x, num, 90, frame_y(world, x, num));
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
				set_frame(world, x, k, frame_x(world, x, k), num5);
			}
		}
	}
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	nactive(world, x, y)
		&& solid(world, tile_type(world, x, y))
		&& slope(world, x, y) == 0
		&& !half_brick(world, x, y)
}

/// `WorldGen.CheckPot`.
fn check_pot(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let mut num = i32::from(frame_x(world, i, j)) / 18;
	while num > 1 {
		num -= 2;
	}
	num *= -1;
	num += i;
	let mut num3 = i32::from(frame_y(world, i, j)) / 18;
	let mut num4 = 0;
	while num3 > 1 {
		num3 -= 2;
		num4 += 1;
	}
	let num2 = j - num3;
	let mut flag = false;
	for k in num..num + 2 {
		for l in num2..num2 + 2 {
			let mut num5 = i32::from(frame_x(world, k, l)) / 18;
			while num5 > 1 {
				num5 -= 2;
			}
			if !active(world, k, l)
				|| tile_type(world, k, l) != 28
				|| num5 != k - num
				|| i32::from(frame_y(world, k, l)) != (l - num2) * 18 + num4 * 36
			{
				flag = true;
			}
		}
		if !solid_tile2(world, k, num2 + 2) {
			flag = true;
		}
	}
	if !flag {
		return;
	}
	for m in num..num + 2 {
		for n in num2..num2 + 2 {
			if tile_type(world, m, n) == 28 && active(world, m, n) {
				kill_tile(world, rng, m, n);
			}
		}
	}
}

/// `WorldGen.TileFrame` for the types this pass can meet.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if x <= 5
		|| y <= 5
		|| x >= world.tiles.width - 5
		|| y >= world.tiles.height - 5
	{
		return;
	}
	if !active(world, x, y) {
		set_half_brick(world, x, y, false);
		set_slope(world, x, y, 0);
		return;
	}
	if !is_frame_important(tile_type(world, x, y)) {
		return;
	}
	match tile_type(world, x, y) {
		CAT_TAIL => check_cat_tail(world, rng, x, y),
		GEYSER => check_super_geyser(world, x, y),
		28 => check_pot(world, rng, x, y),
		61 | 71 => plant_check(world, rng, x, y),
		_ => {
			// PlantCheck also covers 3, 24, 73, 74, 110, 113, 201 and 637,
			// but this pass only creates 61/71 in that family.
			if matches!(tile_type(world, x, y), 3 | 24 | 73 | 74 | 110 | 113 | 201 | 637) {
				plant_check(world, rng, x, y);
			}
		}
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

/// `WorldGen.PlaceCatTail`.
fn place_cat_tail(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) -> (i32, i32) {
	let mut num = j;
	if x < 50
		|| x > world.tiles.width - 50
		|| num < 50
		|| num > world.tiles.height - 50
	{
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
	if kind != 0
		&& kind != 80
		&& kind != 81
		&& kind != 69
		&& (kind < 63 || kind > 68)
	{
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
		&& l < world.tiles.height - 50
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
			if x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE {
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
			set_slope(world, x, l, 0);
		}
	} else if half_brick(world, x, l) {
		return (-1, -1);
	}
	num = l - 1;
	set_active(world, x, num, true);
	set_type(world, x, num, CAT_TAIL);
	set_frame(world, x, num, 0, num5);
	set_half_brick(world, x, num, false);
	set_slope(world, x, num, 0);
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
		set_frame(world, x, num, 18, frame_y(world, x, num));
		square_tile_frame(world, rng, x, num);
	} else if frame_x(world, x, num) == 18 {
		let fy = frame_y(world, x, num);
		set_frame(
			world,
			x,
			num,
			(18 * rng.next_range(2, 5)) as i16,
			fy,
		);
		set_active(world, x, num - 1, true);
		set_type(world, x, num - 1, CAT_TAIL);
		set_frame(world, x, num - 1, 90, fy);
		set_half_brick(world, x, num - 1, false);
		set_slope(world, x, num - 1, 0);
		square_tile_frame(world, rng, x, num);
	} else if frame_x(world, x, num) == 90 {
		if liquid(world, x, num - 1) == 0 {
			if !active(world, x, num - 2)
				&& (liquid(world, x, num) > 0
					|| liquid(world, x, num + 1) > 0
					|| liquid(world, x, num + 2) > 0)
				&& rng.next_below(3) == 0
			{
				set_frame(world, x, num, 108, frame_y(world, x, num));
				let fy = frame_y(world, x, num);
				set_active(world, x, num - 1, true);
				set_type(world, x, num - 1, CAT_TAIL);
				set_frame(world, x, num - 1, 90, fy);
				set_half_brick(world, x, num - 1, false);
				set_slope(world, x, num - 1, 0);
				square_tile_frame(world, rng, x, num);
			} else {
				let num2 = rng.next_below(3);
				let fy = frame_y(world, x, num);
				set_frame(world, x, num, (126 + num2 * 18) as i16, fy);
				set_active(world, x, num - 1, true);
				set_type(world, x, num - 1, CAT_TAIL);
				set_frame(world, x, num - 1, (180 + num2 * 18) as i16, fy);
				set_half_brick(world, x, num - 1, false);
				set_slope(world, x, num - 1, 0);
				square_tile_frame(world, rng, x, num);
			}
		} else {
			let fy = frame_y(world, x, num);
			set_frame(world, x, num, 108, fy);
			set_active(world, x, num - 1, true);
			set_type(world, x, num - 1, CAT_TAIL);
			set_frame(world, x, num - 1, 90, fy);
			set_half_brick(world, x, num - 1, false);
			set_slope(world, x, num - 1, 0);
			square_tile_frame(world, rng, x, num);
		}
	}
	square_tile_frame(world, rng, x, num - 1);
}

/// `WorldGen.TooManyJunglePlantsNearby` with `maxCount = 2`.
fn too_many_jungle_plants(world: &World, i: i32, j: i32) -> bool {
	let x0 = (i - 9).clamp(10, world.tiles.width - 1 - 10);
	let x1 = (i + 9).clamp(10, world.tiles.width - 1 - 10);
	let y0 = (j - 5).clamp(10, world.tiles.height - 1 - 10);
	let y1 = (j + 5).clamp(10, world.tiles.height - 1 - 10);
	let mut count = 0;
	for x in x0..=x1 {
		for y in y0..=y1 {
			if active(world, x, y) && matches!(tile_type(world, x, y), 61 | 74) {
				count += 1;
				if count > 2 {
					return true;
				}
			}
		}
	}
	false
}

/// The `WorldGen.PlaceTile` tail shared by both plant types.
fn finish_place_tile(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
	if active(world, i, j) {
		square_tile_frame(world, rng, i, j);
		true
	} else {
		false
	}
}

/// `WorldGen.PlaceTile(i, j, 61, mute: true)`.
fn place_tile_jungle_plant(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
	if !world.tiles.in_world(i, j, 0) {
		return false;
	}
	if active(world, i, j) && tile_type(world, i, j) == TILE_488 {
		return false;
	}
	if !active(world, i, j) {
		clear_tile(world, i, j);
	}
	if j + 1 < world.tiles.height
		&& active(world, i, j + 1)
		&& slope(world, i, j + 1) == 0
		&& !half_brick(world, i, j + 1)
		&& matches!(tile_type(world, i, j + 1), JUNGLE_GRASS | JUNGLE_GRASS_ALT)
	{
		let flag = tile_type(world, i, j + 1) == JUNGLE_GRASS_ALT;
		let mut flag2 = f64::from(j) > world.main_rock_layer;
		if flag {
			flag2 = false;
		}
		if rng.next_below(16) == 0 && f64::from(j) > world.main_world_surface && !flag {
			set_active(world, i, j, true);
			set_type(world, i, j, JUNGLE_FLOWER);
			square_tile_frame(world, rng, i, j);
		} else if rng.next_below(60) == 0 && flag2 {
			set_active(world, i, j, true);
			set_type(world, i, j, JUNGLE_PLANT);
			set_frame(world, i, j, 144, frame_y(world, i, j));
		} else if rng.next_below(230) == 0 && flag2 {
			set_active(world, i, j, true);
			set_type(world, i, j, JUNGLE_PLANT);
			set_frame(world, i, j, 162, frame_y(world, i, j));
		} else if rng.next_below(15) == 0 && !flag {
			set_active(world, i, j, true);
			set_type(world, i, j, JUNGLE_PLANT);
			let num = if rng.next_below(3) != 0 {
				rng.next_below(2) * 18 + 108
			} else {
				rng.next_below(13) * 18 + 180
			};
			set_frame(world, i, j, num as i16, frame_y(world, i, j));
		} else {
			set_active(world, i, j, true);
			set_type(world, i, j, JUNGLE_PLANT);
			let num = rng.next_below(6) * 18;
			set_frame(world, i, j, num as i16, frame_y(world, i, j));
		}
	}
	finish_place_tile(world, rng, i, j)
}

/// `WorldGen.PlaceTile(i, j, 71, mute: true)`.
fn place_tile_mushroom_plant(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
	if !world.tiles.in_world(i, j, 0) {
		return false;
	}
	if active(world, i, j) && tile_type(world, i, j) == TILE_488 {
		return false;
	}
	if !active(world, i, j) {
		clear_tile(world, i, j);
	}
	if j + 1 < world.tiles.height
		&& active(world, i, j + 1)
		&& slope(world, i, j + 1) == 0
		&& !half_brick(world, i, j + 1)
		&& tile_type(world, i, j + 1) == MUSHROOM_GRASS
	{
		let mut point = (-1, -1);
		if f64::from(j) > world.main_world_surface {
			point = place_cat_tail(world, rng, i, j);
		}
		if point.0 >= 0
			&& point.0 < world.tiles.width
			&& point.1 >= 0
			&& point.1 < world.tiles.height
		{
			let num4 = rng.next_below(14);
			for _ in 0..num4 {
				grow_cat_tail(world, rng, point.0, point.1);
			}
			square_tile_frame(world, rng, point.0, point.1);
		} else {
			set_active(world, i, j, true);
			set_type(world, i, j, MUSHROOM_PLANT);
			let num = rng.next_below(5) * 18;
			set_frame(world, i, j, num as i16, frame_y(world, i, j));
		}
	}
	finish_place_tile(world, rng, i, j)
}

/// `GenPassNameID.GlowingMushroomPlantsUndergroundAndJunglePlants`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	for i in 5..max_x - 5 {
		for j in 5..max_y - 5 {
			if !active(world, i, j) {
				continue;
			}
			if f64::from(j) >= world.main_world_surface
				&& tile_type(world, i, j) == MUSHROOM_GRASS
				&& !active(world, i, j - 1)
			{
				let _ = trees::grow_tree(world, rng, i, j);
				if !active(world, i, j - 1) {
					let _ = trees::grow_tree(world, rng, i, j);
					if !active(world, i, j - 1) {
						let _ = trees::grow_tree(world, rng, i, j);
						if !active(world, i, j - 1) {
							let _ = place_tile_mushroom_plant(world, rng, i, j - 1);
						}
					}
				}
			}
			if !active(world, i, j - 1) {
				if tile_type(world, i, j) == JUNGLE_GRASS {
					let _ = place_tile_jungle_plant(world, rng, i, j - 1);
				} else if tile_type(world, i, j) == JUNGLE_GRASS_ALT
					&& rng.next_below(5) == 0
					&& !too_many_jungle_plants(world, i, j - 1)
				{
					let _ = place_tile_jungle_plant(world, rng, i, j - 1);
				}
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn cat_tail_grows_up_a_water_column() {
		let mut world = World::new(120, 200, 1);
		for y in 75..81 {
			world.tiles.get_mut(60, y).unwrap().liquid = 255;
		}
		let mut t = *world.tiles.get(60, 81).unwrap();
		t.active = true;
		t.tile_type = MUSHROOM_GRASS;
		*world.tiles.get_mut(60, 81).unwrap() = t;
		let mut rng = UnifiedRandom::new(1);
		let point = place_cat_tail(&mut world, &mut rng, 60, 80);
		assert_eq!(point, (60, 80));
		assert_eq!(tile_type(&world, 60, 80), CAT_TAIL);
		assert_eq!(frame_y(&world, 60, 80), 90);
	}

	#[test]
	fn too_many_jungle_plants_uses_the_clamped_window() {
		let mut world = World::new(100, 100, 1);
		for x in 40..43 {
			let mut t = *world.tiles.get(x, 50).unwrap();
			t.active = true;
			t.tile_type = JUNGLE_PLANT;
			*world.tiles.get_mut(x, 50).unwrap() = t;
		}
		assert!(too_many_jungle_plants(&world, 41, 50));
	}
}
