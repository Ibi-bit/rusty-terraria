//! Pass 72: `Hellforges`.
//!
//! Ports the inline `GenPassNameID.Hellforges` callback and the `PlaceTile`
//! path it reaches for type 77: the target tile is cleared when empty, then
//! `Place3x2` places the 3x2 forge. The normal-seed branch runs
//! (`Skyblock.denyAllGeneration` is false).

use super::World;
use crate::placement;
use crate::utilities::UnifiedRandom;

const HELLFORGE: u16 = 77;
const MAX_ATTEMPTS: i32 = 10_000;

/// `TileID.Sets.Platforms`.
fn is_platform(tile_type: u16) -> bool {
	matches!(tile_type, 19 | 427 | 435..=439)
}

/// `WorldGen.SolidTile2(int i, int j)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	if !tile.active || !world.is_solid(tile.tile_type) {
		return false;
	}
	let slope = world.tiles.slope(x, y);
	let half_brick = world.tiles.half_brick(x, y);
	let platform_top = is_platform(tile.tile_type) && (slope == 1 || slope == 2);
	(platform_top || slope == 0) && !half_brick && !world.tiles.in_active(x, y)
}

/// `WorldGen.Place3x2` for the hellforge (`style` only selects frames).
fn place_3x2(world: &mut World, x: i32, y: i32) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if x < 5 || x > max_x - 5 || y < 5 || y > max_y - 5 {
		return false;
	}
	for i in x - 1..=x + 1 {
		for j in y - 1..=y {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return false;
			}
		}
		if !solid_tile2(world, i, y + 1) {
			return false;
		}
	}
	for i in x - 1..=x + 1 {
		for j in y - 1..=y {
			let tile = world.tiles.get_mut(i, j).expect("3x2 forge in world");
			tile.active = true;
			tile.tile_type = HELLFORGE;
			let frame_x = (i - (x - 1)) * 18;
			let frame_y = if j == y - 1 { 0 } else { 18 };
			world.tiles.set_frame(i, j, frame_x as i16, frame_y);
		}
	}
	true
}

/// `WorldGen.PlaceTile(i, j, 77)` reduced to the reachable type-77 path.
fn place_tile(world: &mut World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}
	let target = *world.tiles.get(x, y).expect("in-world target");
	if !target.active {
		// `tile.Clear(Tile | TilePaint | Slope)`: wall and liquid survive.
		let tile = world.tiles.get_mut(x, y).expect("in-world target");
		tile.active = false;
		tile.tile_type = 0;
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
	} else if !placement::is_frame_important(target.tile_type) {
		// `ResetsHalfBrickPlacementAttempt[77]` is true.
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_frame(x, y, 0, 0);
	}

	place_3x2(world, x, y);
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && tile.tile_type == HELLFORGE)
}

/// The `GenPassNameID.Hellforges` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let count = world.tiles.width / 200;
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	for _ in 0..count {
		let mut done = false;
		let mut attempts = 0;
		while !done {
			let x = rng.next_range(1, max_x);
			let mut j = rng.next_range(max_y - 250, max_y - 30);
			if world
				.tiles
				.get(x, j)
				.is_some_and(|tile| tile.wall == 13 || tile.wall == 14)
			{
				while !world
					.tiles
					.get(x, j)
					.is_some_and(|tile| tile.active)
					&& j < max_y - 20
				{
					j += 1;
				}
				j -= 1;
				place_tile(world, x, j);
				if world
					.tiles
					.get(x, j)
					.is_some_and(|tile| tile.tile_type == HELLFORGE)
				{
					done = true;
				} else {
					attempts += 1;
					if attempts >= MAX_ATTEMPTS {
						done = true;
					}
				}
			}
		}
	}
}
