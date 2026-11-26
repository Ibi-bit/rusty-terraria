//! Pass 27: `Webs` (the 28th pass).
//!
//! Ports the inline `GenPassNameID.Webs` callback and the
//! `WorldGen.TileRunner` calls it makes: web (`51`), `addTile = true`,
//! `speedX = ±1`, `speedY = -1.0`, `noYChange = false`, `overRide = false`.
//!
//! Only the normal-seed branches are reachable: `Skyblock.denyAllGeneration`,
//! `drunkWorldGen`, `remixWorldGen`, `getGoodWorldGen`, `notTheBees` and
//! `GenVars.mudWall` are false. `overRide = false` keeps `flag4` false, so the
//! tile type is always written for every cell that survives the distance draw.
//! `addTile = true` then activates the tile and clears its liquid. `ClearSlope`
//! is a no-op here (slopes are all zero and the tile hash ignores them).

use super::World;
use crate::utilities::UnifiedRandom;

const WEB: u16 = 51;

/// `Main.tileFrameImportant && !Main.tileCut` for the tile types that exist
/// before this pass. Webs (`51`) are `tileCut`, so web tiles placed earlier in
/// this pass are not skipped.
const FRAME_IMPORTANT: [u16; 3] = [165, 187, 751];

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let world_surface_low = world.gen.world_surface_low as i32;
	let world_surface_high = world.gen.world_surface_high as i32;
	let num_m_caves = world.gen.num_m_caves;

	// `(int)((double)(Main.maxTilesX * Main.maxTilesY) * 0.0006)`.
	let count = (f64::from(max_x * max_y) * 0.0006) as i32;
	for i in 0..count {
		let mut j = rng.next_range(20, max_x - 20);
		let mut num = rng.next_range(world_surface_high, max_y - 20);
		if i < num_m_caves {
			j = world.gen.m_cave_x[i as usize];
			num = world.gen.m_cave_y[i as usize];
		}

		let tile = world
			.tiles
			.get(j, num)
			.expect("web start point is inside the world");
		if !tile.active && (f64::from(num) > world_surface || tile.wall > 0) {
			// Walk up to the first solid tile.
			while !world
				.tiles
				.get(j, num)
				.expect("web scan stays inside the world")
				.active
				&& num > world_surface_low
			{
				num -= 1;
			}
			num += 1;

			let mut num2 = 1;
			if rng.next_below(2) == 0 {
				num2 = -1;
			}

			// Walk sideways to the first solid tile or the world margin.
			loop {
				let tile = world
					.tiles
					.get(j, num)
					.expect("web scan stays inside the world");
				if tile.active || j <= 10 || j >= max_x - 10 {
					break;
				}
				j += num2;
			}
			j -= num2;

			let tile = world
				.tiles
				.get(j, num)
				.expect("web scan stays inside the world");
			if f64::from(num) > world_surface || tile.wall > 0 {
				let strength = f64::from(rng.next_range(4, 11));
				let steps = rng.next_range(2, 4);
				tile_runner(world, rng, j, num, strength, steps, f64::from(num2));
			}
		}
	}
}

/// `WorldGen.TileRunner` for the web call above.
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	speed_x: f64,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);

	// Both velocity draws happen even though the explicit speed overwrites them.
	let _ = rng.next_range(-10, 11);
	let _ = rng.next_range(-10, 11);
	// `speedX != 0 || speedY != 0` for every call this pass makes.
	let mut vel_x = speed_x;
	let mut vel_y = -1.0;

	// `num3`'s selection draw: all of its flags are off.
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
				let tile = world
					.tiles
					.get(k, l)
					.expect("TileRunner loop bounds are inside the world");

				// Frame-important, non-cut tiles are skipped before the
				// distance draw, so they consume no RNG.
				if tile.active && FRAME_IMPORTANT.contains(&tile.tile_type) {
					continue;
				}

				let limit = strength * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				// `overRide` is false, so `flag4` stays false and the type is
				// always replaced; `addTile` then activates the tile.
				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");
				tile.tile_type = WEB;
				tile.active = true;
				tile.liquid = 0;
				tile.liquid_type = 0;
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `num > 50` is false for webs, so the extra-step chain never runs.
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		// `noYChange` is false.
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_y > 1.0 {
			vel_y = 1.0;
		}
		if vel_y < -1.0 {
			vel_y = -1.0;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{tile_runner, WEB};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn places_active_webs_and_clears_liquid() {
		let mut world = World::new(40, 40, 123);
		let tile = world.tiles.get_mut(20, 20).unwrap();
		tile.liquid = 200;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 4, 1.0);

		let tile = world.tiles.get(20, 20).unwrap();
		assert_eq!(tile.tile_type, WEB);
		assert!(tile.active);
		assert_eq!(tile.liquid, 0);
	}

	#[test]
	fn frame_important_tiles_are_skipped() {
		let mut world = World::new(40, 40, 123);
		for (x, tile_type) in [(19, 165), (20, 187), (21, 751)] {
			let tile = world.tiles.get_mut(x, 20).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 2, 1.0);

		assert_eq!(world.tiles.get(19, 20).unwrap().tile_type, 165);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 187);
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 751);
	}

	#[test]
	fn explicit_speed_still_consumes_both_velocity_draws() {
		// With `strength = 0` the runner never enters its loop, so it consumes
		// exactly the two velocity draws and the `num3` selection draw.
		let mut world = World::new(40, 40, 123);
		let mut runner = UnifiedRandom::new(7);
		tile_runner(&mut world, &mut runner, 20, 20, 0.0, 4, -1.0);

		let mut expected = UnifiedRandom::new(7);
		expected.next_range(-10, 11);
		expected.next_range(-10, 11);
		expected.next_below(4);

		assert_eq!(runner.next(), expected.next());
	}
}
