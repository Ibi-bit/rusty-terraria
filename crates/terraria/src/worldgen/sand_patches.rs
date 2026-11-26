//! Pass 3: `SandPatches`.
//!
//! Ports the inline `GenPassNameID.SandPatches` callback and the
//! `WorldGen.TileRunner` path it uses. Only the normal-seed branches are
//! reachable: `remixWorldGen`, `drunkWorldGen`, `getGoodWorldGen`,
//! `notTheBees` and `dontStarveWorldGen` are false, and `GenVars.mudWall` is
//! false.
//!
//! The pass only changes `Tile.type`: `TileRunner` is called with
//! `addTile = false`, so inactive tiles below the surface get type 53 as well.

use super::World;
use crate::utilities::UnifiedRandom;

const SAND: u16 = 53;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;
	let surface_y = world_surface as i32;
	let rock_y = rock_layer as i32;

	let count = (f64::from(max_x) * 0.013) as i32;
	for _ in 0..count {
		let mut x = rng.next_range(0, max_x);
		let mut y = rng.next_range(surface_y, rock_y);
		while f64::from(x) > f64::from(max_x) * 0.46
			&& f64::from(x) < f64::from(max_x) * 0.54
			&& f64::from(y) < world_surface + 150.0
		{
			x = rng.next_range(0, max_x);
			y = rng.next_range(surface_y, rock_y);
		}

		let strength = f64::from(rng.next_range(15, 70));
		let steps = rng.next_range(20, 130);
		tile_runner(world, rng, x, y, strength, steps);
	}
}

/// `WorldGen.TileRunner` for the arguments `SandPatches` uses: `type = 53`,
/// `addTile = false`, zero speeds, `noYChange = false`, `overRide = true` and
/// `ignoreTileType = -1`.
///
/// shortcut: only strengths up to 69 occur here, so the `num > 100` chain of
/// extra steps is unreachable and omitted. Extend it when a pass passes a
/// larger strength.
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;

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
				// false for every tile type passes 0-2 produce, so C# always
				// reaches the distance draw.
				let limit = strength
					* 0.5
					* (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				// `flag4` can only be true for an already-53 tile above
				// `Main.worldSurface`, where writing 53 again is a no-op.
				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");
				tile.tile_type = SAND;
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `!drunkWorldGen`, so the extra-step block only checks `num > 50`.
		if num > 50.0 {
			val_x += vel_x;
			val_y += vel_y;
			num2 -= 1.0;
			vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
			vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		}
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
	use super::tile_runner;
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn runner_writes_sand_without_activating_tiles() {
		let mut world = World::new(30, 30, 123);
		world.main_world_surface = 5.0;
		world.main_rock_layer = 25.0;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 15, 15, 5.0, 3);

		let centre = world.tiles.get(15, 15).unwrap();
		assert_eq!(centre.tile_type, 53);
		// `addTile` is false, so an air tile stays air.
		assert!(!centre.active);
		// A tile outside the strength radius is untouched.
		assert_eq!(world.tiles.get(0, 0).unwrap().tile_type, 0);
	}

	#[test]
	fn runner_clamps_loop_bounds_at_world_edges() {
		let mut world = World::new(30, 30, 123);
		world.main_world_surface = 5.0;
		world.main_rock_layer = 25.0;
		let mut rng = UnifiedRandom::new(9);

		// Starts at the clamped minimum and would otherwise reach y == 0.
		tile_runner(&mut world, &mut rng, 1, 1, 10.0, 1);

		assert_eq!(world.tiles.get(1, 1).unwrap().tile_type, 53);
	}
}
