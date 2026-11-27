//! Pass 91: `Mushrooms`.
//!
//! Ports the inline `GenPassNameID.Mushrooms` callback for a normal seed:
//! `Skyblock.denySomeGeneration` and `remixWorldGen` are false. The pass only
//! rewrites `frameX` on grass (`3`/`24`) and jungle grass (`201`) tiles found
//! in small patches around the first solid tile of random columns.

use super::World;
use crate::utilities::UnifiedRandom;

const GRASS: u16 = 3;
const GRASS_ALT: u16 = 24;
const JUNGLE_GRASS: u16 = 201;

fn frame_x_for(tile_type: u16) -> Option<i16> {
	match tile_type {
		GRASS | GRASS_ALT => Some(144),
		JUNGLE_GRASS => Some(270),
		_ => None,
	}
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	// `remixWorldGen` is false, so `num` is not multiplied by nine.
	let num = (f64::from(max_x) * 0.002) as i32;

	for _ in 0..num {
		let num2 = rng.next_range(20, max_x - 20);
		let num3 = rng.next_range(4, 10);
		let num4 = rng.next_range(15, 30);

		let mut l = 1;
		while f64::from(l) < world.main_world_surface - 1.0 {
			let Some(tile) = world.tiles.get(num2, l) else {
				break;
			};
			if tile.active {
				for m in num2 - num3..num2 + num3 {
					for n in l - num4..l + num4 {
						if m < 10 {
							break;
						}
						if n < 0 {
							break;
						}
						if m > max_x - 10 {
							break;
						}
						if n > max_y - 10 {
							break;
						}
						if let Some(frame_x) = frame_x_for(world.tiles.get(m, n).unwrap().tile_type) {
							let frame_y = world.tiles.frame_y(m, n);
							world.tiles.set_frame(m, n, frame_x, frame_y);
						}
					}
				}
				break;
			}
			l += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::frame_x_for;

	#[test]
	fn frames_follow_the_oracle_tile_types() {
		assert_eq!(frame_x_for(3), Some(144));
		assert_eq!(frame_x_for(24), Some(144));
		assert_eq!(frame_x_for(201), Some(270));
		assert_eq!(frame_x_for(2), None);
		assert_eq!(frame_x_for(59), None);
	}
}
