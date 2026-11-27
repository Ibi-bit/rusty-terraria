//! Pass 54: `Waterfalls`.
//!
//! Ports the inline `GenPassNameID.Waterfalls` callback. Only the normal-seed
//! branch runs: `Skyblock.denySomeGeneration` is off. `isGeneratingOrLoadingWorld`
//! is true, so `PoundTile` only toggles `halfBrick`.
//!
//! `Main.tileSolid[191]` is false for the duration of the pass, so the two
//! `SolidTile` scans treat living-wood blocks as non-solid.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

/// `TileID.Sets.IsATreeTrunk`.
const TREE_TRUNKS: [u16; 12] = [5, 72, 583, 584, 585, 586, 587, 588, 589, 596, 616, 634];

/// `TileID.Sets.Boulders`.
const BOULDERS: [u16; 10] = [138, 484, 664, 665, 711, 712, 713, 714, 715, 716];

fn tile_active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_liquid(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.get(x, y).map_or(0, |tile| tile.liquid)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

/// `WorldGen.SolidTile` with `Main.tileSolid[191] = false`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	let solid = if tile.tile_type == 191 {
		false
	} else {
		world.is_solid(tile.tile_type)
	};
	tile.active
		&& solid
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

fn forbids_sloping(tile_type: u16) -> bool {
	matches!(
		tile_type,
		21 | 26 | 77 | 88 | 235 | 237 | 441 | 467 | 468 | 470 | 475 | 488 | 597
	)
}

/// `WorldGen.CanKillTile(i, j)`.
fn can_kill_tile(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if !tile.active || tile.wall == 350 {
		return false;
	}
	if y >= 1 {
		if let Some(above) = world.tiles.get(x, y - 1) {
			if above.active {
				let above_type = above.tile_type;
				let above_frame_x = world.tiles.frame_x(x, y - 1);
				let above_frame_y = world.tiles.frame_y(x, y - 1);
				if TREE_TRUNKS.contains(&above_type)
					&& tile.tile_type != above_type
					&& (above_frame_x != 66 || above_frame_y < 0 || above_frame_y > 44)
					&& (above_frame_x != 88 || above_frame_y < 66 || above_frame_y > 110)
					&& above_frame_y < 198
				{
					return false;
				}
				match above_type {
					323 => {
						if tile.tile_type != above_type
							&& (above_frame_x == 66 || above_frame_x == 220)
						{
							return false;
						}
					}
					21 | 26 | 72 | 77 | 88 | 467 | 488 => {
						if tile.tile_type != above_type {
							return false;
						}
					}
					80 => {
						if tile.tile_type != above_type {
							let num = above_frame_x / 18;
							if num <= 1 || num == 4 || num == 5 {
								return false;
							}
						}
					}
					_ => {}
				}
			}
		}
	}
	// `Chest.CanDestroyChest` is true for the empty generated chests this pass
	// reaches; boulders, doors and the non-solid object types are rejected
	// before this check.
	true
}

/// `WorldGen.CanPoundTile` while `isGeneratingOrLoadingWorld` is true.
fn can_pound_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if matches!(
		tile.tile_type,
		10 | 48 | 137 | 232 | 380 | 387 | 388 | 476 | 484
	) {
		return false;
	}
	if BOULDERS.contains(&tile.tile_type) {
		return false;
	}
	if tile.tile_type == 190 || tile.tile_type == 30 {
		return false;
	}
	if world
		.tiles
		.get(x, y - 1)
		.is_some_and(|above| above.active && forbids_sloping(above.tile_type))
	{
		return false;
	}
	can_kill_tile(world, x, y)
}

/// `WorldGen.PoundTile` during world generation.
fn pound_tile(world: &mut World, x: i32, y: i32) {
	if !can_pound_tile(world, x, y) {
		return;
	}
	let half = world.tiles.half_brick(x, y);
	world.tiles.set_half_brick(x, y, !half);
}

/// The `GenPassNameID.Waterfalls` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	for i in 20..max_x - 20 {
		for j in 20..max_y - 20 {
			if solid_tile(world, i, j)
				&& !tile_active(world, i - 1, j)
				&& solid_tile(world, i, j + 1)
				&& !tile_active(world, i + 1, j)
				&& (tile_liquid(world, i - 1, j) > 0 || tile_liquid(world, i + 1, j) > 0)
			{
				let mut flag = true;
				let num2 = rng.next_range(8, 20);
				let num3 = rng.next_range(8, 20);
				let num2 = j - num2;
				let num3 = num3 + j;
				for k in num2..=num3 {
					if tile_active(world, i, k) && world.tiles.half_brick(i, k) {
						flag = false;
					}
				}
				let tile_type = tile_type(world, i, j);
				if (tile_type == 75 || tile_type == 76) && rng.next_below(10) != 0 {
					flag = false;
				}
				if flag {
					pound_tile(world, i, j);
				}
			}
		}
	}

	for l in 20..max_x - 20 {
		for m in 20..max_y - 20 {
			let current = tile_type(world, l, m);
			if current != 48 && current != 232 && solid_tile(world, l, m) && solid_tile(world, l, m + 1)
			{
				if !solid_tile(world, l + 1, m)
					&& tile_active(world, l - 1, m)
					&& world.tiles.half_brick(l - 1, m)
					&& tile_liquid(world, l - 2, m) > 0
				{
					pound_tile(world, l, m);
				}
				if !solid_tile(world, l - 1, m)
					&& tile_active(world, l + 1, m)
					&& world.tiles.half_brick(l + 1, m)
					&& tile_liquid(world, l + 2, m) > 0
				{
					pound_tile(world, l, m);
				}
			}
		}
	}
}
