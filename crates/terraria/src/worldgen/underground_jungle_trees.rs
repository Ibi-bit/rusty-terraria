//! Pass 68: `UndergroundJungleTrees`.
//!
//! Ports the `GenPassNameID.UndergroundJungleTrees` callback and
//! `WorldGen.GrowUndergroundTree`. Normal-seed generation runs every
//! `(x, worldSurface..maxTilesY-350)` cell, draws `Next(10)` and grows a tree
//! on zero. `drunkWorldGen` and `Skyblock.denyAllGeneration` are off.
//!
//! `RangeFrame` is not modelled: the recorded target differs from the base
//! only in `active`/`type`/`frameX`/`frameY` of the grown trees, so framing
//! leaves the explicit tree frames untouched.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::TileGrid;

const JUNGLE_GRASS: u16 = 60;
const TREE: u16 = 5;
/// `Main.maxTilesY - 350` lower bound of the pass's y loop.
const BOTTOM_MARGIN: i32 = 350;

/// `Tile.nactive()`: active and not actuated.
fn nactive(tiles: &TileGrid, x: i32, y: i32) -> bool {
	tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && !tiles.in_active(x, y))
}

fn is_common_sapling(tile_type: u16) -> bool {
	matches!(tile_type, 20 | 590 | 595 | 615)
}

/// `WorldGen.EmptyTileCheck` with `ignoreID = 20`.
fn empty_tile_check(
	world: &World,
	start_x: i32,
	end_x: i32,
	start_y: i32,
	end_y: i32,
) -> bool {
	let tiles = &world.tiles;
	if start_x < 0 || end_x >= tiles.width || start_y < 0 || end_y >= tiles.height {
		return false;
	}
	for x in start_x..=end_x {
		for y in start_y..=end_y {
			let tile = tiles.get(x, y).expect("empty check is in world");
			if !tile.active {
				continue;
			}
			if !is_common_sapling(tile.tile_type) {
				match tile.tile_type {
					3 | 24 | 32 | 61 | 62 | 69 | 71 | 73 | 74 | 82 | 83 | 84 | 110 | 113 | 184
					| 201 | 233 | 352 | 485 | 529 | 530 | 637 | 655 => continue,
					_ => return false,
				}
			}
		}
	}
	true
}

fn frame_for(num4: i32, frames: [(i16, i16); 3]) -> (i16, i16) {
	frames[num4 as usize]
}

fn set_tree(tiles: &mut TileGrid, x: i32, y: i32, frame_x: i16, frame_y: i16) {
	let tile = tiles.get_mut(x, y).expect("tree tile is in world");
	tile.active = true;
	tile.tile_type = TREE;
	tiles.set_frame(x, y, frame_x, frame_y);
}

fn grow_underground_tree(world: &mut World, rng: &mut UnifiedRandom, i: i32, y: i32) {
	let tiles = &world.tiles;
	let base = tiles.get(i, y).expect("tree base is in world");
	if base.tile_type != JUNGLE_GRASS
		|| !nactive(tiles, i, y)
		|| tiles.half_brick(i, y)
		|| tiles.slope(i, y) != 0
	{
		return;
	}
	let left_grass = tiles.get(i - 1, y).is_some_and(|tile| tile.active && tile.tile_type == JUNGLE_GRASS);
	let right_grass = tiles.get(i + 1, y).is_some_and(|tile| tile.active && tile.tile_type == JUNGLE_GRASS);
	if !left_grass && !right_grass {
		return;
	}

	let num = 1;
	let num2 = rng.next_range(5, 15);
	let num3 = num2 + 2 + 5;
	if !empty_tile_check(world, i - num, i + num, y - num3, y - 1) {
		return;
	}

	let mut flag = false;
	let mut flag2 = false;
	for j in (y - num2)..y {
		set_tree(&mut world.tiles, i, j, 0, 0);
		let num4 = rng.next_below(3);
		let mut num5 = rng.next_below(10);
		if j == y - 1 || j == y - num2 {
			num5 = 0;
		}
		while ((num5 == 5 || num5 == 7) && flag) || ((num5 == 6 || num5 == 7) && flag2) {
			num5 = rng.next_below(10);
		}
		flag = false;
		flag2 = false;
		if num5 == 5 || num5 == 7 {
			flag = true;
		}
		if num5 == 6 || num5 == 7 {
			flag2 = true;
		}
		let (fx, fy) = match num5 {
			1 => frame_for(num4, [(0, 66), (0, 88), (0, 110)]),
			2 => frame_for(num4, [(22, 0), (22, 22), (22, 44)]),
			3 => frame_for(num4, [(44, 66), (44, 88), (44, 110)]),
			4 => frame_for(num4, [(22, 66), (22, 88), (22, 110)]),
			5 => frame_for(num4, [(88, 0), (88, 22), (88, 44)]),
			6 => frame_for(num4, [(66, 66), (66, 88), (66, 110)]),
			7 => frame_for(num4, [(110, 66), (110, 88), (110, 110)]),
			_ => frame_for(num4, [(0, 0), (0, 22), (0, 44)]),
		};
		world.tiles.set_frame(i, j, fx, fy);

		if num5 == 5 || num5 == 7 {
			let num4 = rng.next_below(3);
			let (fx, fy) = if rng.next_below(3) < 2 {
				frame_for(num4, [(44, 198), (44, 220), (44, 242)])
			} else {
				frame_for(num4, [(66, 0), (66, 22), (66, 44)])
			};
			set_tree(&mut world.tiles, i - 1, j, fx, fy);
		}
		if num5 != 6 && num5 != 7 {
			continue;
		}
		let num4 = rng.next_below(3);
		let (fx, fy) = if rng.next_below(3) < 2 {
			frame_for(num4, [(66, 198), (66, 220), (66, 242)])
		} else {
			frame_for(num4, [(88, 66), (88, 88), (88, 110)])
		};
		set_tree(&mut world.tiles, i + 1, j, fx, fy);
	}

	let mut num6 = rng.next_below(3);
	let is_grass = |world: &World, x: i32| {
		nactive(&world.tiles, x, y)
			&& !world.tiles.half_brick(x, y)
			&& world.tiles.slope(x, y) == 0
			&& matches!(
				world.tiles.get(x, y).map(|tile| tile.tile_type),
				Some(2 | 23 | 60 | 109 | 147)
			)
	};
	let flag3 = is_grass(world, i - 1);
	let flag4 = is_grass(world, i + 1);
	if !flag3 {
		if num6 == 0 {
			num6 = 2;
		}
		if num6 == 1 {
			num6 = 3;
		}
	}
	if !flag4 {
		if num6 == 0 {
			num6 = 1;
		}
		if num6 == 2 {
			num6 = 3;
		}
	}
	if flag3 && !flag4 {
		num6 = 2;
	}
	if flag4 && !flag3 {
		num6 = 1;
	}

	if num6 == 0 || num6 == 1 {
		let num4 = rng.next_below(3);
		let (fx, fy) = frame_for(num4, [(22, 132), (22, 154), (22, 176)]);
		set_tree(&mut world.tiles, i + 1, y - 1, fx, fy);
	}
	if num6 == 0 || num6 == 2 {
		let num4 = rng.next_below(3);
		let (fx, fy) = frame_for(num4, [(44, 132), (44, 154), (44, 176)]);
		set_tree(&mut world.tiles, i - 1, y - 1, fx, fy);
	}
	let num4 = rng.next_below(3);
	match num6 {
		0 => {
			let (fx, fy) = frame_for(num4, [(88, 132), (88, 154), (88, 176)]);
			world.tiles.set_frame(i, y - 1, fx, fy);
		}
		1 => {
			let (fx, fy) = frame_for(num4, [(0, 132), (0, 154), (0, 176)]);
			world.tiles.set_frame(i, y - 1, fx, fy);
		}
		2 => {
			let (fx, fy) = frame_for(num4, [(66, 132), (66, 154), (66, 176)]);
			world.tiles.set_frame(i, y - 1, fx, fy);
		}
		_ => {}
	}

	if rng.next_below(8) != 0 {
		let num4 = rng.next_below(3);
		let (fx, fy) = frame_for(num4, [(22, 198), (22, 220), (22, 242)]);
		world.tiles.set_frame(i, y - num2, fx, fy);
	} else {
		let num4 = rng.next_below(3);
		let (fx, fy) = frame_for(num4, [(0, 198), (0, 220), (0, 242)]);
		world.tiles.set_frame(i, y - num2, fx, fy);
	}
}

/// Runs `UndergroundJungleTrees`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	let start_y = world.main_world_surface as i32 - 1;
	for i in 0..width {
		for j in start_y..(height - BOTTOM_MARGIN) {
			if rng.next_below(10) == 0 {
				grow_underground_tree(world, rng, i, j);
			}
		}
	}
}
