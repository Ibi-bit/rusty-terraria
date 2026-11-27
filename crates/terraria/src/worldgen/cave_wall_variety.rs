//! Pass 56: `CaveWallVariety` (the 57th pass).
//!
//! Ports the inline `GenPassNameID.CaveWallVariety` callback. Only the
//! normal-seed branch runs: `Skyblock.denyAllGeneration` and `remixWorldGen`
//! are off. The `Terraria.WorldBuilding` flood-fill/outline machinery is
//! reduced to the actions this pass chains.
//!
//! `Actions.PlaceWall` calls `WorldGen.SquareWallFrame`, whose centre
//! `Framing.WallFrame` draws a frame number from `genRand`; the draws are
//! modelled even though wall frames are not recorded, because they advance the
//! same RNG stream the next `RandomWorldPoint` uses.

use std::collections::{HashSet, VecDeque};

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const STONE: u16 = 1;
const JUNGLE_GRASS: u16 = 60;
/// `WorldGen.shimmerSafetyDistance`.
const SHIMMER_SAFETY_DISTANCE: f64 = 150.0;
/// `ShapeFloodFill(1000)`.
const MAX_FLOOD_ACTIONS: i32 = 1000;
/// `Main.wallLargeFrames` non-zero entries, which skip the random frame draw.
const LARGE_FRAME_WALLS: [u16; 22] = [
	146, 147, 167, 179, 185, 224, 274, 323, 324, 325, 326, 327, 328, 329, 330, 354, 355, 358, 359,
	362, 363, 366,
];
/// `Modifiers.SkipWalls(87, 86, 244)`.
const SKIP_WALLS: [u16; 3] = [87, 86, 244];
/// `Modifiers.IsTouching(true, 147, 161, 396, 397, 70, 191)`.
const TOUCHING_TILES: [u16; 6] = [147, 161, 396, 397, 70, 191];
/// `Modifiers.IsTouching.DIRECTIONS`.
const DIRECTIONS: [(i32, i32); 8] = [
	(0, -1),
	(1, 0),
	(-1, 0),
	(0, 1),
	(-1, -1),
	(1, -1),
	(-1, 1),
	(1, 1),
];
/// `ModShapes.OuterOutline.POINT_OFFSETS` pairs.
const OUTLINE_OFFSETS: [(i32, i32); 8] = [
	(1, 0),
	(-1, 0),
	(0, 1),
	(0, -1),
	(1, 1),
	(1, -1),
	(-1, 1),
	(-1, -1),
];

/// `WorldGen.SolidOrSlopedTile` (platforms excluded).
fn solid_or_sloped(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
			&& !world.tiles.in_active(x, y)
	})
}

/// `Modifiers.IsNotSolid`.
fn is_not_solid(world: &World, x: i32, y: i32) -> bool {
	!solid_or_sloped(world, x, y)
}

/// `Modifiers.IsTouching(true, 147, 161, 396, 397, 70, 191)`.
fn touches(world: &World, x: i32, y: i32) -> bool {
	DIRECTIONS.iter().any(|&(dx, dy)| {
		world.tiles.get(x + dx, y + dy).is_some_and(|tile| {
			tile.active && TOUCHING_TILES.contains(&tile.tile_type)
		})
	})
}

struct FloodResult {
	/// Cells relative to the flood origin, in `ShapeData` insertion order.
	data: Vec<(i32, i32)>,
	completed: bool,
	found_invalid: bool,
}

/// `ShapeFloodFill(1000)` with the actions this pass chains.
fn flood_fill(world: &World, origin: (i32, i32)) -> FloodResult {
	let width = world.tiles.width;
	let height = world.tiles.height;
	let mut queue = VecDeque::new();
	let mut visited = HashSet::new();
	queue.push_back(origin);
	let mut remaining = MAX_FLOOD_ACTIONS;
	let mut data = Vec::new();
	let mut found_invalid = false;

	while remaining > 0 {
		let Some((x, y)) = queue.pop_front() else {
			break;
		};
		if visited.contains(&(x, y)) {
			continue;
		}
		if !is_not_solid(world, x, y) {
			continue;
		}
		visited.insert((x, y));
		remaining -= 1;
		data.push((x - origin.0, y - origin.1));
		if touches(world, x, y) {
			found_invalid = true;
		}
		if x + 1 < width - 1 {
			queue.push_back((x + 1, y));
		}
		if x - 1 >= 1 {
			queue.push_back((x - 1, y));
		}
		if y + 1 < height - 1 {
			queue.push_back((x, y + 1));
		}
		if y - 1 >= 1 {
			queue.push_back((x, y - 1));
		}
	}

	// `ShapeFloodFill` re-enqueues one unvisited cell and reports incomplete.
	while let Some(item) = queue.pop_front() {
		if !visited.contains(&item) {
			queue.push_back(item);
			break;
		}
	}

	FloodResult {
		data,
		completed: queue.is_empty(),
		found_invalid,
	}
}

/// `Framing.WallFrame`, with only the RNG draw modelled.
fn wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32, reset_frame: bool) {
	if x <= 0 || y <= 0 || x >= world.tiles.width - 1 || y >= world.tiles.height - 1 {
		return;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	let wall = tile.wall;
	if wall == 0 || LARGE_FRAME_WALLS.contains(&wall) {
		return;
	}
	if reset_frame {
		rng.next_range(0, 3);
		if wall == 21 {
			rng.next_below(2);
		}
	}
}

/// `WorldGen.SquareWallFrame`; only the centre resets its frame.
fn square_wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	for dx in -1..=1 {
		for dy in -1..=1 {
			wall_frame(world, rng, x + dx, y + dy, dx == 0 && dy == 0);
		}
	}
}

/// `Actions.PlaceWall` after `Modifiers.SkipWalls` has passed.
fn place_wall(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, wall: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.wall = wall;
	}
	square_wall_frame(world, rng, x, y);
	square_wall_frame(world, rng, x + 1, y);
	square_wall_frame(world, rng, x - 1, y);
	square_wall_frame(world, rng, x, y - 1);
	square_wall_frame(world, rng, x, y + 1);
}

/// Applies `Modifiers.SkipWalls` then `Actions.PlaceWall`.
fn try_place(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, wall: u16) {
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	if SKIP_WALLS.contains(&tile.wall) {
		return;
	}
	place_wall(world, rng, x, y, wall);
}

/// `ModShapes.OuterOutline(shape_data, useDiagonals: true, useInterior: true)`.
fn place_outline(
	world: &mut World,
	rng: &mut UnifiedRandom,
	origin: (i32, i32),
	data: &[(i32, i32)],
	membership: &HashSet<(i32, i32)>,
	wall: u16,
) {
	for &(dx, dy) in data {
		try_place(world, rng, origin.0 + dx, origin.1 + dy, wall);
		for &(ox, oy) in &OUTLINE_OFFSETS {
			if !membership.contains(&(dx + ox, dy + oy)) {
				try_place(world, rng, origin.0 + dx + ox, origin.1 + dy + oy, wall);
			}
		}
	}
}

/// `WorldGen.RandomWorldPoint(top, 2, 190, 2)`.
fn random_world_point(
	rng: &mut UnifiedRandom,
	max_x: i32,
	max_y: i32,
	top: i32,
) -> (i32, i32) {
	let x = rng.next_range(2, max_x - 2);
	let y = rng.next_range(top, max_y - 190);
	(x, y)
}

fn shimmer_distance(world: &World, point: (i32, i32)) -> f64 {
	let dx = f64::from(point.0) - world.gen.shimmer_x;
	let dy = f64::from(point.1) - world.gen.shimmer_y;
	(dx * dx + dy * dy).sqrt()
}

/// The `GenPassNameID.CaveWallVariety` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num = f64::from(max_x) * f64::from(max_y) / 5_040_000.0;
	let mut remaining = (300.0 * num) as i32;
	let mut attempts = 100_000;
	let top = world.gen.world_surface as i32;

	while remaining > 0 && attempts > 0 {
		let mut point = random_world_point(rng, max_x, max_y, top);
		while shimmer_distance(world, point) < SHIMMER_SAFETY_DISTANCE {
			point = random_world_point(rng, max_x, max_y, top);
		}

		let Some(tile) = world.tiles.get(point.0, point.1).copied() else {
			continue;
		};
		let Some(above) = world.tiles.get(point.0, point.1 - 1).copied() else {
			continue;
		};
		if !tile.active {
			continue;
		}

		let is_jungle = tile.tile_type == JUNGLE_GRASS;
		let wall: u16 = if is_jungle {
			(204 + rng.next_below(4)) as u16
		} else if tile.tile_type == STONE && above.wall == 0 {
			if f64::from(point.1) < world.gen.rock_layer {
				(196 + rng.next_below(4)) as u16
			} else if point.1 >= world.gen.lava_line {
				(208 + rng.next_below(4)) as u16
			} else {
				(212 + rng.next_below(4)) as u16
			}
		} else {
			0
		};

		if wall == 0 || above.active {
			continue;
		}

		let flood = flood_fill(world, (point.0, point.1 - 1));
		if flood.data.len() > 50 && flood.completed && !flood.found_invalid {
			let membership: HashSet<(i32, i32)> = flood.data.iter().copied().collect();
			place_outline(
				world,
				rng,
				(point.0, point.1),
				&flood.data,
				&membership,
				wall,
			);
			remaining -= 1;
		} else {
			attempts -= 1;
		}
	}
}
