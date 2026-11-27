//! Pass 51: `Oasis`.
//!
//! Ports the inline `GenPassNameID.Oasis` callback and `WorldGen.PlaceOasis`.
//! Only the normal-seed branch is reachable: `Skyblock.denyAllGeneration`,
//! `SecretSeed.roundLandmasses`, `SecretSeed.noSurface`, `notTheBees` and
//! `dontStarveWorldGen` are all off.
//!
//! Only tile type/active/wall/liquid take part in the recorded hash, so the
//! slope and half-brick writes are omitted. Liquid type is set by `lava(false)`
//! but is not part of the hash; it is carried for fidelity.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `GenVars.oasisHeight`.
const OASIS_HEIGHT: i32 = 20;
/// `GenVars.maxOasis`.
const MAX_OASIS: usize = 20;
/// `TileID.Sand`.
const SAND: u16 = 53;

fn tile(world: &World, x: i32, y: i32) -> crate::world::Tile {
	*world
		.tiles
		.get(x, y)
		.expect("Oasis scan stays inside the world")
}

/// `Vector2D.Distance` on the double-precision worldgen shim.
fn distance(a: (i32, i32), b: (i32, i32)) -> f64 {
	let dx = f64::from(a.0) - f64::from(b.0);
	let dy = f64::from(a.1) - f64::from(b.1);
	(dx * dx + dy * dy).sqrt()
}

/// The `GenPassNameID.Oasis` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let mut count = max_x / 2100;
	count += rng.next_below(2);
	for _ in 0..count {
		let margin = BEACH_DISTANCE + 300;
		let mut attempts = max_x * 2;
		while attempts > 0 {
			attempts -= 1;
			let x = rng.next_range(margin, max_x - margin);
			let y = rng.next_range(100, world.main_world_surface as i32);
			if place_oasis(world, rng, x, y) {
				attempts = -1;
			}
		}
	}
}

/// `WorldGen.PlaceOasis`.
fn place_oasis(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
	let world_surface = world.main_world_surface;
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut i = y;
	if tile(world, x, i).active || tile(world, x, i).wall != 0 {
		return false;
	}

	while !tile(world, x, i).active && tile(world, x, i).wall == 0 && f64::from(i) <= world_surface
	{
		i += 1;
	}
	if f64::from(i) > world_surface - 10.0 {
		return false;
	}
	if tile(world, x, i).tile_type != SAND {
		return false;
	}

	let num = 350;
	for j in 0..world.gen.num_oasis as usize {
		let position = world.gen.oasis_position[j];
		if distance(position, (x, i)) < f64::from(num) {
			return false;
		}
	}

	let num2 = rng.next_range(45, 61);
	let oasis_height = OASIS_HEIGHT;
	let num3 = num2 + 50;
	let num4 = 4;

	for k in x - num3..=x + num3 {
		for l in i - oasis_height..=i + oasis_height + num4 {
			let t = tile(world, k, l);
			if t.active {
				if world.is_solid(t.tile_type) {
					if (t.tile_type == 151 || t.tile_type == 397)
						&& (k - x).abs() < num2
						&& (l - i).abs() < oasis_height / 2
					{
						return false;
					}
					if t.tile_type != SAND {
						return false;
					}
				}
			} else if (t.liquid > 0 || t.wall > 0)
				&& (k - x).abs() < num2
				&& (l - i).abs() < oasis_height / 2
			{
				return false;
			}
		}
		// The oracle's range check is empty (`k > X - num2 / 2 && k < X - num2 / 2`),
		// so it never reads or writes a tile.
	}

	let num5 = 5;
	let num6 = i;
	while !tile(world, x - num2, i + num5).active
		|| tile(world, x - num2, i + num5).wall != 0
		|| !tile(world, x + num2, i + num5).active
		|| tile(world, x + num2, i + num5).wall != 0
	{
		i += 1;
		if i - num6 > 20 {
			break;
		}
	}

	let num7 = num2 / 2;
	let mut num8 = x - num2 * 3;
	let mut num9 = x + num2 * 3;
	let mut num10 = i - oasis_height * 4;
	let mut num11 = i + oasis_height * 3;
	num8 = num8.max(0);
	num9 = num9.min(max_x);
	num10 = num10.max(0);
	num11 = num11.min(max_y);

	for m in num8..num9 {
		for n in num10..num11 {
			let num12 = f64::from((m - x).abs()) * 0.7;
			let num13 = f64::from((n - i).abs()) * 1.35;
			let num14 = (num12 * num12 + num13 * num13).sqrt();
			let num15 = f64::from(num7) * (0.53 + rng.next_double() * 0.04);
			let mut num16 = f64::from((m - x).abs()) / f64::from(num9 - x);
			num16 = 1.0 - num16;
			num16 *= 2.3;
			num16 *= num16;
			num16 *= num16;

			let t = tile(world, m, n);
			if num14 < num15 {
				let t = world.tiles.get_mut(m, n).expect("Oasis fill stays inside");
				if n == i + 1 {
					t.liquid = 127;
				} else if n > i + 1 {
					t.liquid = u8::MAX;
				}
				t.liquid_type = 0; // `lava(false)`
				t.active = false;
			} else if n < i && num12 < num15 + f64::from((n - i).abs() * 3) * num16 {
				if t.tile_type == SAND {
					world
						.tiles
						.get_mut(m, n)
						.expect("Oasis clear stays inside")
						.active = false;
				}
			} else if n >= i
				&& num12 < num15 + f64::from((n - i).abs()) * num16
				&& t.wall == 0
			{
				if t.active && world.is_solid(t.tile_type) && !is_solid_top(t.tile_type) {
					continue;
				}
				let t = world.tiles.get_mut(m, n).expect("Oasis sand stays inside");
				t.active = true;
				t.tile_type = SAND;
			}
		}
	}

	let num17 = 50;
	num8 = x - num2 * 2;
	num9 = x + num2 * 2;
	num11 = i + oasis_height * 2;
	for num18 in num8..num9 {
		for num19 in (i..=num11).rev() {
			let num20 = f64::from((num18 - x).abs()) * 0.7;
			let num21 = f64::from((num19 - i).abs()) * 1.35;
			let num22 = (num20 * num20 + num21 * num21).sqrt();
			let num23 = f64::from(num7) * 0.570_000_000_000_000_1;
			if num22 <= num23 {
				continue;
			}
			if tile(world, num18, num19).active || tile(world, num18, num19).wall != 0 {
				continue;
			}

			let mut num24 = -1;
			let mut num25 = -1;
			let mut num26 = num18;
			while num26 <= num18 + num17
				&& tile(world, num26, num19 + 1).active
				&& world.is_solid(tile(world, num26, num19 + 1).tile_type)
				&& tile(world, num26, num19).wall <= 0
			{
				let t = tile(world, num26, num19);
				if t.active && world.is_solid(t.tile_type) {
					num25 = num26;
					break;
				}
				if t.active {
					break;
				}
				num26 += 1;
			}

			let mut num27 = num18;
			while num27 >= num18 - num17
				&& tile(world, num27, num19 + 1).active
				&& world.is_solid(tile(world, num27, num19 + 1).tile_type)
				&& tile(world, num27, num19).wall <= 0
			{
				let t = tile(world, num27, num19);
				if t.active && world.is_solid(t.tile_type) {
					num24 = num27;
					break;
				}
				if t.active {
					break;
				}
				num27 -= 1;
			}

			if !(num24 > -1 && num25 > -1) {
				continue;
			}
			let mut num28 = 0;
			for num29 in num24 + 1..num25 {
				if num25 - num24 > 5 && rng.next_below(5) == 0 {
					num28 = rng.next_range(5, 10);
				}
				let t = world.tiles.get_mut(num29, num19).expect("Oasis bridge stays inside");
				t.active = true;
				t.tile_type = SAND;
				if num28 > 0 {
					num28 -= 1;
					let t = world
						.tiles
						.get_mut(num29, num19 - 1)
						.expect("Oasis bridge top stays inside");
					t.active = true;
					t.tile_type = SAND;
				}
			}
		}
	}

	if (world.gen.num_oasis as usize) < MAX_OASIS {
		let index = world.gen.num_oasis as usize;
		world.gen.oasis_position[index] = (x, i);
		world.gen.oasis_width[index] = num2;
		world.gen.num_oasis += 1;
	}
	true
}

fn is_solid_top(tile_type: u16) -> bool {
	SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}
