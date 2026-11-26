//! Pass 11: `DirtLayerCaves`.
//!
//! Ports the inline `GenPassNameID.DirtLayerCaves` callback. It carves caves
//! between `worldSurfaceLow` and `rockLayerHigh` with the negative-type branch
//! of `WorldGen.TileRunner` (-1 clears tiles, -2 also floods them). Only the
//! normal-seed branches are reachable: `Skyblock.denyAllGeneration` and
//! `remixWorldGen` are false.

use super::rocks_in_dirt::tile_runner;
use super::World;
use crate::utilities::UnifiedRandom;

/// `GenVars.smallHolesBeachAvoidance` (`beachSandRandomCenter + 20`).
const SMALL_HOLES_BEACH_AVOIDANCE: i32 = 340;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface_high = world.gen.world_surface_high;
	let world_surface = world.main_world_surface;
	let low_surface = world.gen.world_surface_low as i32;
	let high_rock_limit = world.gen.rock_layer_high as i32 + 1;

	let count = (f64::from(max_x * max_y) * 3e-5) as i32;
	for _ in 0..count {
		// `GenVars.rockLayerHigh <= Main.maxTilesY` gates the whole body,
		// including every RNG draw.
		if world.gen.rock_layer_high > f64::from(max_y) {
			continue;
		}

		let cave_type = if rng.next_below(6) == 0 { -2 } else { -1 };

		let mut x = rng.next_range(0, max_x);
		let mut y = rng.next_range(low_surface, high_rock_limit);
		while avoided(x, y, max_x, world_surface_high, world_surface) {
			x = rng.next_range(0, max_x);
			y = rng.next_range(low_surface, high_rock_limit);
		}
		let strength = rng.next_range(5, 15);
		let steps = rng.next_range(30, 200);
		tile_runner(world, rng, x, y, f64::from(strength), steps, cave_type);
	}
}

/// The `DirtLayerCaves` redraw condition. Unlike `SmallHoles`, the central band
/// is inclusive of both 45% and 55% columns, and the surface test reads
/// `Main.worldSurface`.
fn avoided(x: i32, y: i32, max_x: i32, surface_high: f64, surface: f64) -> bool {
	let y = f64::from(y);
	let xf = f64::from(x);
	let max_xf = f64::from(max_x);
	((x < SMALL_HOLES_BEACH_AVOIDANCE || x > max_x - SMALL_HOLES_BEACH_AVOIDANCE)
		&& y < surface_high)
		|| (xf >= max_xf * 0.45 && xf <= max_xf * 0.55 && y < surface)
}

#[cfg(test)]
mod tests {
	use super::{apply_pass, avoided, SMALL_HOLES_BEACH_AVOIDANCE};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn redraw_condition_avoids_beaches_and_the_inclusive_centre_band() {
		assert_eq!(SMALL_HOLES_BEACH_AVOIDANCE, 340);
		// Beach strip, below the high surface.
		assert!(avoided(100, 50, 4200, 100.0, 80.0));
		// Beach strip, at or below the high surface is accepted.
		assert!(!avoided(100, 150, 4200, 100.0, 80.0));
		// Central band, above the surface.
		assert!(avoided(2100, 70, 4200, 100.0, 80.0));
		// Central band, but not above the surface.
		assert!(!avoided(2100, 90, 4200, 100.0, 80.0));
		// The dirt-layer band includes both edges: 0.45 * 4200 = 1890 and
		// 0.55 * 4200 = 2310.
		assert!(avoided(1890, 70, 4200, 100.0, 80.0));
		assert!(avoided(2310, 70, 4200, 100.0, 80.0));
		// Ordinary interior column.
		assert!(!avoided(1000, 50, 4200, 100.0, 80.0));
	}

	#[test]
	fn rock_layer_guard_skips_the_body_and_consumes_no_rng() {
		let mut world = World::new(400, 400, 123);
		world.gen.world_surface_low = 10.0;
		world.gen.rock_layer_high = 500.0;
		world.main_world_surface = 100.0;
		for x in 0..400 {
			for y in 100..400 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 0;
			}
		}
		let mut rng = UnifiedRandom::new(7);
		let before = rng.peek();

		apply_pass(&mut world, &mut rng);

		assert_eq!(rng.peek(), before);
		for x in 0..400 {
			for y in 100..400 {
				assert!(world.tiles.get(x, y).unwrap().active, "({x}, {y})");
			}
		}
	}

	#[test]
	fn pass_carves_a_cave_above_the_rock_layer() {
		let mut world = World::new(400, 400, 123);
		world.gen.world_surface_low = 100.0;
		world.gen.rock_layer_high = 300.0;
		world.gen.world_surface_high = 120.0;
		world.main_world_surface = 110.0;
		for x in 0..400 {
			for y in 100..400 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 0;
			}
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		let cleared = (0..400)
			.flat_map(|x| (100..300).map(move |y| (x, y)))
			.filter(|&(x, y)| !world.tiles.get(x, y).unwrap().active)
			.count();
		assert!(cleared > 0);
	}
}
