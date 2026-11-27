//! Pass 34: `BeachesAndOceanCleanup` (the 35th pass).
//!
//! Ports the inline `GenPassNameID.BeachesAndOceanCleanup` callback and
//! `WorldGen.TuneOceanDepth`. Only the normal-seed branch is reachable:
//! `Skyblock.denyAllGeneration`, `SecretSeed.pooEverywhere` and
//! `SecretSeed.noSurface` are false.
//!
//! The oracle's tile hash does not pack liquid type, but the pass writes water
//! (`0`), so `Tile::liquid_type` is kept consistent anyway.

use super::World;
use crate::utilities::UnifiedRandom;

const SAND: u16 = 53;

/// `GenVars.oceanWaterStartRandomMin`/`Max`, set by `Reset`.
const OCEAN_WATER_START_RANDOM_MIN: i32 = 220;
const OCEAN_WATER_START_RANDOM_MAX: i32 = 260;
/// `GenVars.oceanWaterForcedJungleLength`, set by `Reset`.
const OCEAN_WATER_FORCED_JUNGLE_LENGTH: i32 = 275;
/// The `int num = 50` beach margin in the callback.
const OCEAN_MARGIN: i32 = 50;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let mut florida_style = false;
	let mut florida_style2 = false;
	if rng.next_below(4) == 0 {
		if rng.next_below(2) == 0 {
			florida_style = true;
		} else {
			florida_style2 = true;
		}
	}

	let max_x = world.tiles.width;
	let left_beach_end = world.gen.left_beach_end;
	let right_beach_start = world.gen.right_beach_start;
	let dungeon_side_right = world.gen.dungeon_side_right;

	for i in 0..2 {
		if i == 0 {
			let num2 = 0;
			let mut num3 = rng.next_range(OCEAN_WATER_START_RANDOM_MIN, OCEAN_WATER_START_RANDOM_MAX);
			if dungeon_side_right {
				num3 = OCEAN_WATER_FORCED_JUNGLE_LENGTH;
			}
			let num4 = left_beach_end - OCEAN_MARGIN;
			if num3 > num4 {
				num3 = num4;
			}

			let mut num5 = 0;
			let mut num6 = 1.0f64;
			let mut j = 0;
			while !world
				.tiles
				.get(num3 - 1, j)
				.expect("ocean surface scan stays inside the world")
				.active
			{
				j += 1;
			}
			world.gen.shell_start_y_left = j;
			j += rng.next_range(1, 5);

			let num7 = num3 - 1;
			let mut num8 = num7;
			while num8 >= num2 {
				if num8 > 30 {
					num5 += 1;
					num6 = tune_ocean_depth(rng, num5, num6, florida_style);
				} else {
					num6 += 1.0;
				}

				let num9 = rng.next_range(15, 20);
				let limit = f64::from(j) + num6 + f64::from(num9);
				let inner = f64::from(j) + num6 * 0.75 - 3.0;
				let mut k = 0;
				while f64::from(k) < limit {
					let tile = world
						.tiles
						.get_mut(num8, k)
						.expect("ocean column stays inside the world");
					if f64::from(k) < inner {
						tile.active = false;
						if k > j {
							tile.liquid = u8::MAX;
							tile.liquid_type = 0;
						} else if k == j {
							tile.liquid = 127;
							if world.gen.shell_start_x_left == 0 {
								world.gen.shell_start_x_left = num8;
							}
						}
					} else if k > j {
						tile.tile_type = SAND;
						tile.active = true;
					}
					tile.wall = 0;
					k += 1;
				}
				num8 -= 1;
			}
		} else {
			let mut num2 = max_x
				- rng.next_range(OCEAN_WATER_START_RANDOM_MIN, OCEAN_WATER_START_RANDOM_MAX);
			let num3 = max_x;
			if !dungeon_side_right {
				num2 = max_x - OCEAN_WATER_FORCED_JUNGLE_LENGTH;
			}
			let num10 = right_beach_start + OCEAN_MARGIN;
			if num2 < num10 {
				num2 = num10;
			}

			let mut num11 = 1.0f64;
			let mut num12 = 0;
			let mut l = 0;
			while !world
				.tiles
				.get(num2, l)
				.expect("ocean surface scan stays inside the world")
				.active
			{
				l += 1;
			}
			world.gen.shell_start_x_right = 0;
			world.gen.shell_start_y_right = l;
			l += rng.next_range(1, 5);

			let mut m = num2;
			while m < num3 {
				if m < num3 - 30 {
					num12 += 1;
					num11 = tune_ocean_depth(rng, num12, num11, florida_style2);
				} else {
					num11 += 1.0;
				}

				let num14 = rng.next_range(15, 20);
				let limit = f64::from(l) + num11 + f64::from(num14);
				let inner = f64::from(l) + num11 * 0.75 - 3.0;
				let mut n = 0;
				while f64::from(n) < limit {
					let tile = world
						.tiles
						.get_mut(m, n)
						.expect("ocean column stays inside the world");
					if f64::from(n) < inner {
						tile.active = false;
						if n > l {
							tile.liquid = u8::MAX;
							tile.liquid_type = 0;
						} else if n == l {
							tile.liquid = 127;
							if world.gen.shell_start_x_right == 0 {
								world.gen.shell_start_x_right = m;
							}
						}
					} else if n > l {
						tile.tile_type = SAND;
						tile.active = true;
					}
					tile.wall = 0;
					n += 1;
				}
				m += 1;
			}
		}
	}
}

/// `WorldGen.TuneOceanDepth`. The oracle leaves the depth unchanged for counts
/// past the last branch (`255`), so no RNG draw happens there either.
fn tune_ocean_depth(
	rng: &mut UnifiedRandom,
	count: i32,
	depth: f64,
	florida_style: bool,
) -> f64 {
	let scale = if florida_style {
		match count {
			i32::MIN..=2 => 0.001,
			3..=5 => 0.002,
			6..=8 => 0.004,
			9..=14 => 0.007,
			15..=49 => 0.01,
			50..=74 => 0.014,
			75..=99 => 0.019,
			100..=124 => 0.027,
			125..=149 => 0.038,
			150..=174 => 0.052,
			175..=199 => 0.08,
			200..=229 => 0.12,
			230..=234 => 0.16,
			235..=239 => 0.27,
			240..=244 => 0.43,
			245..=254 => 0.6,
			_ => return depth,
		}
	} else {
		match count {
			i32::MIN..=2 => 0.2,
			3..=5 => 0.15,
			6..=8 => 0.1,
			9..=14 => 0.07,
			15..=49 => 0.05,
			50..=74 => 0.04,
			75..=99 => 0.03,
			100..=124 => 0.02,
			125..=149 => 0.01,
			150..=174 => 0.005,
			175..=199 => 0.001,
			200..=229 => 0.01,
			230..=234 => 0.05,
			235..=239 => 0.1,
			240..=244 => 0.05,
			245..=254 => 0.01,
			_ => return depth,
		}
	};
	depth + f64::from(rng.next_range(10, 20)) * scale
}
