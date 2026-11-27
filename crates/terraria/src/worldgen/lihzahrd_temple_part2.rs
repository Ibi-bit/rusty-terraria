//! Pass 67: `LihzahrdTemplePart2`.
//!
//! Ports the normal-seed branch of the inline `GenPassNameID.LihzahrdTemplePart2`
//! callback, `WorldGen.templePart2`, `WorldGen.mayanTrap`, and the style-16
//! `AddBuriedChest`/`PlaceChest` path. `GenVars.tLeft`/`tRight`/`tTop`/`tBottom`/
//! `tRooms` come from the already-ported `LihzahrdTemple` pass.

use super::World;
use crate::ids::tile;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{self, SOLID_TOP};

/// `TileID.Sets.BasicChest` for the chest types this world can contain.
fn is_chest(tile_type: u16) -> bool {
	matches!(tile_type, 21 | 467)
}

fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `Main.tileSolid` with the pass-local overrides on 162, 226 and 232.
fn is_solid(tile_type: u16, solid_232: bool) -> bool {
	match tile_type {
		162 => false,
		226 => true,
		232 => solid_232,
		_ => tile_traits::is_solid(tile_type),
	}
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

fn liquid(world: &World, x: i32, y: i32) -> (u8, u8) {
	world
		.tiles
		.get(x, y)
		.map_or((0, 0), |tile| (tile.liquid, tile.liquid_type))
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && !world.tiles.in_active(x, y))
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32, solid_232: bool) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	tile.active
		&& is_solid(tile.tile_type, solid_232)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32, solid_232: bool) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	let platform = tile.tile_type == tile::PLATFORMS;
	tile.active
		&& is_solid(tile.tile_type, solid_232)
		&& ((platform
			&& (world.tiles.half_brick(x, y) || matches!(world.tiles.slope(x, y), 1 | 2)))
			|| world.tiles.slope(x, y) == 0)
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidOrSlopedTile` with `includePlatforms: false`.
fn solid_or_sloped_tile(world: &World, x: i32, y: i32, solid_232: bool) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	tile.active
		&& is_solid(tile.tile_type, solid_232)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, x: i32, y: i32, solid_232: bool) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return true;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	let platform = tile.tile_type == tile::PLATFORMS;
	tile.active
		&& (is_solid(tile.tile_type, solid_232)
			|| SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false))
		&& (!matches!(world.tiles.slope(x, y), 1 | 2) || platform)
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.CanGeneratePressurePlateAt`.
fn can_generate_pressure_plate_at(world: &World, x: i32, y: i32, solid_232: bool) -> bool {
	if !world.tiles.in_world(x, y, 3) {
		return false;
	}
	if !solid_tile_allow_bottom_slope(world, x, y + 1, solid_232) {
		return false;
	}
	let below = tile_type(world, x, y + 1);
	if is_boulder(below) || wall(world, x, y + 1) == 350 {
		return false;
	}
	true
}

/// `WorldGen.CanPoundTile` for the temple support tiles.
fn can_pound_tile(world: &World, x: i32, y: i32) -> bool {
	match tile_type(world, x, y) {
		10 | 48 | 137 | 232 | 380 | 387 | 388 | 476 | 484 => return false,
		t if is_boulder(t) => return false,
		190 | 30 => return false,
		_ => {}
	}
	if active(world, x, y - 1)
		&& matches!(
			tile_type(world, x, y - 1),
			21 | 26 | 77 | 88 | 235 | 237 | 441 | 467 | 468 | 470 | 475 | 488 | 597
		) {
		return false;
	}
	true
}

/// `WorldGen.SlopeTile` with the default slope 0.
fn slope_tile(world: &mut World, x: i32, y: i32) {
	if can_pound_tile(world, x, y) {
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_slope(x, y, 0);
	}
}

/// `WorldGen.KillTile` for the single temple-brick tile `mayanTrap` removes.
fn kill_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		if !tile.active {
			return;
		}
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_in_active(x, y, false);
}

fn clear_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

fn set_active(world: &mut World, x: i32, y: i32, tile_type_: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = tile_type_;
	}
}

/// The subset of `WorldGen.PlaceTile` reached by `templePart2`.
fn place_tile(
	world: &mut World,
	x: i32,
	y: i32,
	tile_type_: u16,
	style: i32,
	forced: bool,
	solid_232: bool,
) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}
	if tile_type_ >= tile_traits::TILE_COUNT as u16 {
		return false;
	}
	let current = *world.tiles.get(x, y).expect("place tile");
	if current.active && current.tile_type == 488 {
		return false;
	}
	if !forced && current.active && is_solid(tile_type_, solid_232) {
		return false;
	}
	if !current.active {
		clear_tile(world, x, y);
	}

	match tile_type_ {
		135 => {
			if world.tiles.in_world(x, y, 2)
				&& solid_tile2(world, x, y + 1, solid_232)
				&& !active(world, x, y)
			{
				set_active(world, x, y, 135);
				world.tiles.set_frame(x, y, 0, (style * 18) as i16);
			}
		}
		137 => {
			set_active(world, x, y, 137);
			world
				.tiles
				.set_frame(x, y, world.tiles.frame_x(x, y), (style * 18) as i16);
		}
		105 => {
			let num3 = 3;
			let mut num = style * 36;
			let mut num2 = 0;
			if style >= 55 {
				let num4 = style / 55;
				num -= 1980 * num4;
				num2 += 54 * num4;
			}
			let mut flag = true;
			for i in y - num3 + 1..y + 1 {
				if active(world, x, i) || active(world, x + 1, i) {
					flag = false;
				}
			}
			if flag
				&& solid_tile2(world, x, y + 1, solid_232)
				&& solid_tile2(world, x + 1, y + 1, solid_232)
			{
				for j in 0..num3 {
					set_active(world, x, y - num3 + 1 + j, 105);
					world
						.tiles
						.set_frame(x, y - num3 + 1 + j, num as i16, (num2 + j * 18) as i16);
					set_active(world, x + 1, y - num3 + 1 + j, 105);
					world.tiles.set_frame(
						x + 1,
						y - num3 + 1 + j,
						(num + 18) as i16,
						(num2 + j * 18) as i16,
					);
				}
			}
		}
		18 => {
			if solid_tile2(world, x, y + 1, solid_232)
				&& solid_tile2(world, x + 1, y + 1, solid_232)
				&& !active(world, x, y)
				&& !active(world, x + 1, y)
			{
				let frame_x = 36 * style;
				set_active(world, x, y, 18);
				world.tiles.set_frame(x, y, frame_x as i16, 0);
				set_active(world, x + 1, y, 18);
				world.tiles.set_frame(x + 1, y, (frame_x + 18) as i16, 0);
			}
		}
		14 => {
			if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
				return false;
			}
			let mut flag2 = true;
			for i in x - 1..x + 2 {
				for j in y - 1..y + 1 {
					if active(world, i, j) {
						flag2 = false;
					}
				}
				if !solid_tile2(world, i, y + 1, solid_232) {
					flag2 = false;
				}
			}
			if flag2 {
				let num2 = (54 * style) as i16;
				for i in x - 1..x + 2 {
					for j in y - 1..y + 1 {
						set_active(world, i, j, 14);
						world.tiles.set_frame(
							i,
							j,
							num2 + ((i - (x - 1)) * 18) as i16,
							((j - (y - 1)) * 18) as i16,
						);
					}
				}
			}
		}
		15 => {
			if solid_tile2(world, x, y + 1, solid_232) && !active(world, x, y - 1) {
				let num = (style * 40) as i16;
				set_active(world, x, y - 1, 15);
				world.tiles.set_frame(x, y - 1, 0, num);
				set_active(world, x, y, 15);
				world.tiles.set_frame(x, y, 0, num + 18);
			}
		}
		240 => {
			let mut style = style;
			let num = x - 1;
			let num2 = y - 1;
			let mut flag = true;
			for i in num..num + 3 {
				for j in num2..num2 + 3 {
					if active(world, i, j) || wall(world, i, j) == 0 {
						flag = false;
						break;
					}
				}
			}
			if flag {
				let mut num3 = 0;
				while style > 35 {
					num3 += 1;
					style -= 36;
				}
				let num4 = style * 54;
				let num5 = num3 * 54;
				for k in num..num + 3 {
					for l in num2..num2 + 3 {
						set_active(world, k, l, 240);
						world.tiles.set_frame(
							k,
							l,
							(num4 + 18 * (k - num)) as i16,
							(num5 + 18 * (l - num2)) as i16,
						);
					}
				}
			}
		}
		_ => {
			set_active(world, x, y, tile_type_);
		}
	}
	active(world, x, y) && tile_type(world, x, y) == tile_type_
}

/// `WorldGen.mayanTrap`.
fn mayan_trap(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x2: i32,
	y2: i32,
	solid_232: bool,
) -> bool {
	let num = world.tiles.height - 300;
	let mut num2 = 1;
	if rng.next_below(3) == 0 {
		num2 = 0;
	}
	let mut num3 = y2;
	while !solid_or_sloped_tile(world, x2, num3, solid_232) {
		num3 += 1;
		if num3 >= num {
			return false;
		}
	}
	if matches!(tile_type(world, x2, num3), 232 | 10) {
		return false;
	}
	num3 -= 1;
	let (liq, ltype) = liquid(world, x2, num3);
	if liq > 0 && ltype == 1 {
		return false;
	}
	if nactive(world, x2, num3)
		|| nactive(world, x2 - 1, num3)
		|| nactive(world, x2 + 1, num3)
		|| nactive(world, x2, num3 - 1)
		|| nactive(world, x2 - 1, num3 - 1)
		|| nactive(world, x2 + 1, num3 - 1)
		|| nactive(world, x2, num3 - 2)
		|| nactive(world, x2 - 1, num3 - 2)
		|| nactive(world, x2 + 1, num3 - 2)
	{
		return false;
	}
	if matches!(tile_type(world, x2, num3 + 1), 10 | 48 | 232) {
		return false;
	}
	match num2 {
		0 => {
			let mut num11 = x2;
			let mut num12 = num3 - rng.next_below(3);
			while world.tiles.in_world(num11, num12, 5)
				&& !solid_or_sloped_tile(world, num11, num12, solid_232)
			{
				num11 -= 1;
			}
			let num13 = num11;
			num11 = x2;
			while world.tiles.in_world(num11, num12, 5)
				&& !solid_or_sloped_tile(world, num11, num12, solid_232)
			{
				num11 += 1;
			}
			let num14 = num11;
			let num15 = x2 - num13;
			let num16 = num14 - x2;
			let mut flag = num15 > 5 && num15 < 50;
			let mut flag2 = num16 > 5 && num16 < 50;
			if flag && !solid_or_sloped_tile(world, num13, num12 + 1, solid_232) {
				flag = false;
			}
			if flag2 && !solid_or_sloped_tile(world, num14, num12 + 1, solid_232) {
				flag2 = false;
			}
			if flag
				&& (matches!(tile_type(world, num13, num12), 10 | 48)
					|| matches!(tile_type(world, num13, num12 + 1), 10 | 48))
			{
				flag = false;
			}
			if flag2
				&& (matches!(tile_type(world, num14, num12), 10 | 48)
					|| matches!(tile_type(world, num14, num12 + 1), 10 | 48))
			{
				flag2 = false;
			}
			let num18;
			if flag && flag2 {
				num11 = num13;
				num18 = if rng.next_below(2) == 0 {
					num11 = num14;
					-1
				} else {
					1
				};
			} else if flag2 {
				num11 = num14;
				num18 = -1;
			} else {
				if !flag {
					return false;
				}
				num11 = num13;
				num18 = 1;
			}
			if wall(world, num11, num12) != 87 {
				return false;
			}
			if matches!(
				tile_type(world, num11, num12),
				190 | 135 | 137 | 232 | 237 | 10
			) {
				return false;
			}
			if !solid_tile_allow_bottom_slope(world, x2, num3 + 1, solid_232) {
				slope_tile(world, x2, num3 + 1);
			}
			if !can_generate_pressure_plate_at(world, x2, num3, solid_232) {
				return false;
			}
			place_tile(world, x2, num3, 135, 6, true, solid_232);
			kill_tile(world, num11, num12);
			let _num19 = rng.next_below(3);
			let num20 = (num11 - x2).abs();
			let mut style2 = 1;
			if num20 < 10 && rng.next_below(3) != 0 {
				style2 = 2;
			}
			place_tile(world, num11, num12, 137, style2, true, solid_232);
			if num18 == 1 {
				world.tiles.set_frame(
					num11,
					num12,
					world.tiles.frame_x(num11, num12) + 18,
					world.tiles.frame_y(num11, num12),
				);
			}
			let mut num21 = rng.next_below(5);
			let mut num22 = num12;
			while num21 > 0 {
				num21 -= 1;
				num22 -= 1;
				if !solid_tile(world, num11, num22, solid_232)
					|| !solid_tile(world, num11 - num18, num22, solid_232)
					|| solid_or_sloped_tile(world, num11 + num18, num22, solid_232)
				{
					break;
				}
				place_tile(world, num11, num22, 137, style2, true, solid_232);
				if num18 == 1 {
					world.tiles.set_frame(
						num11,
						num22,
						world.tiles.frame_x(num11, num22) + 18,
						world.tiles.frame_y(num11, num22),
					);
				}
			}
			true
		}
		1 => {
			let mut num4 = x2;
			let mut num5 = num3;
			while !solid_or_sloped_tile(world, num4, num5, solid_232) {
				num5 -= 1;
				if f64::from(num5) < world.main_world_surface {
					return false;
				}
			}
			let num6 = (num5 - num3).abs();
			if num6 < 3 {
				return false;
			}
			let _num7 = rng.next_below(3);
			let mut style = 3;
			if num6 < 16 && rng.next_below(3) != 0 {
				style = 4;
			}
			if matches!(tile_type(world, num4, num5), 135 | 137 | 232 | 237 | 10) {
				return false;
			}
			if wall(world, num4, num5) != 87 {
				return false;
			}
			if !solid_tile_allow_bottom_slope(world, x2, num3 + 1, solid_232) {
				slope_tile(world, x2, num3 + 1);
			}
			if !can_generate_pressure_plate_at(world, x2, num3, solid_232) {
				return false;
			}
			place_tile(world, x2, num3, 135, 6, true, solid_232);
			place_tile(world, num4, num5, 137, style, true, solid_232);
			for i in 0..2 {
				let mut num8 = rng.next_range(1, 5);
				let mut num9 = num4;
				let num10 = if i == 1 { 1 } else { -1 };
				while num8 > 0 {
					num8 -= 1;
					num9 += num10;
					if !solid_tile(world, num9, num5 - 1, solid_232)
						|| solid_or_sloped_tile(world, num9, num5 + 1, solid_232)
					{
						break;
					}
					place_tile(world, num9, num5, 137, style, true, solid_232);
				}
			}
			true
		}
		_ => false,
	}
}

/// `Chest.NearOtherChests`.
fn near_other_chests(world: &World, x: i32, y: i32) -> bool {
	for i in x - 25..x + 25 {
		for j in y - 8..y + 8 {
			if active(world, i, j) && is_chest(tile_type(world, i, j)) {
				return true;
			}
		}
	}
	false
}

/// `WorldGen.AddBuriedChest(i, j, 1293, notNearOtherChests: true,
/// chestStyle: 16, trySlope: false)`.
fn add_buried_chest(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	solid_232: bool,
) -> bool {
	let max_y = world.tiles.height;
	let mut k = j;
	while k < max_y - 10 {
		if world
			.tiles
			.get(i, k)
			.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
		{
			return false;
		}
		if active(world, i, k) && tile_type(world, i, k) == 231 {
			return false;
		}
		for n in i - 2..=i + 2 {
			for num6 in k - 2..=k + 2 {
				if world.tiles.in_world(n, num6, 100)
					&& active(world, n, num6)
					&& (is_boulder(tile_type(world, n, num6))
						|| matches!(tile_type(world, n, num6), 26 | 237))
				{
					return false;
				}
			}
		}
		if !solid_tile(world, i, k, solid_232) {
			k += 1;
			continue;
		}

		let num7 = k;
		let x = i - 1;
		let y = num7 - 1;
		if near_other_chests(world, x - 1, y - 1)
			|| !super::water_chests::place_chest(world, x, y, 16)
		{
			return false;
		}

		// Style 16: the main item, the third-branch unconditional extras,
		// then the common flag13 extras and the voice-change roll.
		if rng.next_below(5) == 0 {
			let _ = rng.next_below(3);
		}
		if rng.next_below(3) == 0 {
			// 167
		}
		if rng.next_below(4) == 0 {
			let _ = rng.next_range(26, 51);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(8);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(26);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(3);
		}
		if rng.next_below(3) > 0 {
			let _ = rng.next_below(6);
			let _ = rng.next_range(1, 3);
		}
		if rng.next_below(3) > 1 {
			let _ = rng.next_below(6);
			let _ = rng.next_range(1, 3);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_range(2, 5);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_range(15, 31);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_range(1, 3);
		}

		if rng.next_below(5) == 0 {
			let _ = 2767;
		} else {
			let _ = 2766;
			let _ = rng.next_range(3, 8);
		}
		if rng.next_below(12) == 0 {
			let _ = rng.next_below(14);
		}
		return true;
	}
	false
}

/// The `GenPassNameID.LihzahrdTemplePart2` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let t_left = world.gen.t_left;
	let t_right = world.gen.t_right;
	let t_top = world.gen.t_top;
	let t_bottom = world.gen.t_bottom;
	let t_rooms = world.gen.t_rooms;

	let mut num = f64::from(t_rooms) * 1.9;
	num *= 1.0 + f64::from(rng.next_range(-15, 16)) * 0.01;
	let mut num2 = 0;
	while num > 0.0 {
		let num3 = rng.next_range(t_left, t_right);
		let num4 = rng.next_range(t_top, t_bottom);
		if wall(world, num3, num4) == 87 && !active(world, num3, num4) {
			if mayan_trap(world, rng, num3, num4, true) {
				num -= 1.0;
				num2 = 0;
			} else {
				num2 += 1;
			}
		} else {
			num2 += 1;
		}
		if num2 > 100 {
			num2 = 0;
			num -= 1.0;
		}
	}

	let mut num5 = f64::from(t_rooms) * 0.35;
	num5 *= 1.0 + f64::from(rng.next_range(-15, 16)) * 0.01;
	num2 = 0;
	while num5 > 0.0 {
		let num6 = rng.next_range(t_left, t_right);
		let num7 = rng.next_range(t_top, t_bottom);
		if wall(world, num6, num7) == 87
			&& !active(world, num6, num7)
			&& add_buried_chest(world, rng, num6, num7, false)
		{
			num5 -= 1.0;
			num2 = 0;
		}
		num2 += 1;
		if num2 > 10000 {
			break;
		}
	}

	let mut num8 = f64::from(t_rooms) * 1.25;
	num8 *= 1.0 + f64::from(rng.next_range(-25, 36)) * 0.01;
	num2 = 0;
	while num8 > 0.0 {
		num2 += 1;
		let num9 = rng.next_range(t_left, t_right);
		let num10 = rng.next_range(t_top, t_bottom);
		if wall(world, num9, num10) == 87 && !active(world, num9, num10) {
			let num11 = num9;
			let mut num12 = num10;
			while !active(world, num11, num12) {
				num12 += 1;
				if num12 > t_bottom {
					break;
				}
			}
			num12 -= 1;
			if num12 <= t_bottom {
				let style = rng.next_range(43, 46);
				place_tile(world, num11, num12, 105, style, false, false);
				if tile_type(world, num11, num12) == 105 {
					num8 -= 1.0;
				}
			}
		}
		if num2 > 10000 {
			break;
		}
	}

	let mut num13 = f64::from(t_rooms) * 1.35;
	num13 *= 1.0 + f64::from(rng.next_range(-15, 26)) * 0.01;
	num2 = 0;
	while num13 > 0.0 {
		num2 += 1;
		let num14 = rng.next_range(t_left, t_right);
		let num15 = rng.next_range(t_top, t_bottom);
		if wall(world, num14, num15) == 87 && !active(world, num14, num15) {
			let num16 = num14;
			let mut num17 = num15;
			while !active(world, num16, num17) {
				num17 += 1;
				if num17 > t_bottom {
					break;
				}
			}
			num17 -= 1;
			if num17 <= t_bottom {
				match rng.next_below(3) {
					0 => {
						place_tile(world, num16, num17, 18, 10, false, false);
						if tile_type(world, num16, num17) == 18 {
							num13 -= 1.0;
						}
					}
					1 => {
						place_tile(world, num16, num17, 14, 9, false, false);
						if tile_type(world, num16, num17) == 14 {
							num13 -= 1.0;
						}
					}
					_ => {
						place_tile(world, num16, num17, 15, 12, false, false);
						if tile_type(world, num16, num17) == 15 {
							num13 -= 1.0;
						}
					}
				}
			}
		}
		if num2 > 10000 {
			break;
		}
	}

	let mut num18 = 1;
	if world.tiles.width > 4200 {
		num18 += 1;
	}
	if world.tiles.width > 6400 {
		num18 += rng.next_below(2);
	}
	num2 = 0;
	while num18 > 0 {
		num2 += 1;
		let num19 = rng.next_range(t_left, t_right);
		let num20 = rng.next_range(t_top, t_bottom);
		if wall(world, num19, num20) == 87 && !active(world, num19, num20) {
			let mut flag = false;
			'outer: for i in -70..=70 {
				for j in -70..=70 {
					let num21 = i + num19;
					let num22 = j + num20;
					if !world.tiles.in_world(num21, num22, 5) {
						continue;
					}
					if active(world, num21, num22) {
						if tile_type(world, num21, num22) == 240 {
							flag = true;
							break 'outer;
						}
						if (-4..=4).contains(&i)
							&& (-4..=4).contains(&j)
							&& tile_type(world, num21, num22) == 226
						{
							flag = true;
							break 'outer;
						}
					}
				}
			}
			if flag {
				continue;
			}
			if place_tile(world, num19, num20, 240, 88, false, false) {
				num18 -= 1;
			}
		}
		if num2 > 10000 {
			break;
		}
	}
}
