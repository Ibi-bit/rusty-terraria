//! Pass 64: `GemCaves`.
//!
//! Ports the normal-seed `GenPassNameID.GemCaves` callback and the helpers it
//! calls: `countTiles`/`nextCount`, `gemCave`, `Spread.Gem`, `randGem`,
//! `randGemTile` and the type-178 arm of `PlaceTile` and `TileFrame`.
//!
//! Skyblock, not-the-bees and the remix/anniversary/star branches are off. The
//! pass starts each iteration with `maxTileCount = 300`, so only the 300-tile
//! flood cap and the normal tile seeds are reachable.
//!
//! `Main.tileSolid` has been mutated by earlier passes. At this point in the
//! normal pass order `190`, `192`, `225`, `226` and `379` are non-solid and
//! `484` follows `World::solid_484`. `Main.tileSolidTop` is untouched.

use std::collections::HashSet;

use super::World;
use crate::utilities::UnifiedRandom;

/// `maxTileCount` for every `countTiles` call in this pass.
const MAX_TILE_COUNT: i32 = 300;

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

/// `Main.tileSolid[type]` as left by the passes before `GemCaves`.
fn solid(world: &World, tile_type: u16) -> bool {
	match tile_type {
		190 | 192 | 225 | 226 | 379 => false,
		484 => world.solid_484,
		_ => crate::world::tile_traits::is_solid(tile_type),
	}
}

/// `Main.tileSolidTop[type]`.
fn solid_top(tile_type: u16) -> bool {
	crate::world::tile_traits::SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}

/// `WorldGen.SolidTile`: a full solid block.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let tile = world
		.tiles
		.get(x, y)
		.expect("solid-tile lookup stays inside the world");
	tile.active
		&& solid(world, tile.tile_type)
		&& !solid_top(tile.tile_type)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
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

/// `WorldGen.Spread.Gemmable`.
fn gemmable(tile_type: u16) -> bool {
	matches!(tile_type, 0 | 1 | 40 | 59 | 60 | 70 | 147 | 161)
}

/// `WorldGen.randGem`.
fn rand_gem(rng: &mut UnifiedRandom, gem: &[bool; 6]) -> usize {
	let mut num = rng.next_below(6) as usize;
	while !gem[num] {
		num = rng.next_below(6) as usize;
	}
	num
}

/// `WorldGen.randGemTile`.
fn rand_gem_tile(rng: &mut UnifiedRandom, gem: &[bool; 6]) -> u16 {
	if rng.next_below(20) != 0 {
		return 1;
	}
	match rand_gem(rng, gem) {
		0 => 67,
		1 => 66,
		2 => 63,
		3 => 65,
		4 => 64,
		_ => 68,
	}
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
		// A planted gem tree cannot lose its anchor during this pass.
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

/// `WorldGen.Spread.Gem`.
fn spread_gem(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, gem: &[bool; 6]) {
	if !world.tiles.in_world(x, y, 0) {
		return;
	}
	let mut list: Vec<(i32, i32)> = Vec::new();
	let mut list2: Vec<(i32, i32)> = vec![(x, y)];
	let mut counted: HashSet<(i32, i32)> = HashSet::new();
	while !list2.is_empty() {
		list.clear();
		list.append(&mut list2);
		for (item_x, item_y) in list.drain(..) {
			if !world.tiles.in_world(item_x, item_y, 1) {
				continue;
			}
			counted.insert((item_x, item_y));
			let (is_solid, wall, active, tile_type) = {
				let tile = world.tiles.get(item_x, item_y).unwrap();
				(
					solid_tile(world, item_x, item_y),
					tile.wall,
					tile.active,
					tile.tile_type,
				)
			};
			if is_solid || wall != 0 {
				if active {
					if gemmable(tile_type) {
						let new_type = rand_gem_tile(rng, gem);
						world.tiles.get_mut(item_x, item_y).unwrap().tile_type = new_type;
					}
					for (neighbor_x, neighbor_y) in [
						(item_x - 1, item_y),
						(item_x + 1, item_y),
						(item_x, item_y - 1),
						(item_x, item_y + 1),
					] {
						let (neighbor_active, neighbor_type) = {
							let tile = world.tiles.get(neighbor_x, neighbor_y).unwrap();
							(tile.active, tile.tile_type)
						};
						if neighbor_active && gemmable(neighbor_type) {
							let new_type = rand_gem_tile(rng, gem);
							world.tiles.get_mut(neighbor_x, neighbor_y).unwrap().tile_type =
								new_type;
						}
					}
				}
			} else {
				let new_wall = 48 + rand_gem(rng, gem) as u16;
				world.tiles.get_mut(item_x, item_y).unwrap().wall = new_wall;
				let active = world.tiles.get(item_x, item_y).unwrap().active;
				if !active && rng.next_below(2) == 0 {
					let style = rand_gem(rng, gem) as i16;
					place_tile_178(world, rng, item_x, item_y, style);
				}
				for (neighbor_x, neighbor_y) in [
					(item_x - 1, item_y),
					(item_x + 1, item_y),
					(item_x, item_y - 1),
					(item_x, item_y + 1),
				] {
					if !counted.contains(&(neighbor_x, neighbor_y)) {
						list2.push((neighbor_x, neighbor_y));
					}
				}
			}
		}
	}
}

/// `WorldGen.gemCave`.
fn gem_cave(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let mut state = CountState::new();
	count_tiles(world, &mut state, x, y);
	let mut gem = [false; 6];
	gem[rng.next_below(6) as usize] = true;
	for j in 0..6 {
		if rng.next_below(6) == 0 {
			gem[j] = true;
		}
	}
	spread_gem(world, rng, x, y, &gem);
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

/// `WorldGen.countTiles(x, y)` with `jungle = false`, `lavaOk = false`.
fn count_tiles(world: &World, state: &mut CountState, x: i32, y: i32) -> i32 {
	state.num_tile_count = 0;
	state.lava_count = 0;
	state.ice_count = 0;
	state.sand_count = 0;
	state.rock_count = 0;
	state.shroom_count = 0;
	state.counted.clear();
	next_count(world, state, x, y);
	state.num_tile_count
}

/// `WorldGen.nextCount`.
fn next_count(world: &World, state: &mut CountState, x: i32, y: i32) {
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
	let tile = world.tiles.get(x, y).expect("countTile inside world");
	if tile.wall == 244 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.liquid_type == 3 && tile.liquid > 0 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	// `jungle` is false.
	if tile.wall != 0 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	// `lavaOk` is false.
	if tile.liquid_type == 1 && tile.liquid > 0 {
		state.lava_count += 1;
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.active {
		match tile.tile_type {
			70 => state.shroom_count += 1,
			1 => state.rock_count += 1,
			147 | 161 => state.ice_count += 1,
			53 | 396 | 397 => state.sand_count += 1,
			_ => {}
		}
	}
	if !solid_tile(world, x, y) {
		state.counted.insert((x, y));
		state.num_tile_count += 1;
		next_count(world, state, x - 1, y);
		next_count(world, state, x + 1, y);
		next_count(world, state, x, y - 1);
		next_count(world, state, x, y + 1);
	}
}

/// The `GenPassNameID.GemCaves` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let rock_layer = world.main_rock_layer as i32;
	let num = f64::from(max_x) * 0.003;

	let mut i = 0;
	while f64::from(i) < num {
		let mut num2 = 0;
		let mut x = rng.next_range(200, max_x - 200);
		let mut y = rng.next_range(rock_layer + 30, max_y - 230);
		let mut state = CountState::new();
		let mut count = count_tiles(world, &mut state, x, y);
		loop {
			let retry = count >= MAX_TILE_COUNT
				|| count < 50
				|| state.lava_count > 0
				|| state.ice_count > 0
				|| state.rock_count == 0;
			if !(retry && num2 < 1000) {
				break;
			}
			num2 += 1;
			x = rng.next_range(200, max_x - 200);
			y = rng.next_range(rock_layer + 30, max_y - 230);
			count = count_tiles(world, &mut state, x, y);
		}
		if num2 < 1000 {
			gem_cave(world, rng, x, y);
		}
		i += 1;
	}
}

#[cfg(test)]
mod tests {
	use super::{place_tile_178, spread_gem};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn walled_cave(world: &mut World) {
		world.main_world_surface = 10.0;
		world.main_rock_layer = 20.0;
		world.solid_484 = false;
		// A 5x5 hollow of wall-free air at (20, 20), ringed by stone.
		for x in 18..28 {
			for y in 18..28 {
				if (20..25).contains(&x) && (20..25).contains(&y) {
					continue;
				}
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 1;
			}
		}
	}

	#[test]
	fn spread_fills_walls_and_grows_a_gem_tree() {
		let mut world = World::new(60, 60, 123);
		walled_cave(&mut world);
		let mut rng = UnifiedRandom::new(9);
		let gem = [true; 6];

		spread_gem(&mut world, &mut rng, 22, 22, &gem);

		assert_ne!(world.tiles.get(22, 22).unwrap().wall, 0);
		let mut trees = 0;
		let mut gems = 0;
		for x in 0..60 {
			for y in 0..60 {
				let tile = world.tiles.get(x, y).unwrap();
				if tile.active && tile.tile_type == 178 {
					trees += 1;
					assert!((0..=90).contains(&world.tiles.frame_x(x, y)));
					assert!((0..=198).contains(&world.tiles.frame_y(x, y)));
				}
				if tile.active && (63..=68).contains(&tile.tile_type) {
					gems += 1;
				}
			}
		}
		assert!(trees > 0, "spread should plant at least one gem tree");
		assert!(gems > 0, "spread should convert some stone to gems");
	}

	#[test]
	fn place_tile_leaves_room_for_the_anchor() {
		let mut world = World::new(60, 60, 123);
		world.solid_484 = false;
		let mut rng = UnifiedRandom::new(3);

		// No anchor: the cell is cleared but stays empty.
		place_tile_178(&mut world, &mut rng, 30, 30, 2);
		assert!(!world.tiles.get(30, 30).unwrap().active);

		// A stone below anchors a gem tree.
		let below = world.tiles.get_mut(30, 31).unwrap();
		below.active = true;
		below.tile_type = 1;
		place_tile_178(&mut world, &mut rng, 30, 30, 2);
		let tile = world.tiles.get(30, 30).unwrap();
		assert!(tile.active);
		assert_eq!(tile.tile_type, 178);
		assert_eq!(world.tiles.frame_x(30, 30), 36);
	}
}
