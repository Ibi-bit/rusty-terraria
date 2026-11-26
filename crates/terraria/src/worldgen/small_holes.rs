//! Pass 10: `SmallHoles`.
//!
//! Ports the inline `GenPassNameID.SmallHoles` callback. It carves holes with
//! the negative-type branch of `WorldGen.TileRunner` (-1 clears tiles, -2 also
//! floods them). Only the normal-seed branches are reachable:
//! `Skyblock.denyAllGeneration`, `remixWorldGen` and
//! `tenthAnniversaryWorldGen` are false.

use super::rocks_in_dirt::tile_runner;
use super::World;
use crate::utilities::UnifiedRandom;

/// `GenVars.smallHolesBeachAvoidance` (`beachSandRandomCenter + 20`).
const SMALL_HOLES_BEACH_AVOIDANCE: i32 = 340;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface_high = world.gen.world_surface_high;
	let world_surface = world.gen.world_surface;
	let high_surface = world_surface_high as i32;

	let count = (f64::from(max_x * max_y) * 0.0015) as i32;
	for _ in 0..count {
		// The same type is used for both runners of an iteration.
		let hole_type = if rng.next_below(5) == 0 { -2 } else { -1 };

		let mut x = rng.next_range(0, max_x);
		let mut y = rng.next_range(high_surface, max_y);
		while avoided(x, y, max_x, world_surface_high, world_surface) {
			x = rng.next_range(0, max_x);
			y = rng.next_range(high_surface, max_y);
		}
		let strength = rng.next_range(2, 5);
		let steps = rng.next_range(2, 20);
		tile_runner(world, rng, x, y, f64::from(strength), steps, hole_type);

		let mut x = rng.next_range(0, max_x);
		let mut y = rng.next_range(high_surface, max_y);
		while avoided(x, y, max_x, world_surface_high, world_surface) {
			x = rng.next_range(0, max_x);
			y = rng.next_range(high_surface, max_y);
		}
		let strength = rng.next_range(8, 15);
		let steps = rng.next_range(7, 30);
		tile_runner(world, rng, x, y, f64::from(strength), steps, hole_type);
	}
}

/// The `SmallHoles` redraw condition: reject the beach strips and the central
/// band above the surface.
fn avoided(x: i32, y: i32, max_x: i32, surface_high: f64, surface: f64) -> bool {
	let y = f64::from(y);
	let xf = f64::from(x);
	let max_xf = f64::from(max_x);
	((x < SMALL_HOLES_BEACH_AVOIDANCE || x > max_x - SMALL_HOLES_BEACH_AVOIDANCE)
		&& y < surface_high)
		|| (xf > max_xf * 0.45 && xf < max_xf * 0.55 && y < surface)
}

#[cfg(test)]
mod tests {
	use super::{avoided, SMALL_HOLES_BEACH_AVOIDANCE};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::rocks_in_dirt::tile_runner;
	use crate::worldgen::World;

	const SAND: u16 = 53;
	const STONE: u16 = 1;

	#[test]
	fn minus_one_clears_active_tiles_and_leaves_the_type() {
		let mut world = World::new(30, 30, 1);
		let tile = world.tiles.get_mut(10, 10).unwrap();
		tile.active = true;
		tile.tile_type = STONE;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 10, 10, 2.0, 1, -1);

		let tile = world.tiles.get(10, 10).unwrap();
		assert!(!tile.active);
		assert_eq!(tile.tile_type, STONE);
	}

	#[test]
	fn negative_runners_leave_sand_alone() {
		let mut world = World::new(30, 30, 1);
		let tile = world.tiles.get_mut(10, 10).unwrap();
		tile.active = true;
		tile.tile_type = SAND;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 10, 10, 2.0, 1, -1);

		let tile = world.tiles.get(10, 10).unwrap();
		assert!(tile.active);
		assert_eq!(tile.tile_type, SAND);
	}

	#[test]
	fn minus_two_floods_only_above_the_water_line_or_below_the_lava_line() {
		let cases = [(5, u8::MAX), (12, 0), (25, u8::MAX)];
		for (y, expected_liquid) in cases {
			let mut world = World::new(30, 30, 1);
			world.gen.water_line = 8;
			world.gen.lava_line = 20;
			let tile = world.tiles.get_mut(10, y).unwrap();
			tile.active = true;
			tile.tile_type = STONE;
			let mut rng = UnifiedRandom::new(7);

			tile_runner(&mut world, &mut rng, 10, y, 2.0, 1, -2);

			let tile = world.tiles.get(10, y).unwrap();
			assert!(!tile.active);
			assert_eq!(tile.liquid, expected_liquid, "row {y}");
		}
	}

	#[test]
	fn redraw_condition_avoids_beaches_and_the_centre_above_the_surface() {
		assert_eq!(SMALL_HOLES_BEACH_AVOIDANCE, 340);
		// Beach strip, below the high surface.
		assert!(avoided(100, 50, 4200, 100.0, 80.0));
		// Beach strip, at or below the high surface is accepted.
		assert!(!avoided(100, 150, 4200, 100.0, 80.0));
		// Central band, above the surface.
		assert!(avoided(2100, 70, 4200, 100.0, 80.0));
		// Central band, but not above the surface.
		assert!(!avoided(2100, 90, 4200, 100.0, 80.0));
		// Ordinary interior column.
		assert!(!avoided(1000, 50, 4200, 100.0, 80.0));
	}
}
