//! Pass 37: `MountainCaveOpenings` (the `"Mountain Caves"` pass).
//!
//! Ports the normal-seed inline `GenPassNameID.MountainCaveOpenings` callback
//! plus `WorldGen.CaveOpenater` and `WorldGen.Cavinator`. `Skyblock.denyAllGeneration`
//! is false, so every recorded mountain cave is opened.

use super::World;
use crate::utilities::UnifiedRandom;

/// `TileID.Sets.CanBeClearedDuringGeneration`.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400
			| 401
			| 397
			| 398
			| 399
			| 404
			| 368
			| 367
			| 41
			| 43
			| 44
			| 481
			| 482
			| 483
			| 226
			| 237
	)
}

/// `Main.tileDungeon`.
fn tile_dungeon(tile_type: u16) -> bool {
	matches!(tile_type, 41 | 43 | 44 | 677 | 678 | 679)
}

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	for index in 0..world.gen.num_m_caves {
		let i = world.gen.m_cave_x[index as usize];
		let j = world.gen.m_cave_y[index as usize];
		cave_openater(world, rng, i, j);
		let steps = rng.next_range(40, 50);
		cavinator(world, rng, i, j, steps);
	}
}

/// `WorldGen.CaveOpenater`: a short worm that clears surface tiles above a
/// mountain cave, stopping at walls and generation-protected tiles.
fn cave_openater(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let num = f64::from(rng.next_range(7, 12));
	let mut num3 = 1;
	if rng.next_below(2) == 0 {
		num3 = -1;
	}
	if rng.next_below(10) != 0 {
		num3 = if i < max_x / 2 { 1 } else { -1 };
	}
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut num4 = 100;
	let mut val2_x = f64::from(num3);
	let mut val2_y = 0.0;

	while num4 > 0 {
		let tile = world
			.tiles
			.get(val_x as i32, val_y as i32)
			.expect("CaveOpenater start point is inside the world");
		if tile.wall == 0 || (tile.active && !can_be_cleared(tile.tile_type)) {
			num4 = 0;
		}
		num4 -= 1;

		let mut num5 = (val_x - num * 0.5) as i32;
		let mut num6 = (val_x + num * 0.5) as i32;
		let mut num7 = (val_y - num * 0.5) as i32;
		let mut num8 = (val_y + num * 0.5) as i32;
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

		let num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		for k in num5..num6 {
			for l in num7..num8 {
				let num9 = (f64::from(k) - val_x).abs();
				let num10 = (f64::from(l) - val_y).abs();
				if (num9 * num9 + num10 * num10).sqrt() < num2 * 0.4
					&& can_be_cleared(
						world
							.tiles
							.get(k, l)
							.expect("CaveOpenater loop bounds are inside the world")
							.tile_type,
					)
				{
					world
						.tiles
						.get_mut(k, l)
						.expect("CaveOpenater loop bounds are inside the world")
						.active = false;
				}
			}
		}

		val_x += val2_x;
		val_y += val2_y;
		val2_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		val2_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if val2_x > f64::from(num3) + 0.5 {
			val2_x = f64::from(num3) + 0.5;
		}
		if val2_x < f64::from(num3) - 0.5 {
			val2_x = f64::from(num3) - 0.5;
		}
		if val2_y > 0.0 {
			val2_y = 0.0;
		}
		if val2_y < -0.5 {
			val2_y = -0.5;
		}
	}
}

/// `WorldGen.Cavinator`: a downward worm that clears a cave under an opening,
/// recursively continuing while it is still above `Main.rockLayer + 50`.
fn cavinator(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, steps: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let num = f64::from(rng.next_range(7, 15));
	let mut num3 = 1;
	if rng.next_below(2) == 0 {
		num3 = -1;
	}
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut num4 = rng.next_range(20, 40);
	let mut val2_x = f64::from(num3);
	let mut val2_y = f64::from(rng.next_range(10, 20)) * 0.01;

	while num4 > 0 {
		num4 -= 1;

		let mut num5 = (val_x - num * 0.5) as i32;
		let mut num6 = (val_x + num * 0.5) as i32;
		let mut num7 = (val_y - num * 0.5) as i32;
		let mut num8 = (val_y + num * 0.5) as i32;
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

		let num2 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		for k in num5..num6 {
			for l in num7..num8 {
				let num9 = (f64::from(k) - val_x).abs();
				let num10 = (f64::from(l) - val_y).abs();
				if (num9 * num9 + num10 * num10).sqrt() < num2 * 0.4 {
					let tile = *world
						.tiles
						.get(k, l)
						.expect("Cavinator loop bounds are inside the world");
					if (tile.active && tile_dungeon(tile.tile_type))
						|| wall_dungeon(tile.wall)
					{
						num4 = 0;
						break;
					}
					if tile.active && (!can_be_cleared(tile.tile_type) || tile.tile_type == 53) {
						continue;
					}
					world
						.tiles
						.get_mut(k, l)
						.expect("Cavinator loop bounds are inside the world")
						.active = false;
				}
				if num4 <= 0 {
					break;
				}
			}
			if num4 <= 0 {
				break;
			}
		}

		val_x += val2_x;
		val_y += val2_y;
		val2_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		val2_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if val2_x > f64::from(num3) + 0.5 {
			val2_x = f64::from(num3) + 0.5;
		}
		if val2_x < f64::from(num3) - 0.5 {
			val2_x = f64::from(num3) - 0.5;
		}
		if val2_y > 2.0 {
			val2_y = 2.0;
		}
		if val2_y < 0.0 {
			val2_y = 0.0;
		}
	}

	if steps > 0 && f64::from(val_y as i32) < world.main_rock_layer + 50.0 {
		cavinator(world, rng, val_x as i32, val_y as i32, steps - 1);
	}
}
