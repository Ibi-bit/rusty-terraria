//! Pass 45: `SurfaceWaterInJungle`.
//!
//! For each column, finds the first active tile between `worldSurfaceLow` and
//! `worldSurface - 1`. If it is jungle grass (`60`), the two tiles above it
//! become full water. The pass consumes no RNG and only runs when generation
//! is allowed, which is the normal case here.

use super::World;
use crate::utilities::UnifiedRandom;

const JUNGLE_GRASS: u16 = 60;
const FULL_LIQUID: u8 = u8::MAX;

pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let start = world.gen.world_surface_low as i32;
	let limit = world.main_world_surface - 1.0;

	for i in 0..max_x {
		let mut j = start;
		loop {
			if !((j as f64) < limit) {
				break;
			}
			let tile = world
				.tiles
				.get(i, j)
				.expect("SurfaceWaterInJungle scan is inside the world");
			if tile.active {
				if tile.tile_type == JUNGLE_GRASS {
					for above in [j - 1, j - 2] {
						let tile = world
							.tiles
							.get_mut(i, above)
							.expect("SurfaceWaterInJungle water is inside the world");
						tile.liquid_type = 0;
						tile.liquid = FULL_LIQUID;
					}
				}
				break;
			}
			j += 1;
		}
	}
}
