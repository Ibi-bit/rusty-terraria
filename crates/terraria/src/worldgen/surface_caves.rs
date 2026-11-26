//! Pass 13: `SurfaceCaves`.
//!
//! Ports the inline `GenPassNameID.SurfaceCaves` callback, `WorldGen.Caverer`
//! and `WorldGen.digTunnel`. Only the normal-seed branches are reachable:
//! `Skyblock.denyAllGeneration`, `SecretSeed.noSurface`, `remixWorldGen` and
//! `GenVars.mudWall` are false.

use super::World;
use crate::utilities::UnifiedRandom;

/// `GenVars.surfaceCavesBeachAvoidance2` (`beachSandRandomCenter + 20`).
const SURFACE_CAVES_BEACH_AVOIDANCE: i32 = 340;
const SAND: u16 = 53;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let surface_high = world.gen.world_surface_high;
	let left_beach_end = world.gen.left_beach_end;
	let right_beach_start = world.gen.right_beach_start;

	// Small surface openings.
	let count = (f64::from(max_x) * 0.002) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, 0.45, 0.55, left_beach_end, right_beach_start) {
			x = rng.next_range(0, max_x);
		}
		let mut y = 0;
		while f64::from(y) < surface_high {
			if world
				.tiles
				.get(x, y)
				.expect("surface-cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(3, 6);
				let steps = rng.next_range(5, 50);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				tile_runner(
					world,
					rng,
					x,
					y,
					f64::from(strength),
					steps,
					speed_x,
					1.0,
					false,
				);
				break;
			}
			y += 1;
		}
	}

	// Medium surface caves.
	let count = (f64::from(max_x) * 0.0007) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		// The oracle's literal here is the double nearest
		// `0.5700000000000001`, which is one ulp above `0.57`.
		while avoided(x, max_x, 0.43, 0.570_000_000_000_000_1, left_beach_end, right_beach_start)
		{
			x = rng.next_range(0, max_x);
		}
		let mut y = 0;
		while f64::from(y) < surface_high {
			if world
				.tiles
				.get(x, y)
				.expect("surface-cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(10, 15);
				let steps = rng.next_range(50, 130);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				tile_runner(
					world,
					rng,
					x,
					y,
					f64::from(strength),
					steps,
					speed_x,
					2.0,
					false,
				);
				break;
			}
			y += 1;
		}
	}

	// Large surface caves, three overlapping runners.
	let count = (f64::from(max_x) * 0.0003) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, 0.4, 0.6, left_beach_end, right_beach_start) {
			x = rng.next_range(0, max_x);
		}
		let mut y = 0;
		while f64::from(y) < surface_high {
			if world
				.tiles
				.get(x, y)
				.expect("surface-cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(12, 25);
				let steps = rng.next_range(150, 500);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				tile_runner(
					world,
					rng,
					x,
					y,
					f64::from(strength),
					steps,
					speed_x,
					4.0,
					false,
				);
				let strength = rng.next_range(8, 17);
				let steps = rng.next_range(60, 200);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				tile_runner(
					world,
					rng,
					x,
					y,
					f64::from(strength),
					steps,
					speed_x,
					2.0,
					false,
				);
				let strength = rng.next_range(5, 13);
				let steps = rng.next_range(40, 170);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				tile_runner(
					world,
					rng,
					x,
					y,
					f64::from(strength),
					steps,
					speed_x,
					2.0,
					false,
				);
				break;
			}
			y += 1;
		}
	}

	// Vertical shafts.
	let count = (f64::from(max_x) * 0.0004) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, 0.4, 0.6, left_beach_end, right_beach_start) {
			x = rng.next_range(0, max_x);
		}
		let mut y = 0;
		while f64::from(y) < surface_high {
			if world
				.tiles
				.get(x, y)
				.expect("surface-cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(7, 12);
				let steps = rng.next_range(150, 250);
				// `speedX = 0.0`, `speedY = 1.0`, `noYChange: true`.
				tile_runner(
					world,
					rng,
					x,
					y,
					f64::from(strength),
					steps,
					0.0,
					1.0,
					true,
				);
				break;
			}
			y += 1;
		}
	}

	// `Caverer` chains near the rock layer.
	let scale = f64::from(max_x) / 4200.0;
	let count = (5.0 * scale) as i32;
	let mut rock_layer = world.main_rock_layer as i32;
	let bottom = max_y - 400;
	if rock_layer >= bottom {
		rock_layer = bottom - 1;
	}
	for _ in 0..count {
		let x = rng.next_range(
			SURFACE_CAVES_BEACH_AVOIDANCE,
			max_x - SURFACE_CAVES_BEACH_AVOIDANCE,
		);
		let y = rng.next_range(rock_layer, bottom);
		caverer(world, rng, x, y);
	}
}

/// The redraw condition shared by the four surface scans. `low`/`high` are the
/// central band bounds and are treated as doubles.
fn avoided(
	x: i32,
	max_x: i32,
	low: f64,
	high: f64,
	left_beach_end: i32,
	right_beach_start: i32,
) -> bool {
	let xf = f64::from(x);
	let max_xf = f64::from(max_x);
	(xf > max_xf * low && xf < max_xf * high)
		|| x < left_beach_end + 20
		|| x > right_beach_start - 20
}

/// `WorldGen.Caverer` with both reachable switch cases.
fn caverer(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if rng.next_below(2) == 0 {
		caverer_flat(world, rng, x, y);
	} else {
		caverer_wet(world, rng, x, y);
	}
}

/// `Caverer` case 0: a chain of dry tunnels that ends in one `TileRunner`.
fn caverer_flat(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let num4 = rng.next_range(7, 9);
	let mut dir_x = f64::from(rng.next_below(100)) * 0.01;
	let mut dir_y = 1.0 - dir_x;
	if rng.next_below(2) == 0 {
		dir_x = -dir_x;
	}
	if rng.next_below(2) == 0 {
		dir_y = -dir_y;
	}

	let mut val = (f64::from(x), f64::from(y));
	for _ in 0..num4 {
		let steps = rng.next_range(6, 20);
		let size = rng.next_range(4, 9);
		val = dig_tunnel(world, rng, val.0, val.1, dir_x, dir_y, steps, size, false);

		dir_x += f64::from(rng.next_range(-20, 21)) * 0.1;
		dir_y += f64::from(rng.next_range(-20, 21)) * 0.1;
		dir_x = clamp(dir_x, -1.5, 1.5);
		dir_y = clamp(dir_y, -1.5, 1.5);

		let mut side_x = f64::from(rng.next_below(100)) * 0.01;
		let mut side_y = 1.0 - side_x;
		if rng.next_below(2) == 0 {
			side_x = -side_x;
		}
		if rng.next_below(2) == 0 {
			side_y = -side_y;
		}
		let steps = rng.next_range(30, 50);
		let size = rng.next_range(3, 6);
		let val3 = dig_tunnel(world, rng, val.0, val.1, side_x, side_y, steps, size, false);

		let strength = rng.next_range(10, 20);
		let steps = rng.next_range(5, 10);
		tile_runner(
			world,
			rng,
			val3.0 as i32,
			val3.1 as i32,
			f64::from(strength),
			steps,
			0.0,
			0.0,
			false,
		);
	}
}

/// `Caverer` case 1: a chain of wet (flooded) tunnels.
fn caverer_wet(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let num = rng.next_range(15, 30);
	let mut dir_x = f64::from(rng.next_below(100)) * 0.01;
	let mut dir_y = 1.0 - dir_x;
	if rng.next_below(2) == 0 {
		dir_x = -dir_x;
	}
	if rng.next_below(2) == 0 {
		dir_y = -dir_y;
	}

	let mut val = (f64::from(x), f64::from(y));
	for _ in 0..num {
		let steps = rng.next_range(5, 15);
		let size = rng.next_range(2, 6);
		val = dig_tunnel(world, rng, val.0, val.1, dir_x, dir_y, steps, size, true);

		dir_x += f64::from(rng.next_range(-20, 21)) * 0.1;
		dir_y += f64::from(rng.next_range(-20, 21)) * 0.1;
		dir_x = clamp(dir_x, -1.5, 1.5);
		dir_y = clamp(dir_y, -1.5, 1.5);
	}
}

/// `WorldGen.digTunnel`. The C# `try`/`catch` never throws with these clamped
/// bounds, so the partial-return path is not modelled.
#[allow(clippy::too_many_arguments)]
fn dig_tunnel(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: f64,
	y: f64,
	x_dir: f64,
	y_dir: f64,
	steps: i32,
	size: i32,
	wet: bool,
) -> (f64, f64) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut num = x;
	let mut num2 = y;
	let mut num5 = f64::from(size);
	num = clamp(num, num5 + 1.0, f64::from(max_x) - num5 - 1.0);
	num2 = clamp(num2, num5 + 1.0, f64::from(max_y) - num5 - 1.0);

	let mut num3 = 0.0;
	let mut num4 = 0.0;
	for _ in 0..steps {
		let mut j = (num - num5) as i32;
		while f64::from(j) <= num + num5 {
			let mut k = (num2 - num5) as i32;
			while f64::from(k) <= num2 + num5 {
				// The oracle draws before the bounds check, so this is not
				// short-circuited by an out-of-world `j`/`k`.
				let limit = num5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.005);
				if (f64::from(j) - num).abs() + (f64::from(k) - num2).abs() < limit
					&& j >= 0
					&& j < max_x
					&& k >= 0
					&& k < max_y
				{
					let tile = world
						.tiles
						.get_mut(j, k)
						.expect("digTunnel bounds check keeps the tile in-world");
					tile.active = false;
					if wet {
						tile.liquid = u8::MAX;
						tile.liquid_type = 0;
					}
				}
				k += 1;
			}
			j += 1;
		}

		num5 += f64::from(rng.next_range(-50, 51)) * 0.03;
		if num5 < f64::from(size) * 0.6 {
			num5 = f64::from(size) * 0.6;
		}
		if num5 > f64::from(size * 2) {
			num5 = f64::from(size * 2);
		}
		num3 += f64::from(rng.next_range(-20, 21)) * 0.01;
		num4 += f64::from(rng.next_range(-20, 21)) * 0.01;
		num3 = clamp(num3, -1.0, 1.0);
		num4 = clamp(num4, -1.0, 1.0);
		num += (x_dir + num3) * 0.6;
		num2 += (y_dir + num4) * 0.6;
	}

	(num, num2)
}

/// `WorldGen.TileRunner` for SurfaceCaves' arguments: `addTile = false`,
/// `overRide = true`, `ignoreTileType = -1`, negative type (-1 only) and the
/// caller's speeds.
///
/// shortcut: all strengths here are at most 25, so the `num > 50` chain of
/// extra steps is unreachable and omitted. Extend it if a caller passes a
/// larger strength.
#[allow(clippy::too_many_arguments)]
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	speed_x: f64,
	speed_y: f64,
	no_y_change: bool,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	// The default velocities are drawn even when the speeds override them.
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;
	if speed_x != 0.0 || speed_y != 0.0 {
		vel_x = speed_x;
		vel_y = speed_y;
	}

	// `num3`'s selection draw: the flags that change it are all off.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
		num = strength * (num2 / f64::from(steps));
		num2 -= 1.0;

		let mut num4 = (val_x - num * 0.5) as i32;
		let mut num5 = (val_x + num * 0.5) as i32;
		let mut num6 = (val_y - num * 0.5) as i32;
		let mut num7 = (val_y + num * 0.5) as i32;
		if num4 < 1 {
			num4 = 1;
		}
		if num5 > max_x - 1 {
			num5 = max_x - 1;
		}
		if num6 < 1 {
			num6 = 1;
		}
		if num7 > max_y - 1 {
			num7 = max_y - 1;
		}

		for k in num4..num5 {
			for l in num6..num7 {
				// The frame-important / ignore-tile tests before this draw are
				// false for every tile type earlier passes produce (0, 1, 40
				// and 53), so C# always reaches the distance draw.
				let limit = strength
					* 0.5
					* (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");

				// `type == -1`: sand is kept, everything else is cleared.
				if tile.active && tile.tile_type == SAND {
					continue;
				}
				tile.active = false;
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `!drunkWorldGen` short-circuits its draw, and `num > 50` is false.
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if !no_y_change {
			vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		} else if num < 3.0 {
			// `noYChange` with a non-59 type only clamps; it consumes no draw.
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		}
	}
}

/// `Utils.Clamp`.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
	if value < min {
		min
	} else if value > max {
		max
	} else {
		value
	}
}

#[cfg(test)]
mod tests {
	use super::{avoided, dig_tunnel, tile_runner, SURFACE_CAVES_BEACH_AVOIDANCE};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn filled_world(width: i32, height: i32, from_y: i32) -> World {
		let mut world = World::new(width, height, 123);
		for x in 0..width {
			for y in from_y..height {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 1;
			}
		}
		world
	}

	#[test]
	fn redraw_condition_avoids_beaches_and_the_central_band() {
		assert_eq!(SURFACE_CAVES_BEACH_AVOIDANCE, 340);
		// Beach strips.
		assert!(avoided(100, 4200, 0.45, 0.55, 324, 3855));
		assert!(avoided(3900, 4200, 0.45, 0.55, 324, 3855));
		// Central band, inclusive at neither edge because the comparison is
		// strict.
		assert!(avoided(1891, 4200, 0.45, 0.55, 324, 3855));
		assert!(!avoided(1890, 4200, 0.45, 0.55, 324, 3855));
		assert!(!avoided(2310, 4200, 0.45, 0.55, 324, 3855));
		// The medium-cave upper bound uses the one-ulp-larger literal, so 2394
		// falls inside the band.
		assert!(avoided(2394, 4200, 0.43, 0.570_000_000_000_000_1, 324, 3855));
		assert!(!avoided(2395, 4200, 0.43, 0.570_000_000_000_000_1, 324, 3855));
		// Ordinary interior column.
		assert!(!avoided(1000, 4200, 0.45, 0.55, 324, 3855));
	}

	#[test]
	fn negative_runner_clears_tiles_but_keeps_sand() {
		let mut world = filled_world(40, 40, 0);
		let sand = world.tiles.get_mut(20, 20).unwrap();
		sand.tile_type = 53;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 4, 0.0, 0.0, false);

		let centre = world.tiles.get(20, 20).unwrap();
		assert_eq!(centre.tile_type, 53);
		assert!(centre.active);
		assert!(!world.tiles.get(21, 20).unwrap().active);
	}

	#[test]
	fn no_y_change_runner_still_carves() {
		let mut world = filled_world(40, 40, 0);
		let mut rng = UnifiedRandom::new(9);

		tile_runner(&mut world, &mut rng, 20, 20, 10.0, 8, 0.0, 1.0, true);

		assert!(!world.tiles.get(20, 20).unwrap().active);
	}

	#[test]
	fn dig_tunnel_clears_and_floods() {
		let mut world = filled_world(80, 80, 0);
		let mut rng = UnifiedRandom::new(11);

		dig_tunnel(&mut world, &mut rng, 40.0, 40.0, 0.0, 1.0, 5, 4, true);

		let mut flooded = 0;
		let mut cleared = 0;
		for x in 0..80 {
			for y in 0..80 {
				let tile = world.tiles.get(x, y).unwrap();
				if !tile.active {
					cleared += 1;
					if tile.liquid == u8::MAX {
						flooded += 1;
					}
				}
			}
		}
		assert!(cleared > 0);
		assert_eq!(cleared, flooded);
	}

	#[test]
	fn dig_tunnel_clamps_the_start_inside_the_world() {
		let mut world = filled_world(80, 80, 0);
		let mut rng = UnifiedRandom::new(13);

		let (x, y) = dig_tunnel(&mut world, &mut rng, -100.0, -100.0, 0.0, 0.0, 3, 4, false);

		// The start is clamped to `[size + 1, max - size - 1]`; the random
		// direction wander keeps the returned point near that corner.
		assert!(x > 0.0 && x < 10.0);
		assert!(y > 0.0 && y < 10.0);
	}
}
