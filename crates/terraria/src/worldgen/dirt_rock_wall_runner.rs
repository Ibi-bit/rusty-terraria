//! `DirtRockWallRunner` generation pass.
//!
//! Ports the inline `GenPassNameID.DirtRockWallRunner` callback and
//! `WorldGen.DirtyRockRunner`. Every column draws a random start; if that tile
//! already has dirt wall (`2`), a short random walk repaints dirt walls (`2`)
//! in its path with rock wall (`59`). `Skyblock.denyAllGeneration` is false.

use super::World;
use crate::utilities::UnifiedRandom;

const DIRT_WALL: u16 = 2;
const ROCK_WALL: u16 = 59;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface as i32;

	for _ in 0..max_x {
		let num = rng.next_range(10, max_x - 10);
		let num2 = rng.next_range(10, world_surface);
		if world
			.tiles
			.get(num, num2)
			.expect("DirtRockWallRunner start is inside the world")
			.wall
			== DIRT_WALL
		{
			dirty_rock_runner(world, rng, num, num2);
		}
	}
}

/// `WorldGen.DirtyRockRunner`.
fn dirty_rock_runner(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let num = f64::from(rng.next_range(2, 6));
	let num2 = f64::from(rng.next_range(5, 50));
	let mut num3 = num2;
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;

	while num > 0.0 && num3 > 0.0 {
		let num4 = num * (num3 / num2);
		num3 -= 1.0;
		let mut num5 = (val_x - num4 * 0.5) as i32;
		let mut num6 = (val_x + num4 * 0.5) as i32;
		let mut num7 = (val_y - num4 * 0.5) as i32;
		let mut num8 = (val_y + num4 * 0.5) as i32;
		if num5 < 0 {
			num5 = 0;
		}
		if num6 > max_x {
			num6 = max_x;
		}
		if num7 < 0 {
			num7 = 0;
		}
		if num8 > max_y {
			num8 = max_y;
		}

		for k in num5..num6 {
			for l in num7..num8 {
				let limit = num * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() < limit
					&& world
						.tiles
						.get(k, l)
						.expect("DirtyRockRunner loop bounds are inside the world")
						.wall
						== DIRT_WALL
				{
					world
						.tiles
						.get_mut(k, l)
						.expect("DirtyRockRunner loop bounds are inside the world")
						.wall = ROCK_WALL;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_y > 1.0 {
			vel_y = 1.0;
		}
		if vel_y < -1.0 {
			vel_y = -1.0;
		}
	}
}
