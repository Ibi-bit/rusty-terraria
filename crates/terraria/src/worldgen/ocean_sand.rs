//! Pass 2: `OceanSand`.
//!
//! Ports the inline `GenPassNameID.OceanSand` callback. It turns the first
//! active tile in each column of the two beach bands, and of the middle band
//! (which is skipped), into sand (`TileID.Sand`, 53). Only the normal-seed
//! branch is reachable: `Skyblock.denyAllGeneration`, `SecretSeed.noSurface`
//! and `SecretSeed.surfaceIsDesert` are false.

use super::World;
use crate::utilities::UnifiedRandom;

const SAND: u16 = 53;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let left_beach_end = world.gen.left_beach_end;
	let right_beach_start = world.gen.right_beach_start;
	let surface_limit = (world.main_world_surface + world.main_rock_layer) / 2.0;

	for i in 0..3 {
		let mut num = rng.next_below(max_x);
		while f64::from(num) > f64::from(max_x) * 0.4
			&& f64::from(num) < f64::from(max_x) * 0.6
		{
			num = rng.next_below(max_x);
		}

		let mut num2 = rng.next_range(35, 90);
		if i == 1 {
			let num3 = f64::from(max_x) / 4200.0;
			num2 += (f64::from(rng.next_range(20, 40)) * num3) as i32;
		}
		if rng.next_below(3) == 0 {
			num2 *= 2;
		}
		if i == 1 {
			num2 *= 2;
		}
		let mut num4 = num - num2;

		num2 = rng.next_range(35, 90);
		if rng.next_below(3) == 0 {
			num2 *= 2;
		}
		if i == 1 {
			num2 *= 2;
		}
		let mut num5 = num + num2;

		if num4 < 0 {
			num4 = 0;
		}
		if num5 > max_x {
			num5 = max_x;
		}
		if i == 0 {
			num4 = 0;
			num5 = left_beach_end;
		} else if i == 2 {
			num4 = right_beach_start;
			num5 = max_x;
		} else if i == 1 {
			continue;
		}

		let mut num6 = rng.next_range(50, 100);
		for j in num4..num5 {
			if rng.next_below(2) == 0 {
				num6 += rng.next_range(-1, 2);
				if num6 < 50 {
					num6 = 50;
				}
				if num6 > 200 {
					num6 = 200;
				}
			}

			let mut k = 0;
			while f64::from(k) < surface_limit {
				let active = world.tiles.get(j, k).is_some_and(|tile| tile.active);
				if active {
					if j == (num4 + num5) / 2 {
						// `GenVars.PyrX/PyrY` bookkeeping; the draw matters, the
						// stored position does not (no ported pass reads it).
						rng.next_below(6);
					}

					let mut num7 = num6;
					if j - num4 < num7 {
						num7 = j - num4;
					}
					if num5 - j < num7 {
						num7 = num5 - j;
					}
					num7 += rng.next_below(5);

					for l in k..k + num7 {
						// The second draw is short-circuited away when the
						// first comparison is false, exactly like C#.
						if j > num4 + rng.next_below(5)
							&& j < num5 - rng.next_below(5)
						{
							if let Some(tile) = world.tiles.get_mut(j, l) {
								tile.tile_type = SAND;
							}
						}
					}
					break;
				}
				k += 1;
			}
		}
	}
}
