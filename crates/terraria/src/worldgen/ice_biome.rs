//! Pass 15: `IceBiome`.
//!
//! Ports the inline `GenPassNameID.IceBiome` callback. It records the snow
//! column edges for later passes and converts dirt/stone to snow and ice down
//! to the lava line, with a deeper flooded-snow branch below it. Only the
//! normal-seed branches are reachable: `Skyblock.denyAllGeneration` and
//! `remixWorldGen` are false.

use super::World;
use crate::utilities::UnifiedRandom;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	world.gen.snow_top = world.main_world_surface as i32;
	let num = world.gen.lava_line - rng.next_range(160, 200);
	let num2 = world.gen.lava_line;

	let mut num3 = world.gen.snow_origin_left;
	let mut num4 = world.gen.snow_origin_right;
	let mut num5 = 10;

	for i in 0..=num2 - 140 {
		num3 += rng.next_range(-4, 4);
		num4 += rng.next_range(-3, 5);
		if i > 0 {
			// C# integer division truncates toward zero.
			num3 = (num3 + world.gen.snow_min_x[i as usize - 1]) / 2;
			num4 = (num4 + world.gen.snow_max_x[i as usize - 1]) / 2;
		}
		if world.gen.dungeon_side_right {
			if rng.next_below(4) == 0 {
				num3 += 1;
				num4 += 1;
			}
		} else if rng.next_below(4) == 0 {
			num3 -= 1;
			num4 -= 1;
		}
		world.gen.snow_min_x[i as usize] = num3;
		world.gen.snow_max_x[i as usize] = num4;

		for j in num3..num4 {
			if i < num {
				if world
					.tiles
					.get(j, i)
					.expect("ice biome column stays inside the world")
					.wall
					== 2
				{
					world
						.tiles
						.get_mut(j, i)
						.expect("ice biome column stays inside the world")
						.wall = 40;
				}
				let tile = world
					.tiles
					.get_mut(j, i)
					.expect("ice biome column stays inside the world");
				match tile.tile_type {
					0 | 2 | 23 | 40 | 53 => tile.tile_type = 147,
					1 => tile.tile_type = 161,
					_ => {}
				}
			} else {
				num5 += rng.next_range(-3, 4);
				if rng.next_below(3) == 0 {
					num5 += rng.next_range(-4, 5);
					if rng.next_below(3) == 0 {
						num5 += rng.next_range(-6, 7);
					}
				}
				if num5 < 0 {
					num5 = rng.next_below(3);
				} else if num5 > 50 {
					num5 = 50 - rng.next_below(3);
				}

				for k in i..i + num5 {
					if world
						.tiles
						.get(j, k)
						.expect("ice biome depth stays inside the world")
						.wall
						== 2
					{
						world
							.tiles
							.get_mut(j, k)
							.expect("ice biome depth stays inside the world")
							.wall = 40;
					}
					let tile = world
						.tiles
						.get_mut(j, k)
						.expect("ice biome depth stays inside the world");
					match tile.tile_type {
						0 | 2 | 23 | 40 | 53 => tile.tile_type = 147,
						1 => tile.tile_type = 161,
						_ => {}
					}
				}
			}
		}

		if world.gen.snow_bottom < i {
			world.gen.snow_bottom = i;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::apply_pass;
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn world_with_snow(lava_line: i32) -> World {
		let mut world = World::new(2000, 800, 1);
		world.main_world_surface = 10.0;
		world.gen.lava_line = lava_line;
		world.gen.snow_origin_left = 900;
		world.gen.snow_origin_right = 1100;
		world
	}

	#[test]
	fn converts_dirt_to_snow_and_stone_to_ice() {
		let mut world = world_with_snow(500);
		for x in 980..1020 {
			for y in 20..80 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 1;
			}
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		assert_eq!(world.gen.snow_top, 10);
		let mut snow = 0;
		let mut ice = 0;
		for x in 0..2000 {
			for y in 0..400 {
				match world.tiles.get(x, y).unwrap().tile_type {
					147 => snow += 1,
					161 => ice += 1,
					_ => {}
				}
			}
		}
		assert!(snow > 0);
		assert!(ice > 0);
	}

	#[test]
	fn converts_snow_wall_two_to_ice_wall_in_the_recorded_columns() {
		let mut world = world_with_snow(500);
		for x in 0..2000 {
			for y in 0..800 {
				world.tiles.get_mut(x, y).unwrap().wall = 2;
			}
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		// Row 0 is above `num` for every seed, so the whole recorded band was
		// converted by the shallow branch.
		for x in world.gen.snow_min_x[0]..world.gen.snow_max_x[0] {
			assert_eq!(world.tiles.get(x, 0).unwrap().wall, 40, "({x}, 0)");
		}
		// The deeper branch converts all of its non-empty rows.
		let converted = (0..2000)
			.flat_map(|x| (0..800).map(move |y| (x, y)))
			.filter(|&(x, y)| world.tiles.get(x, y).unwrap().wall == 40)
			.count();
		assert!(converted > 0);
	}

	#[test]
	fn dungeon_side_picks_the_opposite_drift_direction() {
		let mut left = world_with_snow(500);
		let mut right = world_with_snow(500);
		right.gen.dungeon_side_right = true;
		apply_pass(&mut left, &mut UnifiedRandom::new(7));
		apply_pass(&mut right, &mut UnifiedRandom::new(7));

		assert_ne!(left.gen.snow_min_x, right.gen.snow_min_x);
	}
}
