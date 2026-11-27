//! Pass 52: `ShellPilesMarblePilesAndSpikePits` (the 53rd pass).
//!
//! Only the normal-seed `notTheBees` branch runs: `dontStarveWorldGen`,
//! `noTrapsAndForTheWorthyNoCelebration`, `Skyblock.denyAllGeneration` and
//! `SecretSeed.noSurface` are off. Ports the inline callback and
//! `WorldGen.ShellPile`.
//!
//! `isGeneratingOrLoadingWorld` is true, so `SquareTileFrame` is skipped; it
//! only writes frame data the tile hash does not contain. The frame fields are
//! still written because `SolidTile` reads slope and half-brick.

use super::World;
use crate::placement;
use crate::utilities::UnifiedRandom;

const SAND: u16 = 53;
const SHELLS: u16 = 495;
const SMOOTH_SAND: u16 = 397;

/// `WorldGen.ShellPile`.
fn shell_pile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}

	let mut num = y;
	while !placement::solid_tile(&world.tiles, x, num) {
		num += 1;
		if f64::from(num) > world.main_world_surface {
			return false;
		}
	}
	if world.tiles.get(x, num).is_none_or(|tile| tile.tile_type != SAND) {
		return false;
	}
	if world.tiles.get(x, num).is_none_or(|tile| tile.wall > 0) {
		return false;
	}
	num -= 1;

	let mut val_x = f64::from(x);
	let mut val_y = f64::from(num);
	let mut val2_x = rng.next_double() * 0.6 - 0.3;
	let mut val2_y = rng.next_double() * 0.5 + 0.5;
	let mut num2 = f64::from(rng.next_range(2, 4));
	if rng.next_below(10) == 0 {
		num2 += 1.0;
	}
	let mut num3 = rng.next_range(3, 6);
	while num3 > 0 {
		num3 -= 1;
		let radius = (num2 as i32) * 4;
		let mut i = x - radius;
		while f64::from(i) <= f64::from(x) + num2 * 4.0 {
			let mut num4 = num + radius;
			while f64::from(num4) > f64::from(num) - num2 * 4.0 {
				let num5 = num2 * f64::from(rng.next_range(70, 91)) * 0.01;
				let mut dx = val_x - f64::from(i);
				let dy = val_y - f64::from(num4);
				dx *= 0.6;
				if (dx * dx + dy * dy).sqrt() < num5 {
					if num4 <= num + 1 || rng.next_below(6) == 0 {
						set_tile(world, i, num4, SHELLS);
						if !active(world, i, num4 + 1) {
							set_tile(world, i, num4 + 1, SHELLS);
							if !active(world, i, num4 + 2) {
								set_tile(world, i, num4 + 2, SAND);
								if !active(world, i, num4 + 3) {
									set_tile(world, i, num4 + 3, SMOOTH_SAND);
								}
							}
						}
					} else if world
						.tiles
						.get(i, num4)
						.is_some_and(|tile| tile.tile_type != SHELLS)
					{
						set_tile(world, i, num4, SAND);
					}
				}
				num4 -= 1;
			}
			i += 1;
		}

		val_x += val2_x;
		val_y += val2_y;
		val2_x += rng.next_double() * 0.2 - 0.1;
		val2_y += rng.next_double() * 0.2 - 0.1;
		val2_x = clamp(val2_x, -0.3, 0.3);
		val2_y = clamp(val2_y, 0.5, 1.0);
	}
	true
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn set_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = tile_type;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_slope(x, y, 0);
}

/// `Utils.Clamp`: the maximum edge is checked first.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
	if value > max {
		max
	} else if value < min {
		min
	} else {
		value
	}
}

/// The `GenPassNameID.ShellPilesMarblePilesAndSpikePits` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	if rng.next_below(2) == 0 {
		let mut start_x = world.gen.shell_start_x_left;
		let mut start_y = world.gen.shell_start_y_left;
		for j in start_x - 20..=start_x + 20 {
			for k in start_y - 10..=start_y + 10 {
				let Some(tile) = world.tiles.get(j, k) else {
					continue;
				};
				let above = world.tiles.get(j, k - 1);
				let left = world.tiles.get(j - 1, k);
				if tile.active
					&& tile.tile_type == SAND
					&& above.is_some_and(|above| !above.active && above.liquid == 0)
					&& left.is_some_and(|left| !left.active && left.liquid > 0)
				{
					start_x = j;
					start_y = k;
				}
			}
		}
		world.gen.shell_start_x_left = start_x;
		world.gen.shell_start_y_left = start_y;

		let mut x = start_x;
		let mut y = start_y;
		y -= 50;
		x -= rng.next_below(5);
		if rng.next_below(2) == 0 {
			x -= rng.next_below(10);
		}
		if rng.next_below(3) == 0 {
			x -= rng.next_below(15);
		}
		if rng.next_below(4) != 0 {
			shell_pile(world, rng, x, y);
		}
		let max_value = rng.next_range(2, 4);
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(10, 35);
			shell_pile(world, rng, x - offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(40, 65);
			shell_pile(world, rng, x - offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(70, 95);
			shell_pile(world, rng, x - offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(100, 125);
			shell_pile(world, rng, x - offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(10, 25);
			shell_pile(world, rng, x + offset, y);
		}
	}

	if rng.next_below(2) == 0 {
		let mut start_x = world.gen.shell_start_x_right;
		let mut start_y = world.gen.shell_start_y_right;
		for l in start_x - 20..=start_x + 20 {
			for m in start_y - 10..=start_y + 10 {
				let Some(tile) = world.tiles.get(l, m) else {
					continue;
				};
				let above = world.tiles.get(l, m - 1);
				let right = world.tiles.get(l + 1, m);
				if tile.active
					&& tile.tile_type == SAND
					&& above.is_some_and(|above| !above.active && above.liquid == 0)
					&& right.is_some_and(|right| !right.active && right.liquid > 0)
				{
					start_x = l;
					start_y = m;
				}
			}
		}
		world.gen.shell_start_x_right = start_x;
		world.gen.shell_start_y_right = start_y;

		let mut x = start_x;
		let mut y = start_y;
		y -= 50;
		x += rng.next_below(5);
		// The oracle adds these two offsets to the left start, not the right.
		if rng.next_below(2) == 0 {
			world.gen.shell_start_x_left += rng.next_below(10);
		}
		if rng.next_below(3) == 0 {
			world.gen.shell_start_x_left += rng.next_below(15);
		}
		if rng.next_below(4) != 0 {
			shell_pile(world, rng, x, y);
		}
		let max_value = rng.next_range(2, 4);
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(10, 35);
			shell_pile(world, rng, x + offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(40, 65);
			shell_pile(world, rng, x + offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(70, 95);
			shell_pile(world, rng, x + offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(100, 125);
			shell_pile(world, rng, x + offset, y);
		}
		if rng.next_below(max_value) == 0 {
			let offset = rng.next_range(10, 25);
			shell_pile(world, rng, x - offset, y);
		}
	}
}
