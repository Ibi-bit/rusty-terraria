//! Pass `QuickCleanup` (index 74 in `AddPasses`, index 70 in the replay
//! harness).
//!
//! Ports the inline `GenPassNameID.QuickCleanup` callback. Only the
//! normal-seed branch is reachable: `notTheBees` and
//! `SecretSeed.roundLandmasses` are off, and `Main.dualDungeonsSeed` is false.
//!
//! `Main.tileSolid` is live in the oracle. Entering this pass 130 and 137 are
//! still solid, then the pass clears them for its `SolidTile` checks and
//! restores them at the end. The other entries relevant to those checks have
//! been left by earlier passes: 162, 190, 192, 225, 232, 481-484 and 659 are
//! non-solid; 379 was restored by `UndergroundJungleTrees`.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

const BEACH_DISTANCE: i32 = 380;

/// `Main.tileSolid[type]` during this pass; 130 and 137 are cleared by the
/// pass itself and the rest are the state left by the preceding passes.
fn solid_type(tile_type: u16) -> bool {
	if matches!(
		tile_type,
		130 | 137 | 162 | 190 | 192 | 225 | 232 | 481 | 482 | 483 | 484 | 659
	) {
		false
	} else {
		is_solid(tile_type)
	}
}

/// `WorldGen.SolidTile`: active solid, not a top-only solid, not a half brick,
/// not sloped, not inactive.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& solid_type(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
	let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
	if f64::from(y) > ocean_level {
		return false;
	}
	x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE
}

/// `Tile.topSlope()`.
fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 1 | 2)
}

/// `Tile.bottomSlope()`.
fn bottom_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 3 | 4)
}

/// `Tile.ClearSlope()`.
fn clear_slope(world: &mut World, x: i32, y: i32) {
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// `TileID.Sets.SaveSlopes`, computed from the default solidity array.
fn save_slopes(tile_type: u16) -> bool {
	is_solid(tile_type) || matches!(tile_type, 131 | 336 | 340 | 341 | 342 | 343 | 344 | 351)
}

/// `TileID.Sets.Platforms`.
fn is_platform(tile_type: u16) -> bool {
	matches!(tile_type, 19 | 427 | 435 | 436 | 437 | 438 | 439)
}

/// `TileID.Sets.CanBeClearedDuringGeneration`.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400 | 401 | 397 | 398 | 399 | 404 | 368 | 367 | 41 | 43 | 44 | 481 | 482 | 483 | 226 | 237
	)
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;

	for i in 20..max_x - 20 {
		for j in 20..max_y - 20 {
			if ocean_depths(world, i, j) {
				let tile = *world.tiles.get(i, j).expect("cleanup tile");
				if tile.liquid > 0 && tile.liquid_type != 0 {
					world.tiles.get_mut(i, j).expect("cleanup tile").liquid_type = 0;
				}
			}

			if f64::from(j) < world_surface
				&& ocean_depths(world, i, j)
				&& world.tiles.get(i, j).expect("cleanup tile").tile_type == 53
				&& world.tiles.get(i, j).expect("cleanup tile").active
			{
				if bottom_slope(world, i, j) {
					world.tiles.set_slope(i, j, 0);
				}
				let mut k = j + 1;
				loop {
					let end = j + rng.next_range(4, 7);
					if k >= end {
						break;
					}
					let first = *world.tiles.get(i, k).expect("cleanup tile");
					if first.active && (first.tile_type == 397 || first.tile_type == 53) {
						break;
					}
					let second = *world.tiles.get(i, k + 1).expect("cleanup tile");
					if second.active
						&& (second.tile_type == 397
							|| second.tile_type == 53
							|| second.tile_type == 495)
					{
						break;
					}
					let third = *world.tiles.get(i, k + 2).expect("cleanup tile");
					if third.active
						&& (third.tile_type == 397
							|| third.tile_type == 53
							|| third.tile_type == 495)
					{
						break;
					}
					{
						let tile = world.tiles.get_mut(i, k).expect("cleanup tile");
						tile.tile_type = 0;
						tile.active = true;
					}
					world.tiles.set_half_brick(i, k, false);
					world.tiles.set_slope(i, k, 0);
					k += 1;
				}
			}

			let wall = world.tiles.get(i, j).expect("cleanup tile").wall;
			if wall == 187 || wall == 216 {
				let tile_type = world.tiles.get(i, j).expect("cleanup tile").tile_type;
				if tile_type == 59 || tile_type == 123 || tile_type == 224 {
					world.tiles.get_mut(i, j).expect("cleanup tile").tile_type = 397;
				}
				let tile_type = world.tiles.get(i, j).expect("cleanup tile").tile_type;
				if tile_type == 368 || tile_type == 367 {
					world.tiles.get_mut(i, j).expect("cleanup tile").tile_type = 397;
				}
				// `Main.dualDungeonsSeed` is false.
				if f64::from(j) <= rock_layer {
					world.tiles.get_mut(i, j).expect("cleanup tile").liquid = 0;
				} else if world.tiles.get(i, j).expect("cleanup tile").liquid > 0 {
					let tile = world.tiles.get_mut(i, j).expect("cleanup tile");
					tile.liquid = u8::MAX;
					tile.liquid_type = 1;
				}
			}

			if f64::from(j) < world_surface
				&& world.tiles.get(i, j).expect("cleanup tile").active
				&& world.tiles.get(i, j).expect("cleanup tile").tile_type == 53
				&& world.tiles.get(i, j + 1).expect("cleanup tile").wall == 0
				&& !solid_tile(world, i, j + 1)
			{
				let mut num = 0u16;
				let num2 = 3;
				for l in i - num2..=i + num2 {
					for m in j - num2..=j + num2 {
						let found = world.tiles.get(l, m).expect("cleanup tile").wall;
						if found > 0 {
							num = found;
							break;
						}
					}
				}
				if num > 0 {
					world.tiles.get_mut(i, j + 1).expect("cleanup tile").wall = num;
					if world.tiles.get(i, j).expect("cleanup tile").wall == 0 {
						world.tiles.get_mut(i, j).expect("cleanup tile").wall = num;
					}
				}
			}

			let tile = *world.tiles.get(i, j).expect("cleanup tile");
			if !tile.active || !save_slopes(tile.tile_type) {
				clear_slope(world, i, j);
			} else if !is_platform(tile.tile_type) && can_be_cleared(tile.tile_type) {
				if top_slope(world, i, j) || world.tiles.half_brick(i, j) {
					if tile.tile_type != 225 || !world.tiles.half_brick(i, j) {
						if !solid_tile(world, i, j + 1) {
							world.tiles.get_mut(i, j).expect("cleanup tile").active = false;
						}
						if world.tiles.get(i + 1, j).expect("cleanup tile").tile_type == 137
							|| world.tiles.get(i - 1, j).expect("cleanup tile").tile_type == 137
						{
							world.tiles.get_mut(i, j).expect("cleanup tile").active = false;
						}
					}
				} else if bottom_slope(world, i, j) {
					if !solid_tile(world, i, j - 1) {
						world.tiles.get_mut(i, j).expect("cleanup tile").active = false;
					}
					if world.tiles.get(i + 1, j).expect("cleanup tile").tile_type == 137
						|| world.tiles.get(i - 1, j).expect("cleanup tile").tile_type == 137
					{
						world.tiles.get_mut(i, j).expect("cleanup tile").active = false;
					}
				}
			}
		}
	}
}
