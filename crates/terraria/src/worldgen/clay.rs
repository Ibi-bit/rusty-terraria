//! Pass 9: `Clay`.
//!
//! Ports the inline `GenPassNameID.Clay` callback and the `WorldGen.TileRunner`
//! path it uses. Only the normal-seed branch is reachable:
//! `Skyblock.denyAllGeneration` and `remixWorldGen` are false.
//!
//! Clay (40) is written like the other runners: `addTile = false`, so inactive
//! tiles get the type without becoming active. The final loop turns clay back
//! into dirt in the first active tile of every column above the surface and the
//! four rows below it.

use super::rocks_in_dirt::tile_runner;
use super::World;
use crate::utilities::UnifiedRandom;

const CLAY: u16 = 40;
const DIRT: u16 = 0;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let low_surface = world.gen.world_surface_low as i32;
	let high_surface = world.gen.world_surface_high as i32;
	let high_rock = world.gen.rock_layer_high as i32;

	// `(int)((double)(maxTilesX * maxTilesY) * 2E-05)`
	let count = (f64::from(max_x * max_y) * 2e-5) as i32;
	for _ in 0..count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(0, low_surface);
		let strength = rng.next_range(4, 14);
		let steps = rng.next_range(10, 50);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(CLAY));
	}

	// `remixWorldGen` is false.
	let count = (f64::from(max_x * max_y) * 5e-5) as i32;
	for _ in 0..count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(low_surface, high_surface + 1);
		let strength = rng.next_range(8, 14);
		let steps = rng.next_range(15, 45);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(CLAY));
	}

	let count = (f64::from(max_x * max_y) * 2e-5) as i32;
	for _ in 0..count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(high_surface, high_rock + 1);
		let strength = rng.next_range(8, 15);
		let steps = rng.next_range(5, 50);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(CLAY));
	}

	surface_clay_to_dirt(world);
}

/// The final `Clay` loop: for each interior column, find the first active tile
/// above `Main.worldSurface - 1`, then turn the clay in that tile and the next
/// four rows into dirt.
fn surface_clay_to_dirt(world: &mut World) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;

	for m in 5..max_x - 5 {
		let mut n = 1;
		while f64::from(n) < world_surface - 1.0 {
			if world
				.tiles
				.get(m, n)
				.expect("clay surface scan stays inside the world")
				.active
			{
				for num in n..n + 5 {
					let tile = world
						.tiles
						.get_mut(m, num)
						.expect("clay cleanup stays inside the world");
					if tile.tile_type == CLAY {
						tile.tile_type = DIRT;
					}
				}
				break;
			}
			n += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{apply_pass, surface_clay_to_dirt, CLAY, DIRT};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn cleanup_starts_at_the_first_active_tile_and_stops_five_rows_later() {
		let mut world = World::new(20, 30, 123);
		world.main_world_surface = 20.0;
		let top = world.tiles.get_mut(10, 10).unwrap();
		top.active = true;
		top.tile_type = CLAY;
		world.tiles.get_mut(10, 11).unwrap().tile_type = CLAY;
		world.tiles.get_mut(10, 14).unwrap().tile_type = CLAY;
		// One row below the four-row cleanup window.
		world.tiles.get_mut(10, 15).unwrap().tile_type = CLAY;
		// Clay above the first active tile is left alone.
		world.tiles.get_mut(10, 9).unwrap().tile_type = CLAY;

		surface_clay_to_dirt(&mut world);

		assert_eq!(world.tiles.get(10, 9).unwrap().tile_type, CLAY);
		for y in 10..=14 {
			assert_eq!(world.tiles.get(10, y).unwrap().tile_type, DIRT);
		}
		assert_eq!(world.tiles.get(10, 15).unwrap().tile_type, CLAY);
	}

	#[test]
	fn columns_without_an_active_tile_above_the_surface_are_skipped() {
		let mut world = World::new(20, 30, 123);
		world.main_world_surface = 5.0;
		world.tiles.get_mut(10, 6).unwrap().tile_type = CLAY;

		surface_clay_to_dirt(&mut world);

		assert_eq!(world.tiles.get(10, 6).unwrap().tile_type, CLAY);
	}

	#[test]
	fn pass_writes_clay_and_never_activates_air() {
		let mut world = World::new(400, 400, 123);
		world.gen.world_surface_low = 80.0;
		world.gen.world_surface_high = 120.0;
		world.gen.rock_layer_high = 360.0;
		world.main_world_surface = 80.0;
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		let clay = (0..400)
			.flat_map(|x| (0..400).map(move |y| (x, y)))
			.filter(|&(x, y)| world.tiles.get(x, y).unwrap().tile_type == CLAY)
			.count();
		assert!(clay > 0);
		// Every generated tile in this world starts air, and `addTile` is false.
		for x in 0..400 {
			for y in 0..400 {
				assert!(!world.tiles.get(x, y).unwrap().active);
			}
		}
	}
}
