//! Pass 67: `CaveWallsInEnclosedSpaces` (the 68th pass).
//!
//! Ports the inline `GenPassNameID.CaveWallsInEnclosedSpaces` callback. Only
//! the normal-seed branch runs: `Skyblock.denyAllGeneration` and
//! `remixWorldGen` are off. The helper recursion (`countTiles`, `Spread.Wall`
//! and `Spread.Wall2`) is reduced to the actions this pass reaches.

use std::collections::{HashSet, VecDeque};

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `WorldGen.maxTileCount` for both `countTiles` loops.
const MAX_TILE_COUNT: i32 = 1500;
/// `WorldGen.maxWallOut2`.
const MAX_WALL_OUT: i32 = 5000;
/// `WallID.Sets.CannotBeReplacedByWallSpread`.
const CANNOT_BE_REPLACED: [u16; 7] = [3, 4, 34, 40, 83, 87, 244];

/// `Main.tileSolid` at the start of this pass. The callback immediately sets
/// 162/226/232; the other values are the overrides earlier passes left behind.
fn tile_solid(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		56 | 162 | 190 | 192 | 225 | 232 | 379 | 481 | 482 | 483 | 484 | 659
	) && crate::world::tile_traits::is_solid(tile_type)
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	tile.active
		&& tile_solid(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `Main.wallHouse` before this pass.
fn wall_house(wall: u16) -> bool {
	matches!(
		wall,
		1 | 4
			| 5
			| 6
			| 10
			| 11
			| 12
			| 16..=27
			| 29..=39
			| 41..=47
			| 60
			| 66..=68
			| 72..=78
			| 82
			| 84
			| 85
			| 88..=93
			| 100..=169
			| 172..=177
			| 179
			| 181..=184
			| 186
			| 224..=243
			| 245..=348
			| 351..=366
	)
}

/// The global counters `WorldGen.countTiles` resets on each call.
struct CountState {
	num_tile_count: i32,
	lava_count: i32,
	ice_count: i32,
	sand_count: i32,
	rock_count: i32,
	shroom_count: i32,
	counted: HashSet<(i32, i32)>,
}

impl CountState {
	fn new() -> Self {
		Self {
			num_tile_count: 0,
			lava_count: 0,
			ice_count: 0,
			sand_count: 0,
			rock_count: 0,
			shroom_count: 0,
			counted: HashSet::new(),
		}
	}
}

/// `WorldGen.countTiles`.
fn count_tiles(
	world: &World,
	state: &mut CountState,
	x: i32,
	y: i32,
	jungle: bool,
	lava_ok: bool,
) -> i32 {
	state.num_tile_count = 0;
	state.shroom_count = 0;
	state.lava_count = 0;
	state.ice_count = 0;
	state.sand_count = 0;
	state.rock_count = 0;
	state.counted.clear();
	next_count(world, state, x, y, jungle, lava_ok);
	state.num_tile_count
}

/// `WorldGen.nextCount`.
fn next_count(
	world: &World,
	state: &mut CountState,
	x: i32,
	y: i32,
	jungle: bool,
	lava_ok: bool,
) {
	if state.num_tile_count >= MAX_TILE_COUNT {
		return;
	}
	let width = world.tiles.width;
	let height = world.tiles.height;
	if x <= 1 || x >= width - 1 || y <= 1 || y >= height - 1 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if state.counted.contains(&(x, y)) {
		return;
	}
	let tile = world.tiles.get(x, y).expect("nextCount is inside the world");
	if tile.wall == 244 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.liquid_type == 3 && tile.liquid > 0 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if !jungle {
		if tile.wall != 0 {
			state.num_tile_count = MAX_TILE_COUNT;
			return;
		}
		if lava_ok {
			if tile.liquid_type == 1 && tile.liquid > 0 {
				state.lava_count += 1;
			}
		} else if tile.liquid_type == 1 && tile.liquid > 0 {
			state.lava_count += 1;
			state.num_tile_count = MAX_TILE_COUNT;
			return;
		}
	}
	if tile.active {
		if tile.tile_type == 70 {
			state.shroom_count += 1;
		}
		if tile.tile_type == 1 {
			state.rock_count += 1;
		}
		if matches!(tile.tile_type, 147 | 161) {
			state.ice_count += 1;
		}
		if matches!(tile.tile_type, 53 | 396 | 397) {
			state.sand_count += 1;
		}
	}
	if !solid_tile(world, x, y) {
		state.counted.insert((x, y));
		state.num_tile_count += 1;
		next_count(world, state, x - 1, y, jungle, lava_ok);
		next_count(world, state, x + 1, y, jungle, lava_ok);
		next_count(world, state, x, y - 1, jungle, lava_ok);
		next_count(world, state, x, y + 1, jungle, lava_ok);
	}
}

/// `WorldGen.Spread.Wall`.
fn spread_wall(world: &mut World, x: i32, y: i32, wall_type: u16) {
	if !world.tiles.in_world(x, y, 0) {
		return;
	}
	let mut visited: HashSet<(i32, i32)> = HashSet::new();
	let mut next = VecDeque::new();
	next.push_back((x, y));

	while !next.is_empty() {
		let mut list = std::mem::take(&mut next);
		while let Some(item) = list.pop_front() {
			let (item_x, item_y) = item;
			if !world.tiles.in_world(item_x, item_y, 1) {
				continue;
			}
			visited.insert(item);
			let solid = solid_tile(world, item_x, item_y);
			let wall = world
				.tiles
				.get(item_x, item_y)
				.expect("spread wall item is inside the world")
				.wall;
			if solid || wall != 0 {
				let tile = world
					.tiles
					.get_mut(item_x, item_y)
					.expect("spread wall item is inside the world");
				if tile.active && tile.wall == 0 {
					tile.wall = wall_type;
				}
				continue;
			}
			world
				.tiles
				.get_mut(item_x, item_y)
				.expect("spread wall item is inside the world")
				.wall = wall_type;
			for neighbor in [
				(item_x - 1, item_y),
				(item_x + 1, item_y),
				(item_x, item_y - 1),
				(item_x, item_y + 1),
			] {
				if !visited.contains(&neighbor) {
					next.push_back(neighbor);
				}
			}
		}
	}
}

/// `WorldGen.Spread.Wall2` for wall 15: `WallSpreadStopsAtAir[15]` is false,
/// so only the four orthogonal neighbours are explored.
fn spread_wall2(world: &mut World, x: i32, y: i32, wall_type: u16) {
	if !world.tiles.in_world(x, y, 0) {
		return;
	}
	let mut number = 0;
	let mut visited: HashSet<(i32, i32)> = HashSet::new();
	let mut next = VecDeque::new();
	next.push_back((x, y));

	while !next.is_empty() {
		let mut list = std::mem::take(&mut next);
		while let Some(item) = list.pop_front() {
			let (item_x, item_y) = item;
			if !world.tiles.in_world(item_x, item_y, 1) {
				continue;
			}
			visited.insert(item);
			let solid = solid_tile(world, item_x, item_y);
			let wall = world
				.tiles
				.get(item_x, item_y)
				.expect("spread wall item is inside the world")
				.wall;
			if wall == wall_type || CANNOT_BE_REPLACED.contains(&wall) {
				continue;
			}
			if !solid {
				number += 1;
				if number >= MAX_WALL_OUT {
					continue;
				}
				world
					.tiles
					.get_mut(item_x, item_y)
					.expect("spread wall item is inside the world")
					.wall = wall_type;
				for neighbor in [
					(item_x - 1, item_y),
					(item_x + 1, item_y),
					(item_x, item_y - 1),
					(item_x, item_y + 1),
				] {
					if !visited.contains(&neighbor) {
						next.push_back(neighbor);
					}
				}
			} else {
				let tile = world
					.tiles
					.get_mut(item_x, item_y)
					.expect("spread wall item is inside the world");
				if tile.active {
					tile.wall = wall_type;
				}
			}
		}
	}
}

/// The `GenPassNameID.CaveWallsInEnclosedSpaces` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let first_count = (f64::from(max_x) * 0.04) as i32;
	let mut state = CountState::new();
	for _ in 0..first_count {
		let mut retry = 0;
		let mut x = rng.next_range(200, max_x - 200);
		let mut y = rng.next_range(
			(world.main_world_surface + world.main_rock_layer) as i32 / 2,
			max_y - 220,
		);
		let mut count = count_tiles(world, &mut state, x, y, false, true);
		while (count >= MAX_TILE_COUNT || count < 10) && retry < 500 {
			retry += 1;
			x = rng.next_range(200, max_x - 200);
			y = rng.next_range(
				(world.main_world_surface + world.main_rock_layer) as i32 / 2,
				max_y - 220,
			);
			count = count_tiles(world, &mut state, x, y, false, true);
		}
		if retry < 500 {
			let mut wall_type = rng.next_below(2);
			if f64::from(state.shroom_count) > f64::from(state.rock_count) * 0.75 {
				wall_type = 80;
			} else if state.ice_count > 0 {
				wall_type = match wall_type {
					0 => 40,
					1 => 71,
					_ => wall_type,
				};
			} else if state.lava_count > 0 {
				wall_type = 79;
			} else {
				wall_type = match rng.next_below(4) {
					0 => 59,
					1 => 61,
					2 => 170,
					3 => 171,
					_ => wall_type,
				};
			}
			spread_wall(world, x, y, wall_type as u16);
		}
	}

	let second_count = (f64::from(max_x) * 0.02) as i32;
	for _ in 0..second_count {
		let mut retry = 0;
		let mut x = rng.next_range(200, max_x - 200);
		let mut y = rng.next_range(world.main_world_surface as i32, world.gen.lava_line);
		let mut count = 0;
		if world.tiles.get(x, y).expect("wall probe inside world").wall == 64 {
			count = count_tiles(world, &mut state, x, y, true, false);
		}
		while (count >= MAX_TILE_COUNT || count < 10) && retry < 1000 {
			retry += 1;
			x = rng.next_range(200, max_x - 200);
			y = rng.next_range(world.main_world_surface as i32, world.gen.lava_line);
			let wall = world.tiles.get(x, y).expect("wall probe inside world").wall;
			if !wall_house(wall) && wall != 244 {
				count = if wall == 64 {
					count_tiles(world, &mut state, x, y, true, false)
				} else {
					0
				};
			}
		}
		if retry < 1000 {
			spread_wall2(world, x, y, 15);
		}
	}
}
