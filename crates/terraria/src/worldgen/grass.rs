//! Pass 16: `Grass`.
//!
//! Ports the inline `GenPassNameID.Grass` callback. It turns dirt pockets
//! surrounded by dirt on all four sides into grass. Only the normal-seed
//! branches are reachable: `Skyblock.denyAllGeneration`,
//! `SecretSeed.digExtraHoles` and `SecretSeed.roundLandmasses` are false.

use super::World;
use crate::utilities::UnifiedRandom;

const DIRT: u16 = 0;
const GRASS: u16 = 2;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let low_surface = world.gen.world_surface_low as i32;
	let high_surface = world.gen.world_surface_high as i32;

	let limit = f64::from(max_x * max_y) * 0.002;
	let mut i = 0;
	while f64::from(i) < limit {
		let mut x = rng.next_range(1, max_x - 1);
		let mut y = rng.next_range(low_surface, high_surface);
		if y >= max_y {
			y = max_y - 2;
		}
		if surrounded_by_dirt(world, x, y) {
			plant_grass(world, x, y);
		}

		x = rng.next_range(1, max_x - 1);
		y = rng.next_range(5, low_surface);
		if y >= max_y {
			y = max_y - 2;
		}
		if surrounded_by_dirt(world, x, y) {
			plant_grass(world, x, y);
		}
		i += 1;
	}
}

/// The callback's four-neighbour test, in the oracle's order
/// (left, right, up, down).
fn surrounded_by_dirt(world: &World, x: i32, y: i32) -> bool {
	[[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]
		.into_iter()
		.all(|[x, y]| {
			let tile = world
				.tiles
				.get(x, y)
				.expect("grass neighbour stays inside the world");
			tile.active && tile.tile_type == DIRT
		})
}

fn plant_grass(world: &mut World, x: i32, y: i32) {
	let tile = world
		.tiles
		.get_mut(x, y)
		.expect("grass target stays inside the world");
	tile.active = true;
	tile.tile_type = GRASS;
}

#[cfg(test)]
mod tests {
	use super::apply_pass;
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn filled_world(width: i32, height: i32) -> World {
		let mut world = World::new(width, height, 1);
		world.gen.world_surface_low = 10.0;
		world.gen.world_surface_high = 20.0;
		for x in 0..width {
			for y in 0..height {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 0;
			}
		}
		world
	}

	#[test]
	fn a_dirt_pocket_surrounded_by_dirt_becomes_grass() {
		// The pass must hit at least one cell with this small world; force the
		// target by making every candidate cell valid, then check a known one.
		let mut world = filled_world(30, 30);
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		let planted = (1..29)
			.flat_map(|x| (0..30).map(move |y| (x, y)))
			.filter(|&(x, y)| {
				let tile = world.tiles.get(x, y).unwrap();
				tile.active && tile.tile_type == 2
			})
			.count();
		assert!(planted > 0);
	}

	#[test]
	fn a_non_dirt_neighbour_blocks_grass() {
		let mut world = filled_world(30, 30);
		world.tiles.get_mut(4, 12).unwrap().tile_type = 1;
		world.tiles.get_mut(6, 12).unwrap().tile_type = 0;
		world.tiles.get_mut(5, 11).unwrap().tile_type = 1;
		world.tiles.get_mut(5, 13).unwrap().tile_type = 0;

		assert!(!super::surrounded_by_dirt(&world, 5, 12));
		// Restore one neighbour: still blocked by the other.
		world.tiles.get_mut(5, 11).unwrap().tile_type = 0;
		assert!(!super::surrounded_by_dirt(&world, 5, 12));
		world.tiles.get_mut(4, 12).unwrap().tile_type = 0;
		assert!(super::surrounded_by_dirt(&world, 5, 12));
	}

	#[test]
	fn inactive_neighbour_blocks_grass() {
		let mut world = filled_world(30, 30);
		world.tiles.get_mut(5, 13).unwrap().active = false;

		assert!(!super::surrounded_by_dirt(&world, 5, 12));
	}

	#[test]
	fn planting_sets_active_dirt_to_grass() {
		let mut world = filled_world(30, 30);
		world.tiles.get_mut(5, 12).unwrap().active = false;

		super::plant_grass(&mut world, 5, 12);

		let tile = world.tiles.get(5, 12).unwrap();
		assert!(tile.active);
		assert_eq!(tile.tile_type, 2);
	}
}
