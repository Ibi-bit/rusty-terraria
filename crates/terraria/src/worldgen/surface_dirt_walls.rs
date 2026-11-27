//! Pass 79: `SurfaceDirtWallsToGrassWalls`.
//!
//! Ports the inline callback together with `Spread.Wall2` and the
//! `countDirtTiles` guard it reaches. Normal-seed generation runs:
//! `Skyblock.denyAllGeneration`, `getGoodWorldGen`, `dontStarveWorldGen` and
//! `growGrassUnderground` are off, so `Spread.Wall2` always receives wall 63.
//!
//! `Main.tileSolid` is reproduced for this pass only. 162, 229, 232,
//! 481-483 and 659 are left non-solid by the passes before this one; 379 is
//! solid again (end of `SpawnPoint`) and 484 is solid through
//! `SetBoulderSolidity(true)` (end of `Piles`).

use std::collections::{HashSet, VecDeque};

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

const MAX_TILE_COUNT: i32 = 3_500;
const WALL_TYPE: u16 = 63;
const GRASS: u16 = 2;

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

/// `Main.tileSolid` during this pass.
fn solid_type(tile_type: u16) -> bool {
	!matches!(tile_type, 162 | 229 | 232 | 481 | 482 | 483 | 659) && is_solid(tile_type)
}

/// `WorldGen.SolidTile(i, j)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& solid_type(tile.tile_type)
		&& !SOLID_TOP.get(tile.tile_type as usize).copied().unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `WallID.Sets.CannotBeReplacedByWallSpread`.
fn cannot_be_replaced_by_wall_spread(wall_type: u16) -> bool {
	matches!(wall_type, 4 | 40 | 3 | 83 | 87 | 244 | 34)
}

/// `TileID.Sets.CanBeClearedDuringGeneration`.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400 | 401 | 397 | 398 | 399 | 404 | 368 | 367 | 41 | 43 | 44 | 481 | 482 | 483 | 226 | 237
	)
}

/// `WorldGen.Spread.Wall2(x, y, 63)`.
fn wall2(world: &mut World, x: i32, y: i32) {
	if !world.tiles.in_world(x, y, 1) {
		return;
	}
	let mut num2 = 0;
	let mut queue = VecDeque::new();
	queue.push_back((x, y));
	let mut processed = HashSet::new();

	while let Some((px, py)) = queue.pop_front() {
		if !world.tiles.in_world(px, py, 1) {
			continue;
		}
		if !processed.insert((px, py)) {
			continue;
		}
		let tile = *world
			.tiles
			.get(px, py)
			.expect("wall spread point is inside the world");
		if tile.wall == WALL_TYPE || cannot_be_replaced_by_wall_spread(tile.wall) {
			continue;
		}
		if !solid_tile(world, px, py) {
			// `WallSpreadStopsAtAir[63]` is true: an air cell with no wall ends
			// the spread without taking the wall.
			if tile.wall == 0 {
				continue;
			}
			num2 += 1;
			if num2 >= 5000 {
				continue;
			}
			world
				.tiles
				.get_mut(px, py)
				.expect("wall spread point is inside the world")
				.wall = WALL_TYPE;
			queue.push_back((px - 1, py));
			queue.push_back((px + 1, py));
			queue.push_back((px, py - 1));
			queue.push_back((px, py + 1));
			queue.push_back((px - 1, py - 1));
			queue.push_back((px + 1, py - 1));
			queue.push_back((px - 1, py + 1));
			queue.push_back((px + 1, py + 1));
			queue.push_back((px - 2, py));
			queue.push_back((px + 2, py));
		} else if tile.active {
			world
				.tiles
				.get_mut(px, py)
				.expect("wall spread point is inside the world")
				.wall = WALL_TYPE;
		}
	}
}

/// `WorldGen.countDirtTiles(x, y)` with `maxTileCount = 3500`.
fn count_dirt_tiles(world: &World, x: i32, y: i32) -> i32 {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut num_tile_count = 0;
	let mut counted = HashSet::new();
	let mut stack = vec![(x, y)];

	while num_tile_count < MAX_TILE_COUNT {
		let Some((cx, cy)) = stack.pop() else {
			break;
		};
		if cx <= 1 || cx >= max_x - 1 || cy <= 1 || cy >= max_y - 1 {
			num_tile_count = MAX_TILE_COUNT;
			break;
		}
		if counted.contains(&(cx, cy)) {
			continue;
		}
		let tile = world
			.tiles
			.get(cx, cy)
			.expect("dirt count point is inside the world");
		if tile.active && matches!(tile.tile_type, 147 | 161) {
			num_tile_count = MAX_TILE_COUNT;
			break;
		}
		if matches!(tile.wall, 244 | 83 | 3 | 187 | 216) {
			num_tile_count = MAX_TILE_COUNT;
			break;
		}
		if !solid_tile(world, cx, cy) && matches!(tile.wall, 2 | 59) {
			counted.insert((cx, cy));
			num_tile_count += 1;
			stack.push((cx - 1, cy));
			stack.push((cx + 1, cy));
			stack.push((cx, cy - 1));
			stack.push((cx, cy + 1));
			stack.push((cx - 1, cy - 1));
			stack.push((cx - 1, cy + 1));
			stack.push((cx + 1, cy - 1));
			stack.push((cx + 1, cy + 1));
			stack.push((cx - 2, cy));
			stack.push((cx + 2, cy));
		}
	}

	num_tile_count
}

/// `WorldGen.SpreadGrass(i, j, dirt: 0, grass: 2, repeat: true)`.
fn spread_grass(world: &mut World, i: i32, j: i32, grass_spread: &mut i32) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	let tile = *world
		.tiles
		.get(i, j)
		.expect("SpreadGrass centre is inside the world");
	if !tile.active || tile.tile_type != 0 {
		return;
	}
	// `dirt == 0`, so generation refuses to grow grass at or below the surface.
	if f64::from(j) >= world.main_world_surface {
		return;
	}

	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let min_x = (i - 1).max(0);
	let max_x_exclusive = (i + 2).min(max_x);
	let min_y = (j - 1).max(0);
	let max_y_exclusive = (j + 2).min(max_y);

	let mut flag = true;
	for k in min_x..max_x_exclusive {
		for l in min_y..max_y_exclusive {
			let tile = world
				.tiles
				.get(k, l)
				.expect("SpreadGrass probe is inside the world");
			if !tile.active || !solid_type(tile.tile_type) {
				flag = false;
			}
			if tile.liquid_type == 1 && tile.liquid > 0 {
				flag = true;
				// The oracle breaks only the inner loop.
				break;
			}
		}
	}
	if flag || !can_be_cleared(tile_type(world, i, j)) {
		return;
	}

	world
		.tiles
		.get_mut(i, j)
		.expect("SpreadGrass centre is inside the world")
		.tile_type = GRASS;

	for m in min_x..max_x_exclusive {
		for n in min_y..max_y_exclusive {
			let is_dirt = {
				let tile = world
					.tiles
					.get(m, n)
					.expect("SpreadGrass neighbour is inside the world");
				tile.active && tile.tile_type == 0
			};
			if is_dirt && *grass_spread < 1000 {
				*grass_spread += 1;
				spread_grass(world, m, n, grass_spread);
				*grass_spread -= 1;
			}
		}
	}
}

/// The `SurfaceDirtWallsToGrassWalls` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;

	for i in 50..max_x - 50 {
		let mut j = 0;
		while f64::from(j) < world_surface - 10.0 {
			if rng.next_below(4) == 0 {
				let mut flag = false;
				let mut num = -1;
				let mut num2 = -1;
				if active(world, i, j)
					&& tile_type(world, i, j) == GRASS
					&& matches!(wall(world, i, j), 2 | 63)
				{
					for k in i - 1..=i + 1 {
						for l in j - 1..=j + 1 {
							if wall(world, k, l) == 0 && !solid_tile(world, k, l) {
								flag = true;
							}
						}
					}
					if flag {
						for m in i - 1..=i + 1 {
							for n in j - 1..=j + 1 {
								if matches!(wall(world, m, n), 2 | 15) && !solid_tile(world, m, n) {
									num = m;
									num2 = n;
								}
							}
						}
					}
				}
				if flag && num > -1 && num2 > -1 && count_dirt_tiles(world, num, num2) < MAX_TILE_COUNT
				{
					wall2(world, num, num2);
				}
			}
			j += 1;
		}
	}

	let mut grass_spread = 0;
	for num3 in 5..max_x - 5 {
		let mut num4 = 10;
		while f64::from(num4) < world_surface - 1.0 {
			if wall(world, num3, num4) == 63 && rng.next_below(10) == 0 {
				world
					.tiles
					.get_mut(num3, num4)
					.expect("grass wall scan stays inside the world")
					.wall = 65;
			}
			if active(world, num3, num4) && tile_type(world, num3, num4) == 0 {
				let mut flag2 = false;
				'outer: for num5 in num3 - 1..=num3 + 1 {
					for num6 in num4 - 1..=num4 + 1 {
						if matches!(wall(world, num5, num6), 63 | 65) {
							flag2 = true;
							break 'outer;
						}
					}
				}
				if flag2 {
					spread_grass(world, num3, num4, &mut grass_spread);
				}
			}
			num4 += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{count_dirt_tiles, solid_tile, wall2};
	use crate::worldgen::World;

	#[test]
	fn wall2_stops_at_air_and_respects_protected_walls() {
		let mut world = World::new(20, 20, 1);
		for y in 5..10 {
			world.tiles.get_mut(10, y).unwrap().wall = 2;
		}
		// A protected wall is skipped and does not propagate.
		world.tiles.get_mut(10, 7).unwrap().wall = 3;
		wall2(&mut world, 10, 5);

		// The protected wall stops propagation, so rows below it keep wall 2.
		assert_eq!(world.tiles.get(10, 5).unwrap().wall, 63);
		assert_eq!(world.tiles.get(10, 6).unwrap().wall, 63);
		assert_eq!(world.tiles.get(10, 7).unwrap().wall, 3);
		assert_eq!(world.tiles.get(10, 8).unwrap().wall, 2);
		assert_eq!(world.tiles.get(10, 9).unwrap().wall, 2);
		// No propagation into the open air.
		assert_eq!(world.tiles.get(9, 5).unwrap().wall, 0);
		assert_eq!(world.tiles.get(10, 4).unwrap().wall, 0);
	}

	#[test]
	fn wall2_sets_solid_active_tiles_without_spreading() {
		let mut world = World::new(20, 20, 1);
		world.tiles.get_mut(10, 10).unwrap().wall = 2;
		let solid = world.tiles.get_mut(11, 10).unwrap();
		solid.active = true;
		solid.tile_type = 1;
		wall2(&mut world, 10, 10);

		assert_eq!(world.tiles.get(10, 10).unwrap().wall, 63);
		assert_eq!(world.tiles.get(11, 10).unwrap().wall, 63);
		assert_eq!(world.tiles.get(12, 10).unwrap().wall, 0);
	}

	#[test]
	fn count_dirt_tiles_aborts_on_world_border() {
		let mut world = World::new(20, 20, 1);
		world.tiles.get_mut(5, 5).unwrap().wall = 2;
		assert_eq!(count_dirt_tiles(&world, 5, 5), 1);
		assert_eq!(count_dirt_tiles(&world, 1, 5), 3500);
	}

	#[test]
	fn solid_type_uses_this_pass_overrides() {
		let mut world = World::new(20, 20, 1);
		for (x, tile_type) in [(5, 1), (6, 162), (7, 484)] {
			let tile = world.tiles.get_mut(x, 5).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		assert!(solid_tile(&world, 5, 5));
		assert!(!solid_tile(&world, 6, 5));
		assert!(solid_tile(&world, 7, 5));
	}
}
