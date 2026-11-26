//! Pass 23: `FloatingIslands` (the 24th pass).
//!
//! Ports the inline `GenPassNameID.FloatingIslands` callback plus `CloudIsland`,
//! `CloudLake` and `WillWaterPlacedHereStayPut`. Only the normal-seed branches
//! are reachable: `SecretSeed.errorWorld`, `extraFloatingIslands`, `noSurface`,
//! `surfaceIsInSpace`, `drunkWorldGen`, `remixWorldGen`, `notTheBees`,
//! `tenthAnniversaryWorld`, `getGoodWorldGen`, `skyblockWorldGen` and
//! `Skyblock.denyFloatingIslands` are off.
//!
//! The decompiled oracle uses a double-precision `Vector2D` for the cloud
//! centre and velocity, so the float maths here is `f64`. The recorded hash
//! covers tile type/active/wall/liquid. `SquareTileFrame` changes nothing the
//! hash sees during generation, so it is a no-op; `SquareWallFrame` on wall 73
//! consumes one `Next(0, 3)` for the centre tile, which is reproduced.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile::Tile;
use crate::world::tile_traits::SOLID_TOP;

const CLOUD: u16 = 189;
const CLOUD_RAIN: u16 = 196;
const DIRT: u16 = 0;
const CLOUD_WALL: u16 = 73;

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_at(world: &World, x: i32, y: i32) -> Option<&Tile> {
	world.tiles.get(x, y)
}

fn set_active(world: &mut World, x: i32, y: i32, value: bool) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = value;
	}
}

fn set_type(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = tile_type;
	}
}

fn set_wall(world: &mut World, x: i32, y: i32, wall: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.wall = wall;
	}
}

fn set_liquid(world: &mut World, x: i32, y: i32, liquid: u8) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.liquid = liquid;
	}
}

/// `WorldGen.SquareTileFrame` during generation only resets slope/frame state,
/// none of which the recorded hash contains.
fn square_tile_frame() {}

/// `WorldGen.SquareWallFrame`. Only the centre call has `resetFrame` set, so
/// this reproduces the single `Next(0, 3)` draw (plus the wall-21 variant).
fn square_wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if !world.tiles.in_world(x, y, 1) {
		return;
	}
	let wall = world.tiles.get(x, y).unwrap().wall;
	if wall == 0 {
		return;
	}
	rng.next_range(0, 3);
	if wall == 21 {
		rng.next_below(2);
	}
}

/// `WorldGen.WillWaterPlacedHereStayPut`.
fn will_water_stay(world: &World, x: i32, y: i32) -> bool {
	let supported = |tile: &Tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
	};
	let below = tile_at(world, x, y + 1)
		.is_some_and(|tile| supported(tile) || tile.liquid == u8::MAX);
	let left = tile_at(world, x - 1, y)
		.is_some_and(|tile| supported(tile) || tile.liquid == u8::MAX);
	let right = tile_at(world, x + 1, y)
		.is_some_and(|tile| supported(tile) || tile.liquid == u8::MAX);
	below && left && right
}

/// Advances `v` until it is outside `(-2.0, 2.0)`, matching the C# redraw loop.
fn nonzero_velocity(rng: &mut UnifiedRandom) -> f64 {
	loop {
		let value = rng.next_range(-20, 21) as f64 * 0.2;
		if !(value > -2.0 && value < 2.0) {
			return value;
		}
	}
}

#[allow(clippy::too_many_arguments)]
fn cloud_body(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	width: i32,
	height: i32,
	cloud: u16,
) {
	let mut num = rng.next_range(100, 150) as f64;
	let mut num2;
	let mut num3 = rng.next_range(20, 30) as f64;
	let mut num4 = i;
	let mut num5 = i;
	let mut num6 = j;
	let mut num7 = j;
	let num8 = cloud;
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = nonzero_velocity(rng);
	let mut vel_y = rng.next_range(-20, -10) as f64 * 0.02;

	while num > 0.0 && num3 > 0.0 {
		num -= rng.next_below(4) as f64;
		num3 -= 1.0;
		let mut num9 = (val_x - num * 0.5) as i32;
		let mut num10 = (val_x + num * 0.5) as i32;
		let mut num11 = (val_y - num * 0.5) as i32;
		let mut num12 = (val_y + num * 0.5) as i32;
		if num9 < 0 {
			num9 = 0;
		}
		if num10 > width {
			num10 = width;
		}
		if num11 < 0 {
			num11 = 0;
		}
		if num12 > height {
			num12 = height;
		}
		num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		let mut num13 = val_y + 1.0;
		for k in num9..num10 {
			if rng.next_below(2) == 0 {
				num13 += rng.next_range(-1, 2) as f64;
			}
			if num13 < val_y {
				num13 = val_y;
			}
			if num13 > val_y + 2.0 {
				num13 = val_y + 2.0;
			}
			for m in num11..num12 {
				if !(f64::from(m) > num13) {
					continue;
				}
				let num15 = (f64::from(k) - val_x).abs();
				let num16 = (f64::from(m) - val_y).abs() * 3.0;
				if (num15 * num15 + num16 * num16).sqrt() < num2 * 0.4 {
					if k < num4 {
						num4 = k;
					}
					if k > num5 {
						num5 = k;
					}
					if m < num6 {
						num6 = m;
					}
					if m > num7 {
						num7 = m;
					}
					set_active(world, k, m, true);
					set_type(world, k, m, num8);
					square_tile_frame();
				}
			}
		}
		val_x += vel_x;
		val_y += vel_y;
		vel_x += rng.next_range(-20, 21) as f64 * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if vel_y > 0.2 {
			vel_y = -0.2;
		}
		if vel_y < -0.2 {
			vel_y = -0.2;
		}
	}

	// Cloud puffs along the underside.
	let mut num17 = num4;
	num17 += rng.next_below(5);
	let mut num19;
	while num17 < num5 {
		let mut num18 = num7;
		while world.tiles.in_world(num17, num18, 15) && !active(world, num17, num18) {
			num18 -= 1;
		}
		num18 += rng.next_range(-3, 4);
		num19 = rng.next_range(4, 8);
		let mut num20 = num8;
		if rng.next_below(4) == 0 {
			num20 = CLOUD_RAIN;
		}
		for n in num17 - num19..=num17 + num19 {
			for num21 in num18 - num19..=num18 + num19 {
				if num21 > num6 {
					let num22 = f64::from((n - num17).abs());
					let num23 = f64::from((num21 - num18).abs() * 2);
					if (num22 * num22 + num23 * num23).sqrt()
						< f64::from(num19 + rng.next_below(2))
					{
						set_active(world, n, num21, true);
						set_type(world, n, num21, num20);
						square_tile_frame();
					}
				}
			}
		}
		num17 += rng.next_range(num19, (f64::from(num19) * 1.5) as i32);
	}

	// Carve the lower half back out.
	num = rng.next_range(80, 95) as f64;
	num3 = rng.next_range(10, 15) as f64;
	val_x = f64::from(i);
	val_y = f64::from(num6);
	vel_x = nonzero_velocity(rng);
	vel_y = rng.next_range(-20, -10) as f64 * 0.02;
	while num > 0.0 && num3 > 0.0 {
		num -= rng.next_below(4) as f64;
		num3 -= 1.0;
		let mut num9 = (val_x - num * 0.5) as i32;
		let mut num10 = (val_x + num * 0.5) as i32;
		let mut num11 = num6 - 1;
		let mut num12 = (val_y + num * 0.5) as i32;
		if num9 < 0 {
			num9 = 0;
		}
		if num10 > width {
			num10 = width;
		}
		if num11 < 0 {
			num11 = 0;
		}
		if num12 > height {
			num12 = height;
		}
		num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		let mut num24 = val_y + 1.0;
		for num25 in num9..num10 {
			if rng.next_below(2) == 0 {
				num24 += rng.next_range(-1, 2) as f64;
			}
			if num24 < val_y {
				num24 = val_y;
			}
			if num24 > val_y + 2.0 {
				num24 = val_y + 2.0;
			}
			for num26 in num11..num12 {
				if f64::from(num26) > num24 {
					let num27 = (f64::from(num25) - val_x).abs();
					let num28 = (f64::from(num26) - val_y).abs() * 3.0;
					if (num27 * num27 + num28 * num28).sqrt() < num2 * 0.4
						&& tile_at(world, num25, num26).is_some_and(|tile| tile.tile_type == num8)
					{
						set_type(world, num25, num26, DIRT);
						square_tile_frame();
					}
				}
			}
		}
		val_x += vel_x;
		val_y += vel_y;
		vel_x += rng.next_range(-20, 21) as f64 * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if vel_y > 0.2 {
			vel_y = -0.2;
		}
		if vel_y < -0.2 {
			vel_y = -0.2;
		}
	}

	// Thicken the body from the bottom edge.
	let mut num29 = num4;
	num29 += rng.next_below(5);
	while num29 < num5 {
		let mut num30 = num7;
		while (!active(world, num29, num30)
			|| tile_at(world, num29, num30).is_some_and(|tile| tile.tile_type != DIRT))
			&& num29 < num5
		{
			num30 -= 1;
			if num30 < num6 {
				num30 = num7;
				num29 += rng.next_range(1, 4);
			}
		}
		if num29 >= num5 {
			continue;
		}
		num30 += rng.next_range(0, 4);
		let num31 = rng.next_range(2, 5);
		let num32 = num8;
		for num33 in num29 - num31..=num29 + num31 {
			for num34 in num30 - num31..=num30 + num31 {
				if num34 > num6 {
					let num35 = f64::from((num33 - num29).abs());
					let num36 = f64::from((num34 - num30).abs() * 2);
					if (num35 * num35 + num36 * num36).sqrt() < f64::from(num31) {
						set_type(world, num33, num34, num32);
						square_tile_frame();
					}
				}
			}
		}
		num29 += rng.next_range(num31, (f64::from(num31) * 1.5) as i32);
	}

	// Cloud wall fill.
	for num37 in num4 - 20..=num5 + 20 {
		for num38 in num6 - 20..=num7 + 20 {
			let mut flag = true;
			for num39 in num37 - 1..=num37 + 1 {
				for num40 in num38 - 1..=num38 + 1 {
					let Some(tile) = tile_at(world, num39, num40) else {
						flag = false;
						continue;
					};
					if !tile.active || (tile.wall > 0 && tile.wall != CLOUD_WALL) {
						flag = false;
					}
				}
			}
			if flag {
				set_wall(world, num37, num38, CLOUD_WALL);
				square_wall_frame(world, rng, num37, num38);
			}
		}
	}

	// Water pockets along the underside.
	for num41 in num4..=num5 {
		let mut num42 = num6 - 10;
		while world.tiles.in_world(num41, num42 + 1, 0) && !active(world, num41, num42 + 1) {
			num42 += 1;
		}
		if !world.tiles.in_world(num41, num42 + 1, 0) {
			continue;
		}
		if num42 >= num7
			|| tile_at(world, num41, num42 + 1).is_none_or(|tile| tile.tile_type != num8)
		{
			continue;
		}
		if rng.next_below(10) == 0 {
			let num43 = rng.next_range(1, 3);
			for num44 in num41 - num43..=num41 + num43 {
				if tile_at(world, num44, num42).is_some_and(|tile| tile.tile_type == num8)
					&& will_water_stay(world, num44, num42)
				{
					set_active(world, num44, num42, false);
					set_liquid(world, num44, num42, u8::MAX);
					square_tile_frame();
				}
				if tile_at(world, num44, num42 + 1)
					.is_some_and(|tile| tile.tile_type == num8)
					&& will_water_stay(world, num44, num42 + 1)
				{
					set_active(world, num44, num42 + 1, false);
					set_liquid(world, num44, num42 + 1, u8::MAX);
					square_tile_frame();
				}
				if num44 > num41 - num43
					&& num44 < num41 + 2
					&& tile_at(world, num44, num42 + 2)
						.is_some_and(|tile| tile.tile_type == num8)
					&& will_water_stay(world, num44, num42 + 2)
				{
					set_active(world, num44, num42 + 2, false);
					set_liquid(world, num44, num42 + 2, u8::MAX);
					square_tile_frame();
				}
			}
		}
		if rng.next_below(5) == 0 && will_water_stay(world, num41, num42) {
			set_liquid(world, num41, num42, u8::MAX);
		}
		square_tile_frame();
	}

	// Hanging cloud clumps.
	let num45 = rng.next_below(4);
	for _ in 0..=num45 {
		let num47 = rng.next_range(num4 - 5, num5 + 5);
		let num48 = num6 - rng.next_range(20, 40);
		let num49 = rng.next_range(4, 8);
		let mut num50 = num8;
		if rng.next_below(2) == 0 {
			num50 = CLOUD_RAIN;
		}
		for num51 in num47 - num49..=num47 + num49 {
			for num52 in num48 - num49..=num48 + num49 {
				let num53 = f64::from((num51 - num47).abs());
				let num54 = f64::from((num52 - num48).abs() * 2);
				if (num53 * num53 + num54 * num54).sqrt()
					< f64::from(num49 + rng.next_range(-1, 2))
				{
					set_active(world, num51, num52, true);
					set_type(world, num51, num52, num50);
					square_tile_frame();
				}
			}
		}
		for num55 in num47 - num49 + 2..=num47 + num49 - 2 {
			let mut num56 = num48 - num49;
			while world.tiles.in_world(num55, num56, 0) && !active(world, num55, num56) {
				num56 += 1;
			}
			if !world.tiles.in_world(num55, num56, 0) {
				continue;
			}
			if will_water_stay(world, num55, num56) {
				set_active(world, num55, num56, false);
				set_liquid(world, num55, num56, u8::MAX);
				square_tile_frame();
			}
		}
	}
}

/// `WorldGen.CloudIsland`.
fn cloud_island(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	cloud_body(world, rng, i, j, width, height, CLOUD);
}

/// `WorldGen.CloudLake`.
fn cloud_lake(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	let mut num = rng.next_range(100, 150) as f64;
	let mut num2;
	let mut num3 = rng.next_range(20, 30) as f64;
	let mut num4 = i;
	let mut num5 = i;
	let mut num6 = j;
	let mut num7 = j;
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = nonzero_velocity(rng);
	let mut vel_y = rng.next_range(-20, -10) as f64 * 0.02;
	let num8 = CLOUD;

	while num > 0.0 && num3 > 0.0 {
		num -= rng.next_below(4) as f64;
		num3 -= 1.0;
		let mut num9 = (val_x - num * 0.5) as i32;
		let mut num10 = (val_x + num * 0.5) as i32;
		let mut num11 = (val_y - num * 0.5) as i32;
		let mut num12 = (val_y + num * 0.5) as i32;
		if num9 < 0 {
			num9 = 0;
		}
		if num10 > width {
			num10 = width;
		}
		if num11 < 0 {
			num11 = 0;
		}
		if num12 > height {
			num12 = height;
		}
		num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		let mut num13 = val_y + 1.0;
		for k in num9..num10 {
			if rng.next_below(2) == 0 {
				num13 += rng.next_range(-1, 2) as f64;
			}
			if num13 < val_y {
				num13 = val_y;
			}
			if num13 > val_y + 2.0 {
				num13 = val_y + 2.0;
			}
			for m in num11..num12 {
				if !(f64::from(m) > num13) {
					continue;
				}
				let num15 = (f64::from(k) - val_x).abs();
				let num16 = (f64::from(m) - val_y).abs() * 3.0;
				if (num15 * num15 + num16 * num16).sqrt() < num2 * 0.4 {
					if k < num4 {
						num4 = k;
					}
					if k > num5 {
						num5 = k;
					}
					if m < num6 {
						num6 = m;
					}
					if m > num7 {
						num7 = m;
					}
					set_active(world, k, m, true);
					set_type(world, k, m, num8);
					square_tile_frame();
				}
			}
		}
		val_x += vel_x;
		val_y += vel_y;
		vel_x += rng.next_range(-20, 21) as f64 * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if vel_y > 0.2 {
			vel_y = -0.2;
		}
		if vel_y < -0.2 {
			vel_y = -0.2;
		}
	}

	// Cloud puffs along the underside (no `InWorld` padding here).
	let mut num17 = num4;
	num17 += rng.next_below(5);
	let mut num19;
	while num17 < num5 {
		let mut num18 = num7;
		while !active(world, num17, num18) {
			num18 -= 1;
		}
		num18 += rng.next_range(-3, 4);
		num19 = rng.next_range(4, 8);
		let mut num20 = num8;
		if rng.next_below(4) == 0 {
			num20 = CLOUD_RAIN;
		}
		for n in num17 - num19..=num17 + num19 {
			for num21 in num18 - num19..=num18 + num19 {
				if num21 > num6 {
					let num22 = f64::from((n - num17).abs());
					let num23 = f64::from((num21 - num18).abs() * 2);
					if (num22 * num22 + num23 * num23).sqrt()
						< f64::from(num19 + rng.next_below(2))
					{
						set_active(world, n, num21, true);
						set_type(world, n, num21, num20);
						square_tile_frame();
					}
				}
			}
		}
		num17 += rng.next_range(num19, (f64::from(num19) * 1.5) as i32);
	}

	// Dig the lake basin.
	num = rng.next_range(80, 95) as f64;
	num3 = rng.next_range(10, 15) as f64;
	val_x = f64::from(i);
	val_y = f64::from(num6);
	vel_x = nonzero_velocity(rng);
	vel_y = rng.next_range(-20, -10) as f64 * 0.02;
	while num > 0.0 && num3 > 0.0 {
		num -= rng.next_below(4) as f64;
		num3 -= 1.0;
		let mut num9 = (val_x - num * 0.5) as i32;
		let mut num10 = (val_x + num * 0.5) as i32;
		let mut num11 = num6 - 1;
		let mut num12 = (val_y + num * 0.5) as i32;
		if num9 < 0 {
			num9 = 0;
		}
		if num10 > width {
			num10 = width;
		}
		if num11 < 0 {
			num11 = 0;
		}
		if num12 > height {
			num12 = height;
		}
		num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		let mut num24 = val_y + 1.0;
		for num25 in num9..num10 {
			if rng.next_below(2) == 0 {
				num24 += rng.next_range(-1, 2) as f64;
			}
			if num24 < val_y {
				num24 = val_y;
			}
			if num24 > val_y + 2.0 {
				num24 = val_y + 2.0;
			}
			for num26 in num11..num12 {
				if !(f64::from(num26) > num24 - 2.0) {
					continue;
				}
				let num27 = (f64::from(num25) - val_x).abs();
				let num28 = (f64::from(num26) - val_y).abs() * 3.0;
				if !((num27 * num27 + num28 * num28).sqrt() < num2 * 0.4)
					|| tile_at(world, num25, num26).is_none_or(|tile| tile.tile_type != num8)
				{
					continue;
				}
				set_active(world, num25, num26, false);
				set_wall(world, num25, num26, 0);
				set_wall(world, num25 - 1, num26, 0);
				set_wall(world, num25 + 1, num26, 0);
				set_wall(world, num25, num26 - 1, 0);
				set_wall(world, num25 - 1, num26 - 1, 0);
				set_wall(world, num25 + 1, num26 - 1, 0);
				if f64::from(num26) > num24 + 1.0 {
					if will_water_stay(world, num25, num26) {
						set_liquid(world, num25, num26, u8::MAX);
					}
				}
			}
		}
		val_x += vel_x;
		val_y += vel_y;
		vel_x += rng.next_range(-20, 21) as f64 * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if vel_y > 0.2 {
			vel_y = -0.2;
		}
		if vel_y < 0.0 {
			vel_y = 0.0;
		}
	}

	// Cloud wall fill (no frame resets in `CloudLake`).
	for num29 in num4 - 20..=num5 + 20 {
		for num30 in num6 - 20..=num7 + 20 {
			let mut flag = true;
			for num31 in num29 - 1..=num29 + 1 {
				for num32 in num30 - 1..=num30 + 1 {
					let Some(tile) = tile_at(world, num31, num32) else {
						flag = false;
						continue;
					};
					if !tile.active || (tile.wall > 0 && tile.wall != CLOUD_WALL) {
						flag = false;
					}
				}
			}
			if flag {
				set_wall(world, num29, num30, CLOUD_WALL);
			}
		}
	}

	// Water pockets.
	for num33 in num4..=num5 {
		let mut num34 = num6 - 10;
		while world.tiles.in_world(num33, num34 + 1, 0) && !active(world, num33, num34 + 1) {
			num34 += 1;
		}
		if !world.tiles.in_world(num33, num34 + 1, 0) {
			continue;
		}
		if num34 >= num7
			|| tile_at(world, num33, num34 + 1).is_none_or(|tile| tile.tile_type != num8)
		{
			continue;
		}
		if rng.next_below(10) == 0 {
			let num35 = rng.next_range(1, 3);
			for num36 in num33 - num35..=num33 + num35 {
				if tile_at(world, num36, num34).is_some_and(|tile| tile.tile_type == num8)
					&& will_water_stay(world, num36, num34)
				{
					set_active(world, num36, num34, false);
					set_liquid(world, num36, num34, u8::MAX);
					square_tile_frame();
				}
				if tile_at(world, num36, num34 + 1)
					.is_some_and(|tile| tile.tile_type == num8)
					&& will_water_stay(world, num36, num34 + 1)
				{
					set_active(world, num36, num34 + 1, false);
					set_liquid(world, num36, num34 + 1, u8::MAX);
					square_tile_frame();
				}
				if num36 > num33 - num35
					&& num36 < num33 + 2
					&& tile_at(world, num36, num34 + 2)
						.is_some_and(|tile| tile.tile_type == num8)
					&& will_water_stay(world, num36, num34 + 2)
				{
					set_active(world, num36, num34 + 2, false);
					set_liquid(world, num36, num34 + 2, u8::MAX);
					square_tile_frame();
				}
			}
		}
		if rng.next_below(5) == 0 && will_water_stay(world, num33, num34) {
			set_liquid(world, num33, num34, u8::MAX);
		}
		square_tile_frame();
	}

	// Hanging cloud clumps.
	let num37 = rng.next_range(1, 4);
	for _ in 0..=num37 {
		let num39 = rng.next_range(num4 - 5, num5 + 5);
		let num40 = num6 - rng.next_range(20, 40);
		let num41 = rng.next_range(4, 8);
		let mut num42 = num8;
		if rng.next_below(4) != 0 {
			num42 = CLOUD_RAIN;
		}
		for num43 in num39 - num41..=num39 + num41 {
			for num44 in num40 - num41..=num40 + num41 {
				let num45 = f64::from((num43 - num39).abs());
				let num46 = f64::from((num44 - num40).abs() * 2);
				if (num45 * num45 + num46 * num46).sqrt()
					< f64::from(num41 + rng.next_range(-1, 2))
				{
					set_active(world, num43, num44, true);
					set_type(world, num43, num44, num42);
					square_tile_frame();
				}
			}
		}
		for num47 in num39 - num41 + 2..=num39 + num41 - 2 {
			let mut num48 = num40 - num41;
			while world.tiles.in_world(num47, num48, 0) && !active(world, num47, num48) {
				num48 += 1;
			}
			if !world.tiles.in_world(num47, num48, 0) {
				continue;
			}
			if will_water_stay(world, num47, num48) {
				set_active(world, num47, num48, false);
				set_liquid(world, num47, num48, u8::MAX);
				square_tile_frame();
			}
		}
	}
}

/// Runs the `FloatingIslands` pass (`GenPassNameID.FloatingIslands`).
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;

	world.gen.num_island_houses = 0;
	world.gen.sky_island_house_count = 0;

	let num = (f64::from(max_x) * 0.0008) as i32;
	let mut num2 = 0;
	// `GenVars.skyLakes`: one, plus one for widths above 6000 and 8000.
	let sky_lakes = 1 + i32::from(max_x > 6000) + i32::from(max_x > 8000);
	let num4 = f64::from(num + sky_lakes);

	let mut i = 0;
	while f64::from(i) < num4 {
		let mut num5 = max_x;
		loop {
			num5 -= 1;
			if num5 <= 0 {
				break;
			}
			let mut flag2 = true;
			let mut num6;
			let mut num7 = rng.next_range((f64::from(max_x) * 0.1) as i32, (f64::from(max_x) * 0.9) as i32);
			let num8 = 150;
			while num7 > max_x / 2 - num8 && num7 < max_x / 2 + num8 {
				num7 = rng.next_range(
					(f64::from(max_x) * 0.1) as i32,
					(f64::from(max_x) * 0.9) as i32,
				);
			}
			let num9 = 180;
			for j in 0..world.gen.num_island_houses {
				let house_x = world.gen.floating_island_house_x[j as usize];
				if num7 > house_x - num9 && num7 < house_x + num9 {
					flag2 = false;
					break;
				}
			}
			if !flag2 {
				continue;
			}
			flag2 = false;
			num6 = 0;
			let mut k = 200;
			while f64::from(k) < world.main_world_surface {
				if active(world, num7, k) {
					num6 = k;
					flag2 = true;
					break;
				}
				k += 1;
			}
			if !flag2 {
				continue;
			}
			let num10 = 0;
			let mut num11 = rng.next_range(90, num6 - 100);
			num5 = -1;
			num11 = num11.min(world.gen.world_surface_low as i32 - 50);
			let flag3 = num2 >= num;
			if flag3 {
				world.gen.sky_lake[world.gen.num_island_houses as usize] = true;
				cloud_lake(world, rng, num7, num11);
			} else {
				world.gen.sky_lake[world.gen.num_island_houses as usize] = false;
				cloud_island(world, rng, num7, num11);
			}
			let index = world.gen.num_island_houses as usize;
			world.gen.floating_island_house_x[index] = num7;
			world.gen.floating_island_house_y[index] = num11;
			world.gen.floating_island_style[index] = num10;
			world.gen.num_island_houses += 1;
			num2 += 1;
		}
		i += 1;
	}
}
