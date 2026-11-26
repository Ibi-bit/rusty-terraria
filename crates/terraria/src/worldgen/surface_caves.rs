//! Pass 13: `SurfaceCaves`.
//!
//! Ports the inline `GenPassNameID.SurfaceCaves` callback, the negative-type
//! branch of `WorldGen.TileRunner`, and `WorldGen.Caverer`/`digTunnel`. Only
//! the normal-seed branches are reachable: `Skyblock.denyAllGeneration`,
//! `SecretSeed.noSurface` and `remixWorldGen` are false.

use super::World;
use crate::utilities::UnifiedRandom;

const SAND: u16 = 53;
/// `GenVars.surfaceCavesBeachAvoidance2` (`beachSandRandomCenter + 20`).
const SURFACE_CAVES_BEACH_AVOIDANCE2: i32 = 340;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface_high = world.gen.world_surface_high;
	let left_beach_end = world.gen.left_beach_end;
	let right_beach_start = world.gen.right_beach_start;

	let count = (f64::from(max_x) * 0.002) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, left_beach_end, right_beach_start, 0.45, 0.55) {
			x = rng.next_range(0, max_x);
		}
		for y in 0.. {
			if f64::from(y) >= world_surface_high {
				break;
			}
			if world
				.tiles
				.get(x, y)
				.expect("surface cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(3, 6);
				let steps = rng.next_range(5, 50);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				caver_tile_runner(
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
		}
	}

	let count = (f64::from(max_x) * 0.0007) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, left_beach_end, right_beach_start, 0.43, 0.5700000000000001)
		{
			x = rng.next_range(0, max_x);
		}
		for y in 0.. {
			if f64::from(y) >= world_surface_high {
				break;
			}
			if world
				.tiles
				.get(x, y)
				.expect("surface cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(10, 15);
				let steps = rng.next_range(50, 130);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				caver_tile_runner(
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
		}
	}

	let count = (f64::from(max_x) * 0.0003) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, left_beach_end, right_beach_start, 0.4, 0.6) {
			x = rng.next_range(0, max_x);
		}
		for y in 0.. {
			if f64::from(y) >= world_surface_high {
				break;
			}
			if world
				.tiles
				.get(x, y)
				.expect("surface cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(12, 25);
				let steps = rng.next_range(150, 500);
				let speed_x = f64::from(rng.next_range(-10, 11)) * 0.1;
				caver_tile_runner(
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
				caver_tile_runner(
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
				caver_tile_runner(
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
		}
	}

	let count = (f64::from(max_x) * 0.0004) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		while avoided(x, max_x, left_beach_end, right_beach_start, 0.4, 0.6) {
			x = rng.next_range(0, max_x);
		}
		for y in 0.. {
			if f64::from(y) >= world_surface_high {
				break;
			}
			if world
				.tiles
				.get(x, y)
				.expect("surface cave scan stays inside the world")
				.active
			{
				let strength = rng.next_range(7, 12);
				let steps = rng.next_range(150, 250);
				caver_tile_runner(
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
		}
	}

	let count = (5.0 * (f64::from(max_x) / 4200.0)) as i32;
	for _ in 0..count {
		let mut from = world.main_rock_layer as i32;
		let to = max_y - 400;
		if from >= to {
			from = to - 1;
		}
		let x = rng.next_range(
			SURFACE_CAVES_BEACH_AVOIDANCE2,
			max_x - SURFACE_CAVES_BEACH_AVOIDANCE2,
		);
		let y = rng.next_range(from, to);
		caverer(world, rng, x, y);
	}
}

/// The `SurfaceCaves` redraw condition: the central band plus the beach strips.
fn avoided(
	x: i32,
	max_x: i32,
	left_beach_end: i32,
	right_beach_start: i32,
	low: f64,
	high: f64,
) -> bool {
	let xf = f64::from(x);
	let max_xf = f64::from(max_x);
	(xf > max_xf * low && xf < max_xf * high)
		|| x < left_beach_end + 20
		|| x > right_beach_start - 20
}

/// `WorldGen.TileRunner` for the `SurfaceCaves` arguments: `type = -1`,
/// `addTile = false`, `overRide = true` and `ignoreTileType = -1`.
///
/// shortcut: these calls pass strengths up to 24, so the `num > 50` chain of
/// extra steps is unreachable and omitted. Extend it when a pass passes a
/// larger strength.
fn caver_tile_runner(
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
				// false for every tile type this pass reaches (0, 1, 2, 23, 40,
				// 53), so C# always reaches the distance draw.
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
				// `type < 0`: sand is never carved, everything else is cleared
				// without changing its type or liquid.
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
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		}
	}
}

/// `WorldGen.Caverer`: a junction of two tunnels, or a wet tunnel with a side
/// branch carved by `TileRunner`.
fn caverer(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	match rng.next_below(2) {
		0 => {
			let count = rng.next_range(7, 9);
			let mut dir_x = f64::from(rng.next_below(100)) * 0.01;
			let mut dir_y = 1.0 - dir_x;
			if rng.next_below(2) == 0 {
				dir_x = -dir_x;
			}
			if rng.next_below(2) == 0 {
				dir_y = -dir_y;
			}
			let mut pos = (f64::from(x), f64::from(y));
			for _ in 0..count {
				let steps = rng.next_range(6, 20);
				let size = rng.next_range(4, 9);
				pos = dig_tunnel(
					world, rng, pos.0, pos.1, dir_x, dir_y, steps, size, false,
				);
				dir_x += f64::from(rng.next_range(-20, 21)) * 0.1;
				dir_y += f64::from(rng.next_range(-20, 21)) * 0.1;
				dir_x = dir_x.clamp(-1.5, 1.5);
				dir_y = dir_y.clamp(-1.5, 1.5);

				let mut branch_x = f64::from(rng.next_below(100)) * 0.01;
				let mut branch_y = 1.0 - branch_x;
				if rng.next_below(2) == 0 {
					branch_x = -branch_x;
				}
				if rng.next_below(2) == 0 {
					branch_y = -branch_y;
				}
				let steps = rng.next_range(30, 50);
				let size = rng.next_range(3, 6);
				let end = dig_tunnel(
					world, rng, pos.0, pos.1, branch_x, branch_y, steps, size, false,
				);
				let strength = rng.next_range(10, 20);
				let steps = rng.next_range(5, 10);
				caver_tile_runner(
					world,
					rng,
					end.0 as i32,
					end.1 as i32,
					f64::from(strength),
					steps,
					0.0,
					0.0,
					false,
				);
			}
		}
		_ => {
			let count = rng.next_range(15, 30);
			let mut dir_x = f64::from(rng.next_below(100)) * 0.01;
			let mut dir_y = 1.0 - dir_x;
			if rng.next_below(2) == 0 {
				dir_x = -dir_x;
			}
			if rng.next_below(2) == 0 {
				dir_y = -dir_y;
			}
			let mut pos = (f64::from(x), f64::from(y));
			for _ in 0..count {
				let steps = rng.next_range(5, 15);
				let size = rng.next_range(2, 6);
				pos = dig_tunnel(
					world, rng, pos.0, pos.1, dir_x, dir_y, steps, size, true,
				);
				dir_x += f64::from(rng.next_range(-20, 21)) * 0.1;
				dir_y += f64::from(rng.next_range(-20, 21)) * 0.1;
				dir_x = dir_x.clamp(-1.5, 1.5);
				dir_y = dir_y.clamp(-1.5, 1.5);
			}
		}
	}
}

/// `WorldGen.digTunnel`. The RNG draw happens before the bounds check, so it
/// is consumed for every cell of the (possibly out-of-world) box.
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
	let mut num3 = 0.0;
	let mut num4 = 0.0;
	let mut num5 = f64::from(size);
	let fmax_x = f64::from(max_x);
	let fmax_y = f64::from(max_y);
	if num > fmax_x - num5 - 1.0 {
		num = fmax_x - num5 - 1.0;
	}
	if num < num5 + 1.0 {
		num = num5 + 1.0;
	}
	if num2 > fmax_y - num5 - 1.0 {
		num2 = fmax_y - num5 - 1.0;
	}
	if num2 < num5 + 1.0 {
		num2 = num5 + 1.0;
	}

	for _ in 0..steps {
		let j_start = (num - num5) as i32;
		let j_end = (num + num5) as i32;
		let k_start = (num2 - num5) as i32;
		let k_end = (num2 + num5) as i32;
		for j in j_start..=j_end {
			for k in k_start..=k_end {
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
						.expect("InWorld checks keep the tile inside the grid");
					tile.active = false;
					if wet {
						tile.liquid = u8::MAX;
					}
				}
			}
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
		num3 = num3.clamp(-1.0, 1.0);
		num4 = num4.clamp(-1.0, 1.0);
		num += (x_dir + num3) * 0.6;
		num2 += (y_dir + num4) * 0.6;
	}

	(num, num2)
}

#[cfg(test)]
mod tests {
	use super::{avoided, caver_tile_runner, dig_tunnel};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	const SAND: u16 = 53;
	const STONE: u16 = 1;

	#[test]
	fn redraw_condition_matches_each_band() {
		assert!(avoided(2000, 4200, 300, 3900, 0.45, 0.55));
		assert!(!avoided(1890, 4200, 300, 3900, 0.45, 0.55));
		assert!(avoided(1890, 4200, 300, 3900, 0.43, 0.5700000000000001));
		// Beach strips use `leftBeachEnd + 20` and `rightBeachStart - 20`.
		assert!(avoided(319, 4200, 300, 3900, 0.45, 0.55));
		assert!(avoided(3881, 4200, 300, 3900, 0.45, 0.55));
		assert!(!avoided(320, 4200, 300, 3900, 0.45, 0.55));
	}

	#[test]
	fn tile_runner_clears_tiles_but_never_sand() {
		let mut world = World::new(40, 40, 1);
		let stone = world.tiles.get_mut(20, 20).unwrap();
		stone.active = true;
		stone.tile_type = STONE;
		let sand = world.tiles.get_mut(20, 21).unwrap();
		sand.active = true;
		sand.tile_type = SAND;
		let mut rng = UnifiedRandom::new(7);

		caver_tile_runner(&mut world, &mut rng, 20, 20, 6.0, 2, 0.0, 1.0, false);

		assert!(!world.tiles.get(20, 20).unwrap().active);
		assert!(world.tiles.get(20, 21).unwrap().active);
	}

	#[test]
	fn wet_tunnel_floods_and_dry_tunnel_does_not() {
		for wet in [false, true] {
			let mut world = World::new(60, 60, 1);
			for x in 0..60 {
				for y in 0..60 {
					let tile = world.tiles.get_mut(x, y).unwrap();
					tile.active = true;
					tile.tile_type = STONE;
				}
			}
			let mut rng = UnifiedRandom::new(3);
			let (end_x, end_y) =
				dig_tunnel(&mut world, &mut rng, 30.0, 30.0, 0.0, 0.0, 2, 4, wet);
			assert!(end_x.is_finite() && end_y.is_finite());
			let flooded = (0..60)
				.flat_map(|x| (0..60).map(move |y| (x, y)))
				.filter(|&(x, y)| world.tiles.get(x, y).unwrap().liquid == u8::MAX)
				.count();
			if wet {
				assert!(flooded > 0);
			} else {
				assert_eq!(flooded, 0);
			}
			let cleared = (0..60)
				.flat_map(|x| (0..60).map(move |y| (x, y)))
				.filter(|&(x, y)| !world.tiles.get(x, y).unwrap().active)
				.count();
			assert!(cleared > 0);
		}
	}

	#[test]
	fn no_y_change_skips_the_vertical_draw_when_strength_stays_above_three() {
		// `noYChange` with `num >= 3` takes neither the draw nor the clamp, so
		// it must leave the stream ahead of the normal branch.
		let mut world = World::new(40, 40, 1);
		let mut rng_a = UnifiedRandom::new(11);
		let mut rng_b = UnifiedRandom::new(11);
		caver_tile_runner(&mut world, &mut rng_a, 20, 20, 8.0, 1, 0.0, 1.0, false);
		caver_tile_runner(&mut world, &mut rng_b, 20, 20, 8.0, 1, 0.0, 1.0, true);
		assert_ne!(rng_a.peek(), rng_b.peek());
	}
}
