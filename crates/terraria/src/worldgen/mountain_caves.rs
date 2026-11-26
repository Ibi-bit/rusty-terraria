//! Pass 5: `MountainCaves`.
//!
//! Ports the inline `GenPassNameID.MountainCaves` callback and
//! `WorldGen.Mountinater`. Only the normal-seed branches are reachable:
//! `Skyblock.denyAllGeneration`, `SecretSeed.noSurface`,
//! `SecretSeed.surfaceIsDesert` and `remixWorldGen` are false.

use super::World;
use crate::utilities::UnifiedRandom;

/// Tiles whose presence around a candidate surface stops a mountain being
/// placed: sand, hardened sand and sandstone (`Mountinater`'s exclusion set).
fn is_forbidden_surface_tile(tile_type: u16) -> bool {
	matches!(tile_type, 53 | 151 | 274)
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;

	world.gen.num_m_caves = 0;
	let count = (f64::from(max_x) * 0.001) as i32;
	let low = (f64::from(max_x) * 0.25) as i32;
	let high = (f64::from(max_x) * 0.75) as i32;
	let centre_low = max_x / 2 - 90;
	let centre_high = max_x / 2 + 90;
	let retry_limit = max_x / 5;

	for _ in 0..count {
		let mut collisions = 0;
		let mut abandon = false;
		let mut settled = false;
		let mut x = rng.next_range(low, high);
		while !settled {
			settled = true;
			// `!remixWorldGen`: keep the centre band clear of mountains.
			while x > centre_low && x < centre_high {
				x = rng.next_range(low, high);
			}
			for j in 0..world.gen.num_m_caves {
				if (x - world.gen.m_cave_x[j as usize]).abs() < 100 {
					collisions += 1;
					settled = false;
					break;
				}
			}
			if collisions >= retry_limit {
				abandon = true;
				break;
			}
		}

		if abandon {
			continue;
		}

		let mut forbidden = false;
		let mut k = 0;
		while f64::from(k) < world_surface {
			if world
				.tiles
				.get(x, k)
				.expect("mountain cave surface scan is inside the world")
				.active
			{
				if column_has_forbidden_tile(world, x, k) {
					forbidden = true;
				}
				if !forbidden {
					mountinater(world, rng, x, k);
					let index = world.gen.num_m_caves as usize;
					world.gen.m_cave_x[index] = x;
					world.gen.m_cave_y[index] = k;
					world.gen.num_m_caves += 1;
					break;
				}
			}
			k += 1;
		}
	}
}

/// The `num3 ± 50` by `k ± 25` scan that rejects a site sitting on sand.
fn column_has_forbidden_tile(world: &World, x: i32, y: i32) -> bool {
	for l in x - 50..x + 50 {
		for m in y - 25..y + 25 {
			if world.tiles.in_world(l, m, 0) {
				let tile = world
					.tiles
					.get(l, m)
					.expect("InWorld guarantees a tile");
				if tile.active && is_forbidden_surface_tile(tile.tile_type) {
					return true;
				}
			}
		}
	}
	false
}

/// `WorldGen.Mountinater`: a worm that fills inactive tiles with dirt.
fn mountinater(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut num = f64::from(rng.next_range(80, 120));
	let mut thickness = f64::from(rng.next_range(40, 55));
	let mut position_x = f64::from(i);
	let mut position_y = f64::from(j) + thickness / 2.0;
	let mut velocity_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut velocity_y = f64::from(rng.next_range(-20, -10)) * 0.1;

	while num > 0.0 && thickness > 0.0 {
		num -= f64::from(rng.next_range(0, 4));
		thickness -= 1.0;

		let mut num4 = (position_x - num * 0.5) as i32;
		let mut num5 = (position_x + num * 0.5) as i32;
		let mut num6 = (position_y - num * 0.5) as i32;
		let mut num7 = (position_y + num * 0.5) as i32;
		if num4 < 0 {
			num4 = 0;
		}
		if num5 > max_x {
			num5 = max_x;
		}
		if num6 < 0 {
			num6 = 0;
		}
		if num7 > max_y {
			num7 = max_y;
		}

		let num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		for k in num4..num5 {
			for l in num6..num7 {
				let num8 = (f64::from(k) - position_x).abs();
				let num9 = (f64::from(l) - position_y).abs();
				if (num8 * num8 + num9 * num9).sqrt() < num2 * 0.4 {
					let tile = world
						.tiles
						.get_mut(k, l)
						.expect("Mountinater loop bounds are inside the world");
					if !tile.active {
						tile.active = true;
						tile.tile_type = 0;
					}
				}
			}
		}

		position_x += velocity_x;
		position_y += velocity_y;
		velocity_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		velocity_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if velocity_x > 0.5 {
			velocity_x = 0.5;
		}
		if velocity_x < -0.5 {
			velocity_x = -0.5;
		}
		if velocity_y > -0.5 {
			velocity_y = -0.5;
		}
		if velocity_y < -1.5 {
			velocity_y = -1.5;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{apply_pass, column_has_forbidden_tile, is_forbidden_surface_tile, mountinater};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn recognises_the_forbidden_surface_tiles() {
		for tile_type in [53, 151, 274] {
			assert!(is_forbidden_surface_tile(tile_type));
		}
		assert!(!is_forbidden_surface_tile(0));
		assert!(!is_forbidden_surface_tile(1));
	}

	#[test]
	fn forbidden_scan_is_limited_to_the_world() {
		let mut world = World::new(40, 40, 123);
		let tile = world.tiles.get_mut(39, 39).unwrap();
		tile.active = true;
		tile.tile_type = 53;

		// The scan skips the out-of-world part of its rectangle, so the corner
		// sand is only seen by the site whose scan reaches it.
		assert!(!column_has_forbidden_tile(&world, 10, 10));
		assert!(column_has_forbidden_tile(&world, 25, 25));
	}

	#[test]
	fn mountinater_fills_only_inactive_tiles() {
		let mut world = World::new(200, 200, 123);
		let existing = world.tiles.get_mut(100, 100).unwrap();
		existing.active = true;
		existing.tile_type = 1;
		let mut rng = UnifiedRandom::new(7);

		mountinater(&mut world, &mut rng, 100, 100);

		// The pre-existing stone is never overwritten.
		let tile = world.tiles.get(100, 100).unwrap();
		assert_eq!(tile.tile_type, 1);
		assert!(tile.active);

		let filled = (0..200)
			.flat_map(|x| (0..200).map(move |y| (x, y)))
			.filter(|&(x, y)| (x, y) != (100, 100))
			.filter(|&(x, y)| {
				let tile = world.tiles.get(x, y).unwrap();
				tile.active && tile.tile_type == 0
			})
			.count();
		assert!(filled > 0);
	}

	#[test]
	fn pass_records_mountains_on_active_surface_tiles() {
		let mut world = World::new(1000, 300, 114_480_9147);
		world.main_world_surface = 50.0;
		for x in 0..1000 {
			let tile = world.tiles.get_mut(x, 40).unwrap();
			tile.active = true;
			tile.tile_type = 1;
		}
		let mut rng = UnifiedRandom::new(114_480_9147);

		apply_pass(&mut world, &mut rng);

		assert_eq!(world.gen.num_m_caves, 1);
		let x = world.gen.m_cave_x[0];
		let y = world.gen.m_cave_y[0];
		assert!((250..750).contains(&x));
		assert!((40..50).contains(&y));
		assert!(world.tiles.get(x, y).unwrap().active);
	}
}
