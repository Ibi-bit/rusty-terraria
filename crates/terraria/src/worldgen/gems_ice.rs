//! Pass 92: `ExposedGemsInIceBiome` (recorded as `/tmp/wg93-v2-a.trtl`).
//!
//! Ports the normal-seed inline callback and the type-178 slice of
//! `WorldGen.PlaceTile`/`TileFrame` it reaches. `Skyblock.denyAllGeneration`
//! and `remixWorldGen` are false.
//!
//! `Main.tileSolid` has been mutated by earlier passes. At this point `162`
//! and `232` are non-solid and `484` follows `World::solid_484`; the rest use
//! the default table.

use super::World;
use crate::utilities::UnifiedRandom;

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `TileID.Sets.Platforms`.
fn is_platform(tile_type: u16) -> bool {
	matches!(tile_type, 19 | 427 | 435 | 436 | 437 | 438 | 439)
}

/// `Main.tileSolid[type]` as left by the passes before `ExposedGemsInIceBiome`.
fn solid(world: &World, tile_type: u16) -> bool {
	match tile_type {
		162 | 232 => false,
		_ => world.is_solid(tile_type),
	}
}

/// `Main.tileSolidTop[type]`.
fn solid_top(tile_type: u16) -> bool {
	crate::world::tile_traits::SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}

/// `Tile.topSlope()`.
fn top_slope(slope: u8) -> bool {
	matches!(slope, 1 | 2)
}

/// `Tile.bottomSlope()`.
fn bottom_slope(slope: u8) -> bool {
	matches!(slope, 3 | 4)
}

/// `Tile.leftSlope()`.
fn left_slope(slope: u8) -> bool {
	matches!(slope, 2 | 4)
}

/// `Tile.rightSlope()`.
fn right_slope(slope: u8) -> bool {
	matches!(slope, 1 | 3)
}

/// `TileObjectData.PlatformFrameWidth()`, a one-tile platform is 18 wide.
fn platform_proper_top_frame(frame_x: i16) -> bool {
	let num = i32::from(frame_x) / 18;
	if (num < 0 || num > 7) && (num < 12 || num > 16) {
		if num >= 25 {
			return num <= 26;
		}
		return false;
	}
	true
}

/// `WorldGen.SolidTileAllowTopSlope`.
fn solid_tile_allow_top_slope(world: &World, i: i32, j: i32) -> bool {
	let tile = world
		.tiles
		.get(i, j)
		.expect("anchor lookup stays inside the world");
	tile.active
		&& (solid(world, tile.tile_type) || tile.tile_type == 380)
		&& ((!is_platform(tile.tile_type) && !bottom_slope(world.tiles.slope(i, j)))
			|| (is_platform(tile.tile_type) && world.tiles.half_brick(i, j)))
		&& !world.tiles.in_active(i, j)
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, i: i32, j: i32) -> bool {
	let tile = world
		.tiles
		.get(i, j)
		.expect("anchor lookup stays inside the world");
	tile.active
		&& (solid(world, tile.tile_type) || solid_top(tile.tile_type))
		&& (!top_slope(world.tiles.slope(i, j))
			|| (is_platform(tile.tile_type)
				&& platform_proper_top_frame(world.tiles.frame_x(i, j))))
		&& !world.tiles.half_brick(i, j)
		&& !world.tiles.in_active(i, j)
}

/// `WorldGen.SolidTileAllowLeftSlope`.
fn solid_tile_allow_left_slope(world: &World, i: i32, j: i32) -> bool {
	let tile = world
		.tiles
		.get(i, j)
		.expect("anchor lookup stays inside the world");
	tile.active
		&& solid(world, tile.tile_type)
		&& !world.tiles.half_brick(i, j)
		&& !right_slope(world.tiles.slope(i, j))
		&& !is_platform(tile.tile_type)
		&& !world.tiles.in_active(i, j)
}

/// `WorldGen.SolidTileAllowRightSlope`.
fn solid_tile_allow_right_slope(world: &World, i: i32, j: i32) -> bool {
	let tile = world
		.tiles
		.get(i, j)
		.expect("anchor lookup stays inside the world");
	tile.active
		&& solid(world, tile.tile_type)
		&& !world.tiles.half_brick(i, j)
		&& !left_slope(world.tiles.slope(i, j))
		&& !is_platform(tile.tile_type)
		&& !world.tiles.in_active(i, j)
}

/// `WorldGen.ValidAnchorForMultiDirectionalTile`.
fn valid_anchor(world: &World, x: i32, y: i32, direction: u8) -> bool {
	let tile = world
		.tiles
		.get(x, y)
		.expect("anchor lookup stays inside the world");
	if !tile.active || is_boulder(tile.tile_type) || tile.tile_type == 10 {
		return false;
	}
	match direction {
		0 => solid_tile_allow_top_slope(world, x, y),
		1 => solid_tile_allow_bottom_slope(world, x, y),
		2 => solid_tile_allow_left_slope(world, x, y),
		3 => solid_tile_allow_right_slope(world, x, y),
		_ => false,
	}
}

/// `WorldGen.CheckAndAdjustMultiDirectionalTile`, returning the frame
/// direction instead of the C# `out` parameter.
fn check_and_adjust_multi_directional(world: &World, i: i32, j: i32) -> Option<u8> {
	if !world.tiles.in_world(i, j, 2) {
		return None;
	}
	let mut num = -1i32; // bottom
	let mut num2 = -1i32; // top
	let mut num3 = -1i32; // left
	let mut num4 = -1i32; // right
	if valid_anchor(world, i, j - 1, 0) {
		num2 = i32::from(world.tiles.get(i, j - 1).unwrap().tile_type);
	}
	if valid_anchor(world, i, j + 1, 1) {
		num = i32::from(world.tiles.get(i, j + 1).unwrap().tile_type);
	}
	if valid_anchor(world, i - 1, j, 2) {
		num3 = i32::from(world.tiles.get(i - 1, j).unwrap().tile_type);
	}
	if valid_anchor(world, i + 1, j, 3) {
		num4 = i32::from(world.tiles.get(i + 1, j).unwrap().tile_type);
	}
	if num >= 0 && solid(world, num as u16) && !solid_top(num as u16) {
		return Some(0);
	}
	if num3 >= 0 && solid(world, num3 as u16) && !solid_top(num3 as u16) {
		return Some(2);
	}
	if num4 >= 0 && solid(world, num4 as u16) && !solid_top(num4 as u16) {
		return Some(3);
	}
	if num2 >= 0 && solid(world, num2 as u16) && !solid_top(num2 as u16) {
		return Some(1);
	}
	None
}

/// `WorldGen.TileFrame(i, j, resetFrame)` for the tiles this pass touches.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, reset_frame: bool) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	if i <= 5 || j <= 5 || i >= width - 5 || j >= height - 5 {
		return;
	}
	if !world.tiles.get(i, j).expect("tile frame inside world").active {
		world.tiles.set_half_brick(i, j, false);
		world.tiles.set_slope(i, j, 0);
		return;
	}
	let tile_type = world.tiles.get(i, j).unwrap().tile_type;
	if tile_type == 178 {
		tile_frame_important_178(world, rng, i, j, reset_frame);
	}
	// Non-frame-important tiles skip cosmetic framing while `generatingWorld`.
}

/// The `case 178` arm of `WorldGen.TileFrameImportant`.
fn tile_frame_important_178(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	reset_frame: bool,
) {
	let frame_y = world.tiles.frame_y(i, j);
	let Some(direction) = check_and_adjust_multi_directional(world, i, j) else {
		// Placement only adds anchors, so a gem placed by this pass cannot
		// lose its anchor here.
		return;
	};
	let num21 = if reset_frame {
		rng.next_below(3) * 18
	} else {
		i32::from(frame_y) % 54
	};
	let num22 = match direction {
		0 if frame_y < 0 || frame_y > 36 => Some(0),
		1 if frame_y < 54 || frame_y > 90 => Some(54),
		2 if frame_y < 108 || frame_y > 144 => Some(108),
		3 if frame_y < 162 || frame_y > 198 => Some(162),
		_ => None,
	};
	if let Some(base) = num22 {
		let frame_x = world.tiles.frame_x(i, j);
		world
			.tiles
			.set_frame(i, j, frame_x, (base + num21) as i16);
	}
}

/// `WorldGen.SquareTileFrame(i, j, resetFrame)`.
fn square_tile_frame(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	reset_frame: bool,
) {
	tile_frame(world, rng, i - 1, j - 1, false);
	tile_frame(world, rng, i - 1, j, false);
	tile_frame(world, rng, i - 1, j + 1, false);
	tile_frame(world, rng, i, j - 1, false);
	tile_frame(world, rng, i, j, reset_frame);
	tile_frame(world, rng, i, j + 1, false);
	tile_frame(world, rng, i + 1, j - 1, false);
	tile_frame(world, rng, i + 1, j, false);
	tile_frame(world, rng, i + 1, j + 1, false);
}

/// The type-178 arm of `WorldGen.PlaceTile`, including the final framing.
fn place_tile_178(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, style: i16) {
	{
		let tile = world.tiles.get(i, j).expect("PlaceTile target inside world");
		if tile.active && tile.tile_type == 488 {
			return;
		}
	}
	// `!tile.active()`: `Clear(Tile | TilePaint | Slope)`.
	let active = world.tiles.get(i, j).unwrap().active;
	if !active {
		let tile = world.tiles.get_mut(i, j).unwrap();
		tile.active = false;
		tile.tile_type = 0;
		world.tiles.set_frame(i, j, 0, 0);
		world.tiles.set_slope(i, j, 0);
		world.tiles.set_half_brick(i, j, false);
	}

	if check_and_adjust_multi_directional(world, i, j).is_some() {
		let tile = world.tiles.get_mut(i, j).unwrap();
		tile.active = true;
		tile.tile_type = 178;
		let frame_y = (rng.next_below(3) * 18) as i16;
		world.tiles.set_frame(i, j, style * 18, frame_y);
		square_tile_frame(world, rng, i, j, true);
	}
	if world.tiles.get(i, j).unwrap().active {
		square_tile_frame(world, rng, i, j, true);
	}
}

/// The `ExposedGemsInIceBiome` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let start = ((world.main_world_surface + world.main_rock_layer) as i32) / 2;
	let end = world.gen.lava_line;
	let mut i = 0;
	while f64::from(i) < f64::from(max_x) * 0.25 {
		let num = rng.next_range(start, end);
		let num2 = rng.next_range(
			world.gen.snow_min_x[num as usize],
			world.gen.snow_max_x[num as usize],
		);
		let (active, tile_type) = {
			let tile = world
				.tiles
				.get(num2, num)
				.expect("gem seed inside the world");
			(tile.active, tile.tile_type)
		};
		if active && matches!(tile_type, 147 | 161 | 162 | 224) {
			let num3 = rng.next_range(1, 4);
			let num4 = rng.next_range(1, 4);
			let num5 = rng.next_range(1, 4);
			let num6 = rng.next_range(1, 4);
			let num7 = rng.next_below(12);
			let style = match num7 {
				0..=2 => 0,
				3..=5 => 1,
				6..=7 => 2,
				8..=9 => 3,
				10 => 4,
				_ => 5,
			};
			for j in num2 - num3..num2 + num4 {
				for k in num - num5..num + num6 {
					if world.tiles.in_world(j, k, 40)
						&& !world
							.tiles
							.get(j, k)
							.expect("gem rectangle inside the world")
							.active
					{
						place_tile_178(world, rng, j, k, style);
					}
				}
			}
		}
		i += 1;
	}
}
