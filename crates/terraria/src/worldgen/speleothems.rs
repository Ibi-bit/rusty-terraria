//! Pass 103: `SpeleothemsAndGemTrees`.
//!
//! Ports the inline `GenPassNameID.SpeleothemsAndGemTrees` callback together
//! with `PlaceTight`, `PlaceUncheckedStalactite`, `CheckStalactite`,
//! `TryGrowingTreeByType` for the seven gem-tree profiles and
//! `GrowTreeWithSettings`, `CheckTreeWithSettings` and `RangeFrame` for the
//! gem-tree types.
//!
//! Anniversary and drunk worlds are off, so the tree arm runs on
//! `genRand.Next(5) == 0`. `Main.tileSolid` has been mutated by earlier passes:
//! `190`, `192`, `225`, `226` and `379` are non-solid and `484` follows
//! `World::solid_484`.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

const STALACTITE: u16 = 165;
/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `TileID.Sets.Conversion.Moss`.
const MOSS: [u16; 11] = [182, 180, 179, 381, 183, 181, 534, 536, 539, 625, 627];
/// `TileID.Sets.Conversion.Stone`.
const STONE_CONVERSION: [u16; 4] = [1, 25, 117, 203];
/// `Main.tileStone`.
const TILE_STONE: [u16; 9] = [63, 64, 65, 66, 67, 68, 130, 131, 566];
/// `WallID.Sets.AllowsPlantsToGrow`.
const PLANT_WALLS: [u16; 27] = [
	0, 150, 138, 145, 107, 152, 140, 139, 141, 106, 245, 315, 317, 63, 64, 65, 66, 67, 68, 69, 81,
	70, 264, 268, 265, 74, 80,
];
/// Additional walls accepted by `WorldGen.GemTreeWallTest`.
const GEM_WALLS: [u16; 21] = [
	2, 54, 55, 56, 57, 58, 59, 61, 185, 196, 197, 198, 199, 208, 209, 210, 211, 212, 213, 214, 215,
];

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && !world.tiles.in_active(x, y))
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.get(x, y).map_or(0, |tile| tile.liquid)
}

fn is_gem_tree(tile_type: u16) -> bool {
	matches!(tile_type, 583 | 584 | 585 | 586 | 587 | 588 | 589)
}

fn is_moss(tile_type: u16) -> bool {
	MOSS.contains(&tile_type)
}

/// `Main.tileSolid[type]` as left by the passes before this one.
fn solid_type(world: &World, tile_type: u16) -> bool {
	match tile_type {
		484 => world.solid_484,
		_ => is_solid(tile_type),
	}
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& solid_type(world, tile.tile_type)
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

/// `WorldGen.GemTreeGroundTest`.
fn gem_tree_ground_test(tile_type: u16) -> bool {
	STONE_CONVERSION.contains(&tile_type) || is_moss(tile_type)
}

/// `WorldGen.DefaultTreeWallTest`.
fn default_tree_wall_test(wall_type: u16) -> bool {
	PLANT_WALLS.contains(&wall_type)
}

/// `WorldGen.GemTreeWallTest`.
fn gem_tree_wall_test(wall_type: u16) -> bool {
	default_tree_wall_test(wall_type) || GEM_WALLS.contains(&wall_type)
}

/// `TileID.Sets.CommonSapling`.
fn is_common_sapling(tile_type: u16) -> bool {
	matches!(tile_type, 20 | 590 | 595 | 615)
}

/// `WorldGen.EmptyTileCheck(..., ignoreID: 20)`.
fn empty_tile_check(world: &World, start_x: i32, end_x: i32, start_y: i32, end_y: i32) -> bool {
	let tiles = &world.tiles;
	if start_x < 0 || end_x >= tiles.width || start_y < 0 || end_y >= tiles.height {
		return false;
	}
	for x in start_x..=end_x {
		for y in start_y..=end_y {
			let tile = tiles.get(x, y).expect("empty check is in world");
			if !tile.active || is_common_sapling(tile.tile_type) {
				continue;
			}
			match tile.tile_type {
				3 | 24 | 32 | 61 | 62 | 69 | 71 | 73 | 74 | 82 | 83 | 84 | 110 | 113 | 184
				| 201 | 233 | 352 | 485 | 529 | 530 | 637 | 655 => continue,
				_ => return false,
			}
		}
	}
	true
}

/// `WorldGen.IsTileTypeFitForTree`.
fn is_tile_type_fit_for_tree(tile_type: u16) -> bool {
	matches!(
		tile_type,
		2 | 23 | 60 | 70 | 109 | 147 | 199 | 477 | 492 | 633 | 661 | 662
	)
}

fn set_tree(world: &mut World, x: i32, y: i32, tile_type: u16, frame_x: i16, frame_y: i16) {
	let tile = world
		.tiles
		.get_mut(x, y)
		.expect("tree tile is inside the world");
	tile.active = true;
	tile.tile_type = tile_type;
	world.tiles.set_frame(x, y, frame_x, frame_y);
}

fn trunk_frame(num4: i32, num3: i32) -> (i16, i16) {
	let (x, y) = match num4 {
		1 => (0, 66),
		2 => (22, 0),
		3 => (44, 66),
		4 => (22, 66),
		5 => (88, 0),
		6 => (66, 66),
		7 => (110, 66),
		_ => (0, 0),
	};
	(x, y + 22 * num3 as i16)
}

fn grow_trunk(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	base: i32,
	height: i32,
	tile: u16,
) {
	let mut flag = false;
	let mut flag2 = false;
	for y in (base - height)..base {
		set_tree(world, x, y, tile, 0, 0);
		let num3 = rng.next_below(3);
		let mut num4 = rng.next_below(10);
		if y == base - 1 || y == base - height {
			num4 = 0;
		}
		while ((num4 == 5 || num4 == 7) && flag) || ((num4 == 6 || num4 == 7) && flag2)
		{
			num4 = rng.next_below(10);
		}
		flag = false;
		flag2 = false;
		if num4 == 5 || num4 == 7 {
			flag = true;
		}
		if num4 == 6 || num4 == 7 {
			flag2 = true;
		}
		let (frame_x, frame_y) = trunk_frame(num4, num3);
		world.tiles.set_frame(x, y, frame_x, frame_y);
		if num4 == 5 || num4 == 7 {
			let left = rng.next_below(3);
			let (frame_x, frame_y) = if rng.next_below(3) < 2 {
				(44, 198 + 22 * left as i16)
			} else {
				(66, 22 * left as i16)
			};
			set_tree(world, x - 1, y, tile, frame_x, frame_y);
		}
		if num4 == 6 || num4 == 7 {
			let right = rng.next_below(3);
			let (frame_x, frame_y) = if rng.next_below(3) < 2 {
				(66, 198 + 22 * right as i16)
			} else {
				(88, 66 + 22 * right as i16)
			};
			set_tree(world, x + 1, y, tile, frame_x, frame_y);
		}
	}
}

/// `WorldGen.GrowTreeWithSettings` for the gem-tree profiles.
fn grow_tree_with_settings(
	world: &mut World,
	rng: &mut UnifiedRandom,
	checked_x: i32,
	checked_y: i32,
	tree_type: u16,
) -> bool {
	let sapling = 590;
	let mut num = checked_y;
	while active(world, checked_x, checked_y) && tile_type(world, checked_x, num) == sapling {
		num += 1;
	}
	if liquid(world, checked_x - 1, num - 1) != 0
		|| liquid(world, checked_x, num - 1) != 0
		|| liquid(world, checked_x + 1, num - 1) != 0
	{
		return false;
	}
	if !(nactive(world, checked_x, num)
		&& !world.tiles.half_brick(checked_x, num)
		&& world.tiles.slope(checked_x, num) == 0)
	{
		return false;
	}
	if !gem_tree_ground_test(tile_type(world, checked_x, num))
		|| !gem_tree_wall_test(wall(world, checked_x, num - 1))
	{
		return false;
	}
	let left_ground = active(world, checked_x - 1, num)
		&& gem_tree_ground_test(tile_type(world, checked_x - 1, num));
	let right_ground = active(world, checked_x + 1, num)
		&& gem_tree_ground_test(tile_type(world, checked_x + 1, num));
	if !left_ground && !right_ground {
		return false;
	}

	let num3 = rng.next_range(7, 13);
	let num4 = num3 + 4;
	if !empty_tile_check(world, checked_x - 2, checked_x + 2, num - num4, num - 1) {
		return false;
	}

	grow_trunk(world, rng, checked_x, num, num3, tree_type);


	let mut flag4 = nactive(world, checked_x - 1, num)
		&& !world.tiles.half_brick(checked_x - 1, num)
		&& world.tiles.slope(checked_x - 1, num) == 0
		&& is_tile_type_fit_for_tree(tile_type(world, checked_x - 1, num));
	let mut flag5 = nactive(world, checked_x + 1, num)
		&& !world.tiles.half_brick(checked_x + 1, num)
		&& world.tiles.slope(checked_x + 1, num) == 0
		&& is_tile_type_fit_for_tree(tile_type(world, checked_x + 1, num));
	if rng.next_below(3) == 0 {
		flag4 = false;
	}
	if rng.next_below(3) == 0 {
		flag5 = false;
	}
	if flag5 {
		let num5 = rng.next_below(3);
		set_tree(
			world,
			checked_x + 1,
			num - 1,
			tree_type,
			22,
			132 + 22 * num5 as i16,
		);
	}
	if flag4 {
		let num5 = rng.next_below(3);
		set_tree(
			world,
			checked_x - 1,
			num - 1,
			tree_type,
			44,
			132 + 22 * num5 as i16,
		);
	}
	let num5 = rng.next_below(3);
	if flag4 && flag5 {
		world
			.tiles
			.set_frame(checked_x, num - 1, 88, 132 + 22 * num5 as i16);
	} else if flag4 {
		world
			.tiles
			.set_frame(checked_x, num - 1, 0, 132 + 22 * num5 as i16);
	} else if flag5 {
		world
			.tiles
			.set_frame(checked_x, num - 1, 66, 132 + 22 * num5 as i16);
	}
	if rng.next_below(13) != 0 {
		let num5 = rng.next_below(3);
		world
			.tiles
			.set_frame(checked_x, num - num3, 22, 198 + 22 * num5 as i16);
	} else {
		let num5 = rng.next_below(3);
		world
			.tiles
			.set_frame(checked_x, num - num3, 0, 198 + 22 * num5 as i16);
	}
	range_frame(world, rng, checked_x - 2, num - num3 - 1, checked_x + 2, num + 1);

	true
}

/// `WorldGen.KillTile` for generation: clear the tile, then reframe around it.
fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if !active(world, x, y) {
		return;
	}
	// `KillTile_MakeTileDust` draws `Next(10)` once per dust for gem trees;
	// `Dust.NewDust` itself returns early during worldgen.
	if is_gem_tree(tile_type(world, x, y)) {
		for _ in 0..10 {
			rng.next_below(10);
		}
	}
	{
		let tile = world.tiles.get_mut(x, y).unwrap();
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_in_active(x, y, false);
	square_tile_frame(world, rng, x, y);
}

fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	for dx in -1..=1 {
		for dy in -1..=1 {
			tile_frame(world, rng, x + dx, y + dy);
		}
	}
}

/// `WorldGen.TileFrame` for the frame-important tiles this pass creates.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if x <= 5 || y <= 5 || x >= world.tiles.width - 5 || y >= world.tiles.height - 5 {
		return;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	if !tile.active {
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_slope(x, y, 0);
		return;
	}
	if is_gem_tree(tile.tile_type) {
		check_tree_with_settings(world, rng, x, y);
	} else if tile.tile_type == STALACTITE {
		check_stalactite(world, rng, x, y);
	} else if tile.tile_type == 184 {
		check_moss(world, rng, x, y);
	}
}

fn moss_color(tile_type: u16) -> Option<i16> {
	match tile_type {
		179 | 512 => Some(0),
		180 | 513 => Some(1),
		181 | 514 => Some(2),
		182 | 515 => Some(3),
		183 | 516 => Some(4),
		381 | 517 => Some(5),
		534 | 535 => Some(6),
		536 | 537 => Some(7),
		539 | 540 => Some(8),
		625 | 626 => Some(9),
		627 | 628 => Some(10),
		_ => None,
	}
}

fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 1 | 2)
}

fn bottom_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 3 | 4)
}

/// `WorldGen.TileFrame` for moss (tile 184): one `Next(3)` per tile.
fn check_moss(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let above = world
		.tiles
		.get(x, y - 1)
		.filter(|tile| tile.active && !bottom_slope(world, x, y - 1))
		.map(|tile| tile.tile_type);
	let below = world
		.tiles
		.get(x, y + 1)
		.filter(|tile| tile.active && !world.tiles.half_brick(x, y + 1) && !top_slope(world, x, y + 1))
		.map(|tile| tile.tile_type);
	let left = world
		.tiles
		.get(x - 1, y)
		.filter(|tile| tile.active)
		.map(|tile| tile.tile_type);
	let right = world
		.tiles
		.get(x + 1, y)
		.filter(|tile| tile.active)
		.map(|tile| tile.tile_type);
	let num20 = rng.next_below(3) as i16 * 18;
	let frame_y = world.tiles.frame_y(x, y);
	if let Some(color) = below.and_then(moss_color) {
		world.tiles.set_frame(x, y, 22 * color, if !(0..=36).contains(&frame_y) { num20 } else { frame_y });
	} else if let Some(color) = above.and_then(moss_color) {
		world.tiles.set_frame(x, y, 22 * color, if !(54..=90).contains(&frame_y) { 54 + num20 } else { frame_y });
	} else if let Some(color) = left.and_then(moss_color) {
		world.tiles.set_frame(x, y, 22 * color, if !(108..=144).contains(&frame_y) { 108 + num20 } else { frame_y });
	} else if let Some(color) = right.and_then(moss_color) {
		world.tiles.set_frame(x, y, 22 * color, if !(162..=198).contains(&frame_y) { 162 + num20 } else { frame_y });
	} else {
		kill_tile(world, rng, x, y);
	}
}

/// `WorldGen.CheckTreeWithSettings` with `IsGroundValid = GemTreeGroundTest`.
fn check_tree_with_settings(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	let ty = tile.tile_type;
	let old_frame_x = world.tiles.frame_x(x, y);
	let old_frame_y = world.tiles.frame_y(x, y);
	let left = world
		.tiles
		.get(x - 1, y)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));
	let right = world
		.tiles
		.get(x + 1, y)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));
	let above = world
		.tiles
		.get(x, y - 1)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));
	let below = world
		.tiles
		.get(x, y + 1)
		.filter(|tile| tile.active)
		.map_or(-1, |tile| i32::from(tile.tile_type));

	let flag = below >= 0 && gem_tree_ground_test(below as u16);
	let flag2 = right == i32::from(ty);
	let flag3 = left == i32::from(ty);

	let frame_x = world.tiles.frame_x(x, y);
	let frame_y = world.tiles.frame_y(x, y);
	if !flag
		&& below != i32::from(ty)
		&& ((frame_x == 0 && frame_y <= 130)
			|| (frame_x == 22 && frame_y <= 130)
			|| (frame_x == 44 && frame_y <= 130))
	{
		kill_tile(world, rng, x, y);
	}
	let frame_x = world.tiles.frame_x(x, y);
	let frame_y = world.tiles.frame_y(x, y);
	if (22..=44).contains(&frame_x) && (132..=176).contains(&frame_y) {
		if !flag {
			kill_tile(world, rng, x, y);
		} else if !((frame_x == 22) & flag3) && !((frame_x == 44) & flag2) {
			kill_tile(world, rng, x, y);
		}
	} else if (frame_x == 88 && (0..=44).contains(&frame_y))
		|| (frame_x == 66 && (66..=130).contains(&frame_y))
		|| (frame_x == 110 && (66..=110).contains(&frame_y))
		|| (frame_x == 132 && (0..=176).contains(&frame_y))
	{
		let num5 = frame_y % 66;
		let (new_x, new_y) = if flag3 & flag2 {
			(110, 66 + num5)
		} else if flag3 {
			(88, num5)
		} else if flag2 {
			(66, 66 + num5)
		} else {
			(0, num5)
		};
		world.tiles.set_frame(x, y, new_x, new_y);
	}
	let frame_x = world.tiles.frame_x(x, y);
	let frame_y = world.tiles.frame_y(x, y);
	if (132..=176).contains(&frame_y) && matches!(frame_x, 0 | 66 | 88) {
		let num6 = frame_y % 66;
		if !flag {
			kill_tile(world, rng, x, y);
		} else if !flag3 && !flag2 {
			world.tiles.set_frame(x, y, 0, num6);
		} else if !flag3 {
			world.tiles.set_frame(x, y, 0, 132 + num6);
		} else if !flag2 {
			world.tiles.set_frame(x, y, 66, 132 + num6);
		} else {
			world.tiles.set_frame(x, y, 88, 132 + num6);
		}
	}
	let frame_x = world.tiles.frame_x(x, y);
	let frame_y = world.tiles.frame_y(x, y);
	if (frame_x == 66 && matches!(frame_y, 0 | 22 | 44))
		|| (frame_x == 44 && matches!(frame_y, 198 | 220 | 242))
	{
		if !flag2 {
			kill_tile(world, rng, x, y);
		}
	} else if (frame_x == 88 && matches!(frame_y, 66 | 88 | 110))
		|| (frame_x == 66 && matches!(frame_y, 198 | 220 | 242))
	{
		if !flag3 {
			kill_tile(world, rng, x, y);
		}
	} else if below == -1 {
		kill_tile(world, rng, x, y);
	} else if above != i32::from(ty)
		&& frame_y < 198
		&& ((frame_x != 22 && frame_x != 44) || frame_y < 132)
	{
		let num7 = frame_y % 66;
		if flag3 | flag2 {
			if below == i32::from(ty) {
				if flag3 & flag2 {
					world.tiles.set_frame(x, y, 132, 132 + num7);
				} else if flag3 {
					world.tiles.set_frame(x, y, 132, num7);
				} else if flag2 {
					world.tiles.set_frame(x, y, 132, 66 + num7);
				}
			} else if flag3 & flag2 {
				world.tiles.set_frame(x, y, 154, 132 + num7);
			} else if flag3 {
				world.tiles.set_frame(x, y, 154, num7);
			} else if flag2 {
				world.tiles.set_frame(x, y, 154, 66 + num7);
			}
		} else {
			world.tiles.set_frame(x, y, 110, num7);
		}
	}
	if world.tiles.frame_x(x, y) != old_frame_x
		&& world.tiles.frame_y(x, y) != old_frame_y
		&& old_frame_x >= 0
		&& old_frame_y >= 0
	{
		tile_frame(world, rng, x - 1, y);
		tile_frame(world, rng, x + 1, y);
		tile_frame(world, rng, x, y - 1);
		tile_frame(world, rng, x, y + 1);
	}
}

/// `WorldGen.RangeFrame` for the gem-tree framing.
fn range_frame(
	world: &mut World,
	rng: &mut UnifiedRandom,
	start_x: i32,
	start_y: i32,
	end_x: i32,
	end_y: i32,
) {
	for x in (start_x - 1)..=(end_x + 1) {
		for y in (start_y - 1)..=(end_y + 1) {
			tile_frame(world, rng, x, y);
		}
	}
}

/// `WorldGen.TryGrowingTreeByType` for the seven gem-tree tile types.
fn try_growing_tree_by_type(
	world: &mut World,
	rng: &mut UnifiedRandom,
	tree_tile_type: u16,
	checked_x: i32,
	checked_y: i32,
) -> bool {
	if is_gem_tree(tree_tile_type) {
		grow_tree_with_settings(world, rng, checked_x, checked_y, tree_tile_type)
	} else {
		false
	}
}

fn any_shimmer(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
}

/// `WorldGen.PlaceTight`.
fn place_tight(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let tile = *world.tiles.get(x, y).expect("place tight is in world");
	if !any_shimmer(world, x, y) && (!tile.active || tile.tile_type != 231) {
		let prefer_small = rng.next_below(2) == 0;
		let variation = rng.next_below(3);
		place_unchecked_stalactite(world, x, y, prefer_small, variation);
		if active(world, x, y) && tile_type(world, x, y) == STALACTITE {
			check_stalactite(world, rng, x, y);
		}
	}
}

fn write_stalactite(world: &mut World, x: i32, y: i32, frame_x: i16, frame_y: i16) {
	let tile = world.tiles.get_mut(x, y).expect("stalactite is in world");
	tile.active = true;
	tile.tile_type = STALACTITE;
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, frame_x, frame_y);
}

fn common_parent(parent: u16) -> bool {
	parent == 1 || is_moss(parent) || matches!(parent, 117 | 25 | 203)
}

/// `WorldGen.PlaceUncheckedStalactite` with `spiders = false`.
fn place_unchecked_stalactite(
	world: &mut World,
	x: i32,
	y: i32,
	prefer_small: bool,
	variation: i32,
) {
	let variation = variation.clamp(0, 2);
	if solid_tile(world, x, y - 1) && !active(world, x, y) && !active(world, x, y + 1) {
		let parent = tile_type(world, x, y - 1);
		if parent == 225 {
			write_stalactite(world, x, y, (162 + variation * 18) as i16, 72);
			return;
		}
		let frame_x = if matches!(parent, 147 | 161 | 163 | 164 | 200) {
			Some(variation * 18)
		} else if common_parent(parent) {
			Some(54 + variation * 18)
		} else if matches!(parent, 396 | 397) {
			Some(378 + variation * 18)
		} else if parent == 368 {
			Some(432 + variation * 18)
		} else if parent == 367 {
			Some(486 + variation * 18)
		} else {
			None
		};
		let Some(frame_x) = frame_x else {
			return;
		};
		if prefer_small {
			write_stalactite(world, x, y, frame_x as i16, 72);
		} else {
			write_stalactite(world, x, y, frame_x as i16, 0);
			write_stalactite(world, x, y + 1, frame_x as i16, 18);
		}
	} else {
		if !solid_tile(world, x, y + 1) || active(world, x, y) || active(world, x, y - 1) {
			return;
		}
		let parent = tile_type(world, x, y + 1);
		if parent == 225 {
			write_stalactite(world, x, y, (162 + variation * 18) as i16, 90);
			return;
		}
		let frame_x = if common_parent(parent) {
			Some(54 + variation * 18)
		} else if matches!(parent, 396 | 397) {
			Some(378 + variation * 18)
		} else if parent == 368 {
			Some(432 + variation * 18)
		} else if parent == 367 {
			Some(486 + variation * 18)
		} else {
			None
		};
		let Some(frame_x) = frame_x else {
			return;
		};
		if prefer_small {
			write_stalactite(world, x, y, frame_x as i16, 90);
		} else {
			write_stalactite(world, x, y - 1, frame_x as i16, 36);
			write_stalactite(world, x, y, frame_x as i16, 54);
		}
	}
}

/// `WorldGen.GetStalagtiteStyle`.
fn written_stalactite_style(frame_x: i16) -> Option<i32> {
	match i32::from(frame_x) / 54 {
		0 => Some(7),
		1 => Some(0),
		2 => Some(11),
		3 => Some(12),
		4 => Some(1),
		5 => Some(2),
		6 => Some(3),
		7 => Some(4),
		8 => Some(5),
		9 => Some(6),
		10 => Some(8),
		11 => Some(9),
		12 => Some(10),
		_ => None,
	}
}

/// `WorldGen.GetDesiredStalagtiteStyle`.
fn desired_stalactite_style_at(
	world: &World,
	x: i32,
	j: i32,
	frame_y: i16,
) -> Option<(i32, i32, i32)> {
	let mut y = j;
	let num;
	let mut height = 1;
	let parent;
	if frame_y == 72 {
		num = 0;
		parent = tile_type(world, x, y - 1);
	} else if frame_y == 90 {
		num = 1;
		parent = tile_type(world, x, y + 1);
	} else if frame_y >= 36 {
		if frame_y == 54 {
			y -= 1;
		}
		height = 2;
		num = 4;
		parent = tile_type(world, x, y + 2);
	} else {
		if frame_y == 18 {
			y -= 1;
		}
		height = 2;
		num = 3;
		parent = tile_type(world, x, y - 1);
	}
	let desired = if parent == 1 || is_moss(parent) {
		if num == 3 && wall(world, x, j) == 62 {
			11
		} else {
			0
		}
	} else {
		match parent {
			200 => 10,
			164 => 8,
			163 => 9,
			117 | 402 | 403 => 1,
			25 | 398 | 400 => 2,
			203 | 399 | 401 => 3,
			396 | 397 => 4,
			367 => 6,
			368 => 5,
			147 | 161 => 7,
			_ => {
				if (num == 0 || num == 1) && parent == 225 {
					12
				} else {
					return None;
				}
			}
		}
	};
	Some((desired, height, y))
}

/// `WorldGen.UpdateStalagtiteStyle`.
fn update_stalactite_style(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	j: i32,
) -> bool {
	let frame_x = world.tiles.frame_x(x, j);
	let Some(style) = written_stalactite_style(frame_x) else {
		return false;
	};
	let frame_y = world.tiles.frame_y(x, j);
	let Some((desired, height, y)) = desired_stalactite_style_at(world, x, j, frame_y) else {
		return false;
	};
	if style != desired {
		let mut num = rng.next_below(3) * 18;
		num += match desired {
			0 => 54,
			1 => 216,
			2 => 270,
			3 => 324,
			4 => 378,
			5 => 432,
			6 => 486,
			7 => 0,
			8 => 540,
			9 => 594,
			10 => 648,
			11 => 108,
			12 => 162,
			_ => 0,
		};
		for i in y..y + height {
			let frame_y = world.tiles.frame_y(x, i);
			world.tiles.set_frame(x, i, num as i16, frame_y);
		}
	}
	true
}

fn invalid_tile_for_piles_or_speleothems(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 2) {
		return false;
	}
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && boulder(tile.tile_type))
}

/// `TileID.Sets.Boulders`.
fn boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `WorldGen.CheckStalactite`.
fn check_stalactite(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
	let frame_y = world.tiles.frame_y(x, j);
	let mut num = j;
	if frame_y == 72 {
		let mut flag = !solid_tile(world, x, num - 1);
		if !flag && !update_stalactite_style(world, rng, x, num) {
			flag = true;
		}
		if flag && tile_type(world, x, num) == STALACTITE {
			kill_tile(world, rng, x, num);
		}
		return;
	}
	if frame_y == 90 {
		let mut flag = !solid_tile(world, x, num + 1);
		if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 1) {
			flag = true;
		}
		if !flag && !update_stalactite_style(world, rng, x, num) {
			flag = true;
		}
		if flag && tile_type(world, x, num) == STALACTITE {
			kill_tile(world, rng, x, num);
		}
		return;
	}
	if frame_y >= 36 {
		if frame_y == 54 {
			num -= 1;
		}
		let mut flag = !solid_tile(world, x, num + 2);
		if !active(world, x, num) {
			flag = true;
		}
		if !active(world, x, num + 1) {
			flag = true;
		}
		if tile_type(world, x, num + 1) != tile_type(world, x, num) {
			flag = true;
		}
		if world.tiles.frame_x(x, num + 1) != world.tiles.frame_x(x, num) {
			flag = true;
		}
		if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 2) {
			flag = true;
		}
		if !flag && !update_stalactite_style(world, rng, x, num) {
			flag = true;
		}
		if flag {
			if tile_type(world, x, num) == STALACTITE {
				kill_tile(world, rng, x, num);
			}
			if tile_type(world, x, num + 1) == STALACTITE {
				kill_tile(world, rng, x, num + 1);
			}
		}
		return;
	}
	if frame_y == 18 {
		num -= 1;
	}
	let mut flag = !solid_tile(world, x, num - 1);
	if !active(world, x, num) {
		flag = true;
	}
	if !active(world, x, num + 1) {
		flag = true;
	}
	if tile_type(world, x, num + 1) != tile_type(world, x, num) {
		flag = true;
	}
	if world.tiles.frame_x(x, num + 1) != world.tiles.frame_x(x, num) {
		flag = true;
	}
	if !flag && !update_stalactite_style(world, rng, x, num) {
		flag = true;
	}
	if flag {
		if tile_type(world, x, num) == STALACTITE {
			kill_tile(world, rng, x, num);
		}
		if tile_type(world, x, num + 1) == STALACTITE {
			kill_tile(world, rng, x, num + 1);
		}
	}
}

/// `GenPassNameID.SpeleothemsAndGemTrees`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface as i32;
	for i in 20..max_x - 20 {
		for j in world_surface..max_y - 20 {
			let tree_roll = rng.next_below(5);
			let tree_cond = tree_roll == 0 && liquid(world, i, j - 1) == 0;
			if tree_cond {
				let num3 = rng.next_below(7);
				let tree_tile_type = 583 + num3 as u16;
				try_growing_tree_by_type(world, rng, tree_tile_type, i, j);
			}
			let ocean = ocean_depths(world, i, j);
			let act = active(world, i, j);
			let speleo_roll = if !ocean && !act { rng.next_below(5) } else { -1 };
			if !ocean && !act && speleo_roll == 0 {
				let above = tile_type(world, i, j - 1);
				if (matches!(above, 1 | 147 | 161 | 25 | 203)
					|| TILE_STONE.contains(&above)
					|| is_moss(above))
					&& !active(world, i, j)
					&& !active(world, i, j + 1)
				{
					world.tiles.set_slope(i, j - 1, 0);
				}
				let below = tile_type(world, i, j + 1);
				if (matches!(below, 1 | 147 | 161 | 25 | 203)
					|| TILE_STONE.contains(&below)
					|| is_moss(below))
					&& !active(world, i, j)
					&& !active(world, i, j - 1)
				{
					world.tiles.set_slope(i, j + 1, 0);
				}
				place_tight(world, rng, i, j);
			}
		}
		for k in 5..world_surface {
			if active(world, i, k - 1)
				&& matches!(tile_type(world, i, k - 1), 147 | 161)
				&& rng.next_below(5) == 0
			{
				if !active(world, i, k) && !active(world, i, k + 1) {
					world.tiles.set_slope(i, k - 1, 0);
				}
				place_tight(world, rng, i, k);
			}
			if active(world, i, k - 1)
				&& matches!(tile_type(world, i, k - 1), 25 | 203)
				&& rng.next_below(5) == 0
			{
				if !active(world, i, k) && !active(world, i, k + 1) {
					world.tiles.set_slope(i, k - 1, 0);
				}
				place_tight(world, rng, i, k);
			}
			if active(world, i, k + 1)
				&& matches!(tile_type(world, i, k + 1), 25 | 203)
				&& rng.next_below(5) == 0
			{
				if !active(world, i, k) && !active(world, i, k - 1) {
					world.tiles.set_slope(i, k + 1, 0);
				}
				place_tight(world, rng, i, k);
			}
		}
	}
}
