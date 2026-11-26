//! Pass 6: `DirtWallBackgrounds`.
//!
//! Ports the inline `GenPassNameID.DirtWallBackgrounds` callback. Only the
//! normal branch is reachable: `Skyblock.denyAllGeneration` and
//! `SecretSeed.noSurface` are false.
//!
//! Each column walks down from the top until `Main.worldSurface + 10` or its
//! own random walk offset, whichever is reached first. Once a 3x2 block of six
//! active tiles has been seen, every following tile gets the background wall of
//! the most recent active tile (`Dirt` 2, or `Grass` 40 for tile 147), except
//! dungeon wall 64.

use super::World;
use crate::utilities::UnifiedRandom;

const DIRT_WALL: u16 = 2;
const GRASS_WALL: u16 = 40;
const DUNGEON_WALL: u16 = 64;
const MAX_OFFSET: i32 = 10;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;

	// `num` carries across columns; it is not reset per column.
	let mut num = 0;
	for i in 1..max_x - 1 {
		let mut wall = DIRT_WALL;
		let mut flag = false;
		num = next_wall_offset(num, rng.next_range(-1, 2));

		let mut j = 0;
		while f64::from(j) < world_surface + 10.0 && f64::from(j) <= world_surface + f64::from(num)
		{
			let current = *world
				.tiles
				.get(i, j)
				.expect("dirt wall scan stays inside the world");

			if current.active {
				wall = if current.tile_type != 147 {
					DIRT_WALL
				} else {
					GRASS_WALL
				};
			}
			if flag && current.wall != DUNGEON_WALL {
				world
					.tiles
					.get_mut(i, j)
					.expect("dirt wall scan stays inside the world")
					.wall = wall;
			}
			if current.active
				&& world
					.tiles
					.get(i - 1, j)
					.expect("left neighbour in world")
					.active
				&& world
					.tiles
					.get(i + 1, j)
					.expect("right neighbour in world")
					.active
				&& world
					.tiles
					.get(i, j + 1)
					.expect("below neighbour in world")
					.active
				&& world
					.tiles
					.get(i - 1, j + 1)
					.expect("lower-left neighbour in world")
					.active
				&& world
					.tiles
					.get(i + 1, j + 1)
					.expect("lower-right neighbour in world")
					.active
			{
				flag = true;
			}
			j += 1;
		}
	}
}

/// Adds one `Next(-1, 2)` step and clamps to `0..=10`, in that order.
fn next_wall_offset(offset: i32, draw: i32) -> i32 {
	let num = offset + draw;
	if num < 0 {
		0
	} else if num > MAX_OFFSET {
		MAX_OFFSET
	} else {
		num
	}
}

#[cfg(test)]
mod tests {
	use super::{apply_pass, next_wall_offset, DIRT_WALL, GRASS_WALL};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn solid_column(world: &mut World, x: i32, top: i32, bottom: i32, tile_type: u16) {
		for y in top..bottom {
			let tile = world.tiles.get_mut(x, y).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
	}

	#[test]
	fn offset_clamps_after_the_draw() {
		assert_eq!(next_wall_offset(0, -1), 0);
		assert_eq!(next_wall_offset(5, -1), 4);
		assert_eq!(next_wall_offset(10, 1), 10);
		assert_eq!(next_wall_offset(10, 0), 10);
	}

	#[test]
	fn wall_starts_only_after_a_solid_six_tile_block() {
		let mut world = World::new(6, 20, 123);
		world.main_world_surface = 5.0;
		for x in 1..=3 {
			solid_column(&mut world, x, 0, 10, 0);
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		// Column 2 sees the six active tiles from row 0, so row 1 onwards is
		// walled. Columns 1 and 3 lack a solid neighbour on the outside.
		assert_eq!(world.tiles.get(2, 1).unwrap().wall, DIRT_WALL);
		assert_eq!(world.tiles.get(2, 5).unwrap().wall, DIRT_WALL);
		assert_eq!(world.tiles.get(1, 1).unwrap().wall, 0);
		assert_eq!(world.tiles.get(3, 1).unwrap().wall, 0);
	}

	#[test]
	fn tile_147_uses_grass_wall_and_dungeon_wall_is_kept() {
		let mut world = World::new(8, 20, 123);
		world.main_world_surface = 5.0;
		for x in 3..=5 {
			solid_column(&mut world, x, 0, 10, 0);
		}
		world.tiles.get_mut(4, 2).unwrap().tile_type = 147;
		world.tiles.get_mut(4, 3).unwrap().wall = 64;
		let mut rng = UnifiedRandom::new(11);

		apply_pass(&mut world, &mut rng);

		assert_eq!(world.tiles.get(4, 2).unwrap().wall, GRASS_WALL);
		assert_eq!(world.tiles.get(4, 3).unwrap().wall, 64);
		assert_eq!(world.tiles.get(4, 4).unwrap().wall, DIRT_WALL);
	}

	#[test]
	fn each_column_stops_at_its_own_offset_or_surface_plus_ten() {
		let mut world = World::new(20, 30, 123);
		world.main_world_surface = 5.0;
		for x in 0..20 {
			solid_column(&mut world, x, 0, 25, 1);
		}

		// Replay the per-column random walk to know where each column stops.
		let mut expected = UnifiedRandom::new(99);
		let mut offsets = Vec::new();
		let mut num = 0;
		for _ in 1..19 {
			num = next_wall_offset(num, expected.next_range(-1, 2));
			offsets.push(num);
		}

		let mut rng = UnifiedRandom::new(99);
		apply_pass(&mut world, &mut rng);

		for (index, offset) in offsets.into_iter().enumerate() {
			let x = index as i32 + 1;
			let last = (5 + offset).min(14);
			assert_eq!(
				world.tiles.get(x, last).unwrap().wall,
				DIRT_WALL,
				"column {x} should end with dirt wall at {last}"
			);
			assert_eq!(
				world.tiles.get(x, last + 1).unwrap().wall,
				0,
				"column {x} should not wall past {last}"
			);
		}
	}

	#[test]
	fn consumes_one_draw_per_interior_column() {
		let mut world = World::new(7, 20, 123);
		world.main_world_surface = 5.0;
		let mut rng = UnifiedRandom::new(42);
		let mut reference = UnifiedRandom::new(42);

		apply_pass(&mut world, &mut rng);
		for _ in 1..6 {
			reference.next_range(-1, 2);
		}

		assert_eq!(rng.next(), reference.next());
	}
}
