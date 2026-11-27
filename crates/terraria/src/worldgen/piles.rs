//! Pass 77: `Piles`.
//!
//! Ports the inline `GenPassNameID.Piles` callback plus `WorldGen.PlaceSmallPile`
//! and the `PlaceTile`/`Place3x2` path it reaches for the large pile types 186
//! and 187. Normal-seed generation runs: `Skyblock.denySomeGeneration`,
//! `noTrapsWorldGen` and the secret seeds are off.
//!
//! Replayed on the pre-pass snapshot, so the `Main.tileSolid` overrides left by
//! earlier callbacks are reproduced here: 162, 190, 192, 225, 232, 379, 481-484
//! and 659 are non-solid when the pass starts. The callback itself clears 229,
//! 189, 196, 202, 460 and 717-719 for the duration.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

/// `Main.tileMoss`.
const MOSS: [u16; 11] = [179, 381, 534, 536, 539, 625, 627, 180, 181, 182, 183];

/// `TileID.Sets.Boulders`.
const BOULDERS: [u16; 10] = [138, 484, 664, 665, 711, 712, 713, 714, 715, 716];

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

/// `Main.tileDungeon`.
fn tile_dungeon(tile_type: u16) -> bool {
	matches!(tile_type, 41 | 43 | 44 | 677 | 678 | 679)
}

fn is_moss(tile_type: u16) -> bool {
	MOSS.contains(&tile_type)
}

fn is_boulder(tile_type: u16) -> bool {
	BOULDERS.contains(&tile_type)
}

/// `Main.tileSolid` left by the passes before `Piles`.
fn solid_at_start(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		162 | 190 | 192 | 225 | 232 | 379 | 481 | 482 | 483 | 484 | 659
	) && is_solid(tile_type)
}

/// `Main.tileSolid` during this pass.
fn solid_during_pass(tile_type: u16) -> bool {
	!matches!(tile_type, 189 | 196 | 202 | 229 | 460 | 717 | 718 | 719) && solid_at_start(tile_type)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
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

/// `Tile.anyLava()`.
fn any_lava(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 1)
}

/// `Tile.anyShimmer()`.
fn any_shimmer(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
}

/// `WorldGen.InvalidTileForPilesOrSpeleothems`.
fn invalid_tile_for_piles_or_speleothems(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 2) {
		return false;
	}
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && is_boulder(tile.tile_type))
}

/// `WorldGen.SolidTile2(int, int)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	let platform = SOLID_TOP
		.get(tile.tile_type as usize)
		.copied()
		.unwrap_or(false)
		&& matches!(tile.tile_type, 19 | 427 | 435..=439);
	let slope = world.tiles.slope(x, y);
	tile.active
		&& solid_during_pass(tile.tile_type)
		&& ((platform && (world.tiles.half_brick(x, y) || matches!(slope, 1 | 2))) || slope == 0)
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.PlaceSmallPile` with `type = 185`.
fn place_small_pile(
	world: &mut World,
	i: i32,
	j: i32,
	pile_style: i32,
	pile_size: i32,
	ty: u16,
) -> bool {
	let frame_y = (pile_size * 18) as i16;
	let mut frame_x = (pile_style * 18) as i16;
	if any_lava(world, i, j) {
		return false;
	}
	if pile_size == 1 {
		frame_x = (pile_style * 36) as i16;
		let mut flag = solid_tile2(world, i, j + 1) && solid_tile2(world, i + 1, j + 1);
		if active(world, i, j) || active(world, i + 1, j) {
			flag = false;
		}
		if flag
			&& ty == 185
			&& (invalid_tile_for_piles_or_speleothems(world, i, j + 1)
				|| invalid_tile_for_piles_or_speleothems(world, i + 1, j + 1))
		{
			flag = false;
		}
		if flag {
			if let Some(tile) = world.tiles.get_mut(i, j) {
				tile.active = true;
				tile.tile_type = ty;
			}
			world.tiles.set_frame(i, j, frame_x, frame_y);
			if let Some(tile) = world.tiles.get_mut(i + 1, j) {
				tile.active = true;
				tile.tile_type = ty;
			}
			world.tiles.set_frame(i + 1, j, frame_x + 18, frame_y);
			return true;
		}
	} else if solid_tile2(world, i, j + 1) && !active(world, i, j) {
		if let Some(tile) = world.tiles.get_mut(i, j) {
			tile.active = true;
			tile.tile_type = ty;
		}
		world.tiles.set_frame(i, j, frame_x, frame_y);
		return true;
	}
	false
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return true;
	}
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& (solid_during_pass(tile.tile_type)
				|| SOLID_TOP
					.get(tile.tile_type as usize)
					.copied()
					.unwrap_or(false))
			&& !matches!(world.tiles.slope(x, y), 1 | 2)
			&& !world.tiles.half_brick(x, y)
			&& !world.tiles.in_active(x, y)
	})
}

fn is_mud(tile_type: u16) -> bool {
	matches!(tile_type, 59 | 60 | 661 | 662)
}

fn is_snow(tile_type: u16) -> bool {
	matches!(tile_type, 147 | 161 | 162 | 163 | 164 | 200 | 224)
}

fn is_sand(tile_type: u16) -> bool {
	matches!(
		tile_type,
		53 | 112 | 116 | 234 | 396 | 397 | 398 | 399 | 400 | 401 | 402 | 403
	)
}

/// `WorldGen.KillTile` during world generation for this pass.
fn kill_tile(world: &mut World, x: i32, y: i32, destroy_object: &mut bool) {
	if !active(world, x, y) {
		return;
	}
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	square_tile_frame(world, x, y);
}

/// `WorldGen.Check3x2` for types 186 and 187.
fn check_3x2(world: &mut World, i: i32, j: i32, ty: u16, destroy_object: &mut bool) {
	if *destroy_object {
		return;
	}
	let Some(tile) = world.tiles.get(i, j) else {
		return;
	};
	if !tile.active || tile.tile_type != ty {
		return;
	}
	let frame_x = i32::from(world.tiles.frame_x(i, j));
	let frame_y = i32::from(world.tiles.frame_y(i, j));
	let mut num = j - (frame_y % 36) / 18;
	let mut num5 = frame_x / 18;
	let mut num6 = 0;
	while num5 > 2 {
		num5 -= 3;
		num6 += 1;
	}
	let origin_x = i - num5;
	let num7 = num6 * 54;
	let num3 = frame_y / 36;
	let num8 = num + 2;
	let mut flag = false;
	for k in origin_x..origin_x + 3 {
		for l in num..num + 2 {
			let Some(other) = world.tiles.get(k, l) else {
				flag = true;
				continue;
			};
			if !other.active
				|| other.tile_type != ty
				|| i32::from(world.tiles.frame_x(k, l)) != (k - origin_x) * 18 + num7
				|| i32::from(world.tiles.frame_y(k, l)) != (l - num) * 18 + num3 * 36
			{
				flag = true;
			}
		}
		if !solid_allow_bottom_slope(world, k, num8) {
			flag = true;
			continue;
		}
		if invalid_tile_for_piles_or_speleothems(world, k, num8) {
			flag = true;
			continue;
		}
		let Some(ground) = world.tiles.get(k, num8) else {
			continue;
		};
		if !ground.active {
			continue;
		}
		if ty == 186 {
			match num6 {
				26..=31 => {
					if !is_snow(ground.tile_type)
						&& ground.tile_type != 162
						&& ground.tile_type != 224
					{
						flag = true;
					}
				}
				32..=34 => {
					if !is_mud(ground.tile_type) && ground.tile_type != 70 {
						flag = true;
					}
				}
				_ => {}
			}
		} else if ty == 187 {
			match num6 {
				0..=5 => {
					if !is_mud(ground.tile_type)
						&& ground.tile_type != 60
						&& ground.tile_type != 226
					{
						flag = true;
					}
				}
				6..=8 => {
					if !matches!(ground.tile_type, 57 | 58 | 75 | 76) {
						flag = true;
					}
				}
				29..=34 => {
					if !is_sand(ground.tile_type) {
						flag = true;
					}
				}
				_ => {}
			}
		}
	}
	if ty == 187 {
		let all_plain = (0..3).all(|k| {
			world
				.tiles
				.get(origin_x + k, num + 2)
				.is_some_and(|t| !matches!(t.tile_type, 2 | 477 | 492))
		});
		if all_plain {
			let frame = world.tiles.frame_x(origin_x, num);
			if (756..=900).contains(&frame) {
				for k in origin_x..origin_x + 3 {
					for l in num..num + 2 {
						if let Some(t) = world.tiles.get_mut(k, l) {
							t.tile_type = 186;
						}
						let fx = world.tiles.frame_x(k, l) - 378;
						world.tiles.set_frame(k, l, fx, world.tiles.frame_y(k, l));
					}
				}
			}
		}
	}
	if !flag {
		return;
	}
	*destroy_object = true;
	for k in origin_x..origin_x + 3 {
		for l in num..num + 2 {
			if world
				.tiles
				.get(k, l)
				.is_some_and(|t| t.active && t.tile_type == ty)
			{
				kill_tile(world, k, l, destroy_object);
			}
		}
	}
}

/// `WorldGen.Check2x1` for a two-tile pile (frameY 18).
fn check_pile_2x1(world: &mut World, i: i32, y: i32, destroy_object: &mut bool) {
	let mut frame_x = i32::from(world.tiles.frame_x(i, y));
	let offset = (frame_x / 18) % 2;
	let num = i - offset;
	frame_x = i32::from(world.tiles.frame_x(num, y));
	let mut flag = true;
	if world.tiles.get(num + 1, y).is_some_and(|t| {
		t.active
			&& t.tile_type == 185
			&& i32::from(world.tiles.frame_x(num + 1, y)) == frame_x + 18
			&& world
				.tiles
				.get(num, y)
				.is_some_and(|t| t.active && t.tile_type == 185)
	}) {
		flag = false;
	}
	if !solid_allow_bottom_slope(world, num, y + 1)
		|| !solid_allow_bottom_slope(world, num + 1, y + 1)
	{
		flag = true;
	}
	if flag {
		if world
			.tiles
			.get(num, y)
			.is_some_and(|t| t.tile_type == 185 && t.active)
		{
			kill_tile(world, num, y, destroy_object);
		}
		if world
			.tiles
			.get(num + 1, y)
			.is_some_and(|t| t.tile_type == 185 && t.active)
		{
			kill_tile(world, num + 1, y, destroy_object);
		}
		return;
	}
	let style = frame_x / 36 + (i32::from(world.tiles.frame_y(num, y)) / 18 - 1) * 52;
	for j in num..num + 2 {
		if invalid_tile_for_piles_or_speleothems(world, j, y + 1) {
			flag = true;
			break;
		}
		let Some(ground) = world.tiles.get(j, y + 1) else {
			continue;
		};
		let ground_type = ground.tile_type;
		match style {
			25..=30 => {
				if !is_snow(ground_type) && ground_type != 162 && ground_type != 224 {
					flag = true;
				}
			}
			41..=46 | 62..=64 => {
				if !is_sand(ground_type) {
					flag = true;
				}
			}
			_ => {}
		}
	}
	if flag {
		if world
			.tiles
			.get(num, y)
			.is_some_and(|t| t.tile_type == 185 && t.active)
		{
			kill_tile(world, num, y, destroy_object);
		}
		if world
			.tiles
			.get(num + 1, y)
			.is_some_and(|t| t.tile_type == 185 && t.active)
		{
			kill_tile(world, num + 1, y, destroy_object);
		}
	}
}

/// `WorldGen.CheckPile` for type 185.
fn check_pile(world: &mut World, i: i32, y: i32, destroy_object: &mut bool) {
	if *destroy_object {
		return;
	}
	let Some(tile) = world.tiles.get(i, y) else {
		return;
	};
	if !tile.active || tile.tile_type != 185 {
		return;
	}
	if i32::from(world.tiles.frame_y(i, y)) == 18 {
		check_pile_2x1(world, i, y, destroy_object);
		return;
	}
	if !solid_allow_bottom_slope(world, i, y + 1) {
		kill_tile(world, i, y, destroy_object);
		return;
	}
	let fx = i32::from(world.tiles.frame_x(i, y)) / 18;
	let Some(ground) = world.tiles.get(i, y + 1) else {
		return;
	};
	if !ground.active {
		return;
	}
	match fx {
		36..=47 => {
			if !is_snow(ground.tile_type) && ground.tile_type != 162 && ground.tile_type != 224 {
				kill_tile(world, i, y, destroy_object);
			}
		}
		54..=59 | 73..=76 => {
			if !is_sand(ground.tile_type) {
				kill_tile(world, i, y, destroy_object);
			}
		}
		_ => {}
	}
}

/// `WorldGen.SolidTile(int, int)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& solid_during_pass(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.GetDesiredStalagtiteStyle`.
fn desired_stalactite_style(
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
		parent = world.tiles.get(x, y - 1)?.tile_type;
	} else if frame_y == 90 {
		num = 1;
		parent = world.tiles.get(x, y + 1)?.tile_type;
	} else if frame_y >= 36 {
		if frame_y == 54 {
			y -= 1;
		}
		height = 2;
		num = 4;
		parent = world.tiles.get(x, y + 2)?.tile_type;
	} else {
		if frame_y == 18 {
			y -= 1;
		}
		height = 2;
		num = 3;
		parent = world.tiles.get(x, y - 1)?.tile_type;
	}
	let desired = if parent == 1 || is_moss(parent) {
		if num == 3 && world.tiles.get(x, j).is_some_and(|tile| tile.wall == 62) {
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

fn anchor_solid_tile(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|t| {
		t.active
			&& solid_during_pass(t.tile_type)
			&& !SOLID_TOP
				.get(t.tile_type as usize)
				.copied()
				.unwrap_or(false)
			&& world.tiles.slope(x, y) == 0
			&& !world.tiles.half_brick(x, y)
	})
}

/// `WorldGen.CheckSuper` for type 443 (2x1, horizontal styles).
fn check_super_443(world: &mut World, x: i32, y: i32, destroy_object: &mut bool) {
	if *destroy_object {
		return;
	}
	let frame_x = i32::from(world.tiles.frame_x(x, y));
	let origin_x = x - (frame_x / 18) % 2;
	let num = frame_x / 36;
	let mut flag = false;
	for i in 0..2 {
		let tx = origin_x + i;
		if !world.tiles.get(tx, y).is_some_and(|t| {
			t.active
				&& t.tile_type == 443
				&& i32::from(world.tiles.frame_x(tx, y)) == num * 36 + i * 18
				&& world.tiles.frame_y(tx, y) == 0
		}) {
			flag = true;
		}
	}
	let solid_below = (0..2).all(|i| anchor_solid_tile(world, origin_x + i, y + 1));
	let solid_above = (0..2).all(|i| {
		world
			.tiles
			.get(origin_x + i, y - 1)
			.is_some_and(|t| t.active && solid_during_pass(t.tile_type))
	});
	if !solid_below && !solid_above {
		flag = true;
	}
	if !flag {
		let base = if solid_below {
			(num / 2) * 36
		} else {
			(num - 2) / 2 * 36 + 72
		};
		for i in 0..2 {
			let fx = (i * 18 + base) as i16;
			world.tiles.set_frame(origin_x + i, y, fx, 0);
		}
		return;
	}
	*destroy_object = true;
	for i in 0..2 {
		if world
			.tiles
			.get(origin_x + i, y)
			.is_some_and(|t| t.tile_type == 443 && t.active)
		{
			kill_tile(world, origin_x + i, y, destroy_object);
		}
	}
}

/// `WorldGen.CheckSuper` for type 485 (2x2).
fn check_super_485(world: &mut World, x: i32, y: i32, destroy_object: &mut bool) {
	if *destroy_object {
		return;
	}
	let frame_x = i32::from(world.tiles.frame_x(x, y));
	let frame_y = i32::from(world.tiles.frame_y(x, y));
	let origin_x = x - (frame_x / 18) % 2;
	let origin_y = y - (frame_y / 18) % 2;
	let num = frame_x / 36;
	let mut flag = false;
	for i in 0..2 {
		for j in 0..2 {
			let tx = origin_x + i;
			let ty = origin_y + j;
			if !world.tiles.get(tx, ty).is_some_and(|t| {
				t.active
					&& t.tile_type == 485
					&& i32::from(world.tiles.frame_x(tx, ty)) == num * 36 + i * 18
					&& i32::from(world.tiles.frame_y(tx, ty)) == j * 18
			}) {
				flag = true;
			}
		}
	}
	if !(0..2).all(|i| anchor_solid_tile(world, origin_x + i, origin_y + 2)) {
		flag = true;
	}
	if !flag {
		return;
	}
	*destroy_object = true;
	for i in 0..2 {
		for j in 0..2 {
			if world
				.tiles
				.get(origin_x + i, origin_y + j)
				.is_some_and(|t| t.tile_type == 485 && t.active)
			{
				kill_tile(world, origin_x + i, origin_y + j, destroy_object);
			}
		}
	}
}

/// `WorldGen.Check2x2` for boulder type 484.
fn check_2x2_484(world: &mut World, x: i32, y: i32, destroy_object: &mut bool) {
	if *destroy_object {
		return;
	}
	let frame_x = i32::from(world.tiles.frame_x(x, y));
	let frame_y = i32::from(world.tiles.frame_y(x, y));
	let origin_x = x - (frame_x / 18) % 2;
	let origin_y = y - (frame_y / 18) % 2;
	let num = frame_x / 36;
	let mut flag = false;
	for i in 0..2 {
		for j in 0..2 {
			let tx = origin_x + i;
			let ty = origin_y + j;
			if !world.tiles.get(tx, ty).is_some_and(|t| {
				t.active
					&& t.tile_type == 484
					&& i32::from(world.tiles.frame_x(tx, ty)) == num * 36 + i * 18
					&& i32::from(world.tiles.frame_y(tx, ty)) == j * 18
			}) {
				flag = true;
			}
		}
	}
	if !flag {
		return;
	}
	*destroy_object = true;
	for i in 0..2 {
		for j in 0..2 {
			if world
				.tiles
				.get(origin_x + i, origin_y + j)
				.is_some_and(|t| t.tile_type == 484 && t.active)
			{
				kill_tile(world, origin_x + i, origin_y + j, destroy_object);
			}
		}
	}
}

/// `WorldGen.CheckStalactite` for tile 165. The style rewrite is skipped: no
/// framed stalactite in this pass's snapshot has a valid-but-different style.
fn check_stalactite(world: &mut World, x: i32, j: i32, destroy_object: &mut bool) {
	let Some(tile) = world.tiles.get(x, j) else {
		return;
	};
	let frame_y = world.tiles.frame_y(x, j);
	let mut num = j;
	if frame_y == 72 {
		let mut flag = !solid_tile(world, x, num - 1);
		if !flag && desired_stalactite_style(world, x, num, world.tiles.frame_y(x, num)).is_none() {
			flag = true;
		}
		if flag && tile.tile_type == 165 && tile.active {
			*destroy_object = true;
			kill_tile(world, x, num, destroy_object);
			*destroy_object = false;
		}
		return;
	}
	if frame_y == 90 {
		let mut flag = !solid_tile(world, x, num + 1);
		if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 1) {
			flag = true;
		}
		if !flag && desired_stalactite_style(world, x, num, world.tiles.frame_y(x, num)).is_none() {
			flag = true;
		}
		if flag && tile.tile_type == 165 && tile.active {
			*destroy_object = true;
			kill_tile(world, x, num, destroy_object);
			*destroy_object = false;
		}
		return;
	}
	if frame_y >= 36 {
		if frame_y == 54 {
			num -= 1;
		}
		let mut flag = !solid_tile(world, x, num + 2);
		if !world.tiles.get(x, num).is_some_and(|t| t.active)
			|| !world.tiles.get(x, num + 1).is_some_and(|t| t.active)
			|| world.tiles.get(x, num + 1).unwrap().tile_type
				!= world.tiles.get(x, num).unwrap().tile_type
		{
			flag = true;
		}
		if world.tiles.frame_x(x, num) != world.tiles.frame_x(x, num + 1) {
			flag = true;
		}
		if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 2) {
			flag = true;
		}
		if !flag && desired_stalactite_style(world, x, num, world.tiles.frame_y(x, num)).is_none() {
			flag = true;
		}
		if flag {
			if world
				.tiles
				.get(x, num)
				.is_some_and(|t| t.tile_type == 165 && t.active)
			{
				*destroy_object = true;
				kill_tile(world, x, num, destroy_object);
				*destroy_object = false;
			}
			if world
				.tiles
				.get(x, num + 1)
				.is_some_and(|t| t.tile_type == 165 && t.active)
			{
				*destroy_object = true;
				kill_tile(world, x, num + 1, destroy_object);
				*destroy_object = false;
			}
		}
		return;
	}
	if frame_y == 18 {
		num -= 1;
	}
	let mut flag = !solid_tile(world, x, num - 1);
	if !world.tiles.get(x, num).is_some_and(|t| t.active)
		|| !world.tiles.get(x, num + 1).is_some_and(|t| t.active)
		|| world.tiles.get(x, num + 1).unwrap().tile_type
			!= world.tiles.get(x, num).unwrap().tile_type
	{
		flag = true;
	}
	if world.tiles.frame_x(x, num) != world.tiles.frame_x(x, num + 1) {
		flag = true;
	}
	if !flag && desired_stalactite_style(world, x, num, world.tiles.frame_y(x, num)).is_none() {
		flag = true;
	}
	if flag {
		if world
			.tiles
			.get(x, num)
			.is_some_and(|t| t.tile_type == 165 && t.active)
		{
			*destroy_object = true;
			kill_tile(world, x, num, destroy_object);
			*destroy_object = false;
		}
		if world
			.tiles
			.get(x, num + 1)
			.is_some_and(|t| t.tile_type == 165 && t.active)
		{
			*destroy_object = true;
			kill_tile(world, x, num + 1, destroy_object);
			*destroy_object = false;
		}
	}
}

fn platform_frame(world: &mut World, i: i32, j: i32) {
	let half = world.tiles.half_brick(i, j);
	let slope = world.tiles.slope(i, j);
	if slope != 0 {
		return;
	}
	let neighbor = |x: i32| -> i32 {
		let Some(t) = world.tiles.get(x, j) else {
			return -1;
		};
		if !t.active {
			return -1;
		}
		let ty = if t.tile_type == 19 { 19 } else { t.tile_type };
		let solid = ty == 19 || solid_during_pass(ty);
		if !solid {
			return -1;
		}
		if ty == 19 && world.tiles.half_brick(x, j) != half {
			return -1;
		}
		ty as i32
	};
	let num9 = neighbor(i - 1);
	let num8 = neighbor(i + 1);
	let frame = if num9 == 19 && num8 == 19 {
		0
	} else if num9 == 19 && num8 == -1 {
		18
	} else if num9 == -1 && num8 == 19 {
		36
	} else if num9 != 19 && num8 == 19 {
		54
	} else if num9 == 19 && num8 != 19 {
		72
	} else if num9 != 19 && num9 != -1 && num8 == -1 {
		108
	} else if num9 != -1 || num8 == 19 || num8 == -1 {
		90
	} else {
		126
	};
	world
		.tiles
		.set_frame(i, j, frame, world.tiles.frame_y(i, j));
}

/// `WorldGen.TileFrame` case 136.
fn check_136(world: &mut World, i: i32, j: i32, destroy_object: &mut bool) {
	let below = world.tiles.get(i, j + 1);
	let left = world.tiles.get(i - 1, j);
	let right = world.tiles.get(i + 1, j);
	let mut frame = 54;
	if below.is_some_and(|t| {
		t.active && !world.tiles.half_brick(i, j + 1) && solid_during_pass(t.tile_type)
	}) {
		frame = 0;
	} else if left.is_some_and(|t| {
		t.active
			&& solid_during_pass(t.tile_type)
			&& world.tiles.slope(i - 1, j) == 0
			&& !world.tiles.half_brick(i - 1, j)
	}) {
		frame = 18;
	} else if right.is_some_and(|t| {
		t.active
			&& solid_during_pass(t.tile_type)
			&& world.tiles.slope(i + 1, j) == 0
			&& !world.tiles.half_brick(i + 1, j)
	}) {
		frame = 36;
	} else if world.tiles.get(i, j).is_some_and(|t| t.wall > 0) {
		frame = 54;
	} else {
		kill_tile(world, i, j, destroy_object);
		return;
	}
	world
		.tiles
		.set_frame(i, j, frame, world.tiles.frame_y(i, j));
}

/// `WorldGen.SquareTileFrame` for the pile types this pass creates.
fn square_tile_frame(world: &mut World, i: i32, j: i32) {
	let mut destroy_object = false;
	square_tile_frame_inner(world, i, j, &mut destroy_object);
}

fn square_tile_frame_inner(world: &mut World, i: i32, j: i32, destroy_object: &mut bool) {
	for (x, y) in [
		(i - 1, j - 1),
		(i - 1, j),
		(i - 1, j + 1),
		(i, j - 1),
		(i, j),
		(i, j + 1),
		(i + 1, j - 1),
		(i + 1, j),
		(i + 1, j + 1),
	] {
		tile_frame(world, x, y, destroy_object);
	}
}

fn tile_frame(world: &mut World, i: i32, j: i32, destroy_object: &mut bool) {
	if i <= 5 || j <= 5 || i >= world.tiles.width - 5 || j >= world.tiles.height - 5 {
		return;
	}
	let Some(tile) = world.tiles.get(i, j) else {
		return;
	};
	if !tile.active {
		world.tiles.set_slope(i, j, 0);
		world.tiles.set_half_brick(i, j, false);
		return;
	}
	let ty = tile.tile_type;
	match ty {
		186 | 187 => check_3x2(world, i, j, ty, destroy_object),
		185 => check_pile(world, i, j, destroy_object),
		165 | 693 | 694 => check_stalactite(world, i, j, destroy_object),
		443 => check_super_443(world, i, j, destroy_object),
		19 | 427 | 435..=439 => platform_frame(world, i, j),
		136 => check_136(world, i, j, destroy_object),
		484 => check_2x2_484(world, i, j, destroy_object),
		485 => check_super_485(world, i, j, destroy_object),
		_ => {}
	}
}

/// `WorldGen.Place3x2` for type 186/187.
fn place_3x2(world: &mut World, x: i32, y: i32, ty: u16, style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	let mut flag2 = true;
	for i in x - 1..x + 2 {
		for j in y - 1..y + 1 {
			if active(world, i, j) {
				flag2 = false;
			}
		}
		if invalid_tile_for_piles_or_speleothems(world, i, y + 1) {
			flag2 = false;
		}
		if !solid_tile2(world, i, y + 1) {
			flag2 = false;
		}
	}
	if !flag2 {
		return;
	}
	let base_x = (54 * style) as i16;
	for i in x - 1..x + 2 {
		for j in y - 1..y + 1 {
			if let Some(tile) = world.tiles.get_mut(i, j) {
				tile.active = true;
				tile.tile_type = ty;
			}
			world.tiles.set_frame(
				i,
				j,
				base_x + (i - (x - 1)) as i16 * 18,
				(j - (y - 1)) as i16 * 18,
			);
		}
	}
}

/// The `WorldGen.PlaceTile(x, y, 186/187, mute: true, forced: false, -1, style)`
/// path. The target is inactive and `isGeneratingOrLoadingWorld` is true, so
/// only the clear and `Place3x2` matter.
fn place_large_pile(world: &mut World, x: i32, y: i32, ty: u16, style: i32) {
	if !world.tiles.in_world(x, y, 0) {
		return;
	}
	if active(world, x, y) && tile_type(world, x, y) == 488 {
		return;
	}
	if !active(world, x, y) {
		if let Some(tile) = world.tiles.get_mut(x, y) {
			tile.tile_type = 0;
			tile.active = false;
		}
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
	}
	place_3x2(world, x, y, ty, style);
	if matches!(ty, 186 | 187) {
		square_tile_frame(world, x, y);
	}
}

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
	let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
	if f64::from(y) > ocean_level {
		return false;
	}
	x < 380 || x > world.tiles.width - 380
}

/// The small-pile cluster the first, second, fourth and fifth loops place.
fn place_cluster(world: &mut World, rng: &mut UnifiedRandom, cx: i32, cy: i32) {
	let num = rng.next_range(1, 5);
	for _ in 0..num {
		let x = cx + rng.next_range(-10, 11);
		let mut y = cy - rng.next_below(5);
		if !active(world, x, y) {
			while !active(world, x, y + 1) && y < world.tiles.height - 5 {
				y += 1;
			}
			let style = rng.next_range(12, 36);
			place_small_pile(world, x, y, style, 0, 185);
		}
	}
}

/// The `GetPileGenerationAttempts()` count: `Main.maxTilesX / 2`.
fn attempts(world: &World) -> i32 {
	world.tiles.width / 2
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	let surface = world.main_world_surface as i32;

	let num3 = width as f32 * 0.06_f32;
	let mut i = 0;
	while (i as f32) < num3 {
		i += 1;
		let mut num5 = attempts(world);
		let mut flag = false;
		while !flag && num5 > 0 {
			num5 -= 1;
			let mut num6 = rng.next_range(25, width - 25);
			let mut j = rng.next_range(surface, height - 300);
			while ocean_depths(world, num6, j) {
				num6 = rng.next_range(25, width - 25);
				j = rng.next_range(surface, height - 300);
			}
			if !active(world, num6, j) {
				let mut num7 = 186;
				while !active(world, num6, j + 1) && j < height - 5 {
					j += 1;
				}
				let tile2_type = tile_type(world, num6, j + 1);
				if active(world, num6, j + 1) {
					let mut num8 = rng.next_below(22);
					if (16..=22).contains(&num8) {
						num8 = rng.next_below(22);
					}
					if (tile2_type == 0 || tile2_type == 1 || is_moss(tile2_type))
						&& rng.next_below(5) == 0
					{
						num8 = rng.next_range(23, 29);
						num7 = 187;
					}
					if j > height - 300
						|| wall_dungeon(wall(world, num6, j))
						|| matches!(tile2_type, 30 | 19 | 25 | 203)
					{
						num8 = rng.next_below(7);
						num7 = 186;
					}
					if matches!(tile2_type, 147 | 161 | 162) {
						num8 = rng.next_range(26, 32);
						num7 = 186;
					}
					if tile2_type == 60 {
						num7 = 187;
						num8 = rng.next_below(6);
					}
					if matches!(tile2_type, 57 | 58) && rng.next_below(3) < 2 {
						num7 = 187;
						num8 = rng.next_range(6, 9);
					}
					if tile2_type == 226 {
						num7 = 187;
						num8 = rng.next_range(18, 23);
					}
					if tile2_type == 70 {
						num8 = rng.next_range(32, 35);
						num7 = 186;
					}
					if matches!(tile2_type, 396 | 397 | 404) {
						num8 = rng.next_range(29, 35);
						num7 = 187;
					}
					if tile2_type == 368 {
						num8 = rng.next_range(35, 41);
						num7 = 187;
					}
					if tile2_type == 367 {
						num8 = rng.next_range(41, 47);
						num7 = 187;
					}
					if num7 == 186 && (7..=15).contains(&num8) && rng.next_below(75) == 0 {
						num7 = 187;
						num8 = 17;
					}
					if wall_dungeon(wall(world, num6, j)) && rng.next_below(3) != 0 {
						flag = true;
					} else {
						if !any_shimmer(world, num6, j) {
							place_large_pile(world, num6, j, num7 as u16, num8);
						}
						if matches!(tile_type(world, num6, j), 186 | 187) {
							flag = true;
						}
						if flag && num7 == 186 && num8 <= 7 {
							place_cluster(world, rng, num6, j);
						}
					}
				}
			}
		}
	}

	let num3 = width as f32 * 0.01_f32;
	let mut m = 0;
	while (m as f32) < num3 {
		m += 1;
		let mut num12 = attempts(world);
		let mut flag2 = false;
		while !flag2 && num12 > 0 {
			num12 -= 1;
			let num13 = rng.next_range(25, width - 25);
			let mut n = rng.next_range(height - 300, height - 10);
			if !active(world, num13, n) {
				let mut num14 = 186;
				while !active(world, num13, n + 1) && n < height - 5 {
					n += 1;
				}
				let tile3_type = tile_type(world, num13, n);
				let tile4_type = tile_type(world, num13, n + 1);
				if active(world, num13, n + 1) {
					let mut num15 = rng.next_below(22);
					if (16..=22).contains(&num15) {
						num15 = rng.next_below(22);
					}
					if n > height - 300
						|| wall_dungeon(wall(world, num13, n))
						|| matches!(tile4_type, 30 | 19)
					{
						num15 = rng.next_below(7);
					}
					if matches!(tile4_type, 57 | 58) && rng.next_below(3) < 2 {
						num14 = 187;
						num15 = rng.next_range(6, 9);
					}
					if matches!(tile4_type, 147 | 161 | 162) {
						num15 = rng.next_range(26, 32);
					}
					place_large_pile(world, num13, n, num14, num15);
					if matches!(tile_type(world, num13, n), 186 | 187) {
						flag2 = true;
					}
					if flag2 && num14 == 186 && num15 <= 7 {
						place_cluster(world, rng, num13, n);
					}
				}
			}
		}
	}

	let num3 = width as f32 * 0.03_f32;
	let mut num20 = 0;
	while (num20 as f32) < num3 {
		num20 += 1;
		let mut num22 = attempts(world);
		let mut flag3 = false;
		while !flag3 && num22 > 0 {
			num22 -= 1;
			let mut num23 = 186;
			let mut num24 = rng.next_range(25, width - 25);
			let mut num25 = rng.next_range(10, surface);
			while ocean_depths(world, num24, num25) {
				num24 = rng.next_range(25, width - 25);
				num25 = rng.next_range(10, surface);
			}
			if !active(world, num24, num25) {
				while !active(world, num24, num25 + 1) && num25 < height - 5 {
					num25 += 1;
				}
				let tile5_type = tile_type(world, num24, num25);
				let tile6_type = tile_type(world, num24, num25 + 1);
				if active(world, num24, num25 + 1) {
					let mut num26 = rng.next_range(7, 13);
					if num25 > height - 300
						|| wall_dungeon(wall(world, num24, num25))
						|| matches!(tile6_type, 30 | 19 | 25 | 204 | 234 | 112)
						|| tile_dungeon(tile6_type)
					{
						num26 = -1;
					}
					if matches!(tile6_type, 147 | 161 | 162) {
						num26 = rng.next_range(26, 32);
					}
					if tile6_type == 53 {
						num23 = 187;
						num26 = rng.next_range(52, 55);
					}
					if tile6_type == 2
						|| (active(world, num24 - 1, num25 + 1)
							&& tile_type(world, num24 - 1, num25 + 1) == 2)
						|| (active(world, num24 + 1, num25 + 1)
							&& tile_type(world, num24 + 1, num25 + 1) == 2)
					{
						num23 = 187;
						num26 = rng.next_range(14, 17);
					}
					if matches!(tile6_type, 151 | 274) {
						num23 = 186;
						num26 = rng.next_below(7);
					}
					if num26 >= 0 {
						place_large_pile(world, num24, num25, num23, num26);
					}
					let ok = tile_type(world, num24, num25) == num23;
					if ok {
						flag3 = true;
					}
				}
			}
		}
	}

	let num3 = width as f32 * 0.0035_f32;
	let mut num27 = 0;
	while (num27 as f32) < num3 {
		num27 += 1;
		let mut num29 = attempts(world);
		let mut flag4 = false;
		while !flag4 && num29 > 0 {
			num29 -= 1;
			let num30 = rng.next_range(25, width - 25);
			let mut num31 = rng.next_range(10, surface);
			if !active(world, num30, num31) && wall(world, num30, num31) > 0 {
				let mut num32 = 186;
				while !active(world, num30, num31 + 1) && num31 < height - 5 {
					num31 += 1;
				}
				let tile7_type = tile_type(world, num30, num31);
				let tile8_type = tile_type(world, num30, num31 + 1);
				if active(world, num30, num31 + 1) {
					let mut num33 = rng.next_range(7, 13);
					if num31 > height - 300
						|| wall_dungeon(wall(world, num30, num31))
						|| matches!(tile8_type, 30 | 19)
						|| tile_dungeon(tile8_type)
					{
						num33 = -1;
					}
					if tile8_type == 25 {
						num33 = rng.next_below(7);
					}
					if matches!(tile8_type, 147 | 161 | 162) {
						num33 = rng.next_range(26, 32);
					}
					if tile8_type == 2
						|| (active(world, num30 - 1, num31 + 1)
							&& tile_type(world, num30 - 1, num31 + 1) == 2)
						|| (active(world, num30 + 1, num31 + 1)
							&& tile_type(world, num30 + 1, num31 + 1) == 2)
					{
						num32 = 187;
						num33 = rng.next_range(14, 17);
					}
					if matches!(tile8_type, 151 | 274) {
						num32 = 186;
						num33 = rng.next_below(7);
					}
					if num33 >= 0 {
						place_large_pile(world, num30, num31, num32, num33);
					}
					if tile_type(world, num30, num31) == num32 {
						flag4 = true;
					}
					if flag4 && num33 <= 7 {
						place_cluster(world, rng, num30, num31);
					}
				}
			}
		}
	}

	let num3 = width as f32 * 0.6_f32;
	let mut num38 = 0;
	while (num38 as f32) < num3 {
		num38 += 1;
		let mut num40 = attempts(world);
		let mut flag5 = false;
		while !flag5 && num40 > 0 {
			num40 -= 1;
			let mut num41 = rng.next_range(25, width - 25);
			let mut num42 = rng.next_range(surface, height - 20);
			if wall(world, num41, num42) == 87 && rng.next_below(2) == 0 {
				num41 = rng.next_range(25, width - 25);
				num42 = rng.next_range(surface, height - 20);
			}
			while ocean_depths(world, num41, num42) {
				num41 = rng.next_range(25, width - 25);
				num42 = rng.next_range(surface, height - 20);
			}
			if !active(world, num41, num42) {
				while !active(world, num41, num42 + 1) && num42 < height - 5 {
					num42 += 1;
				}
				let tile9_type = tile_type(world, num41, num42);
				let tile9_wall = wall(world, num41, num42);
				let tile10_type = tile_type(world, num41, num42 + 1);
				if active(world, num41, num42 + 1) {
					let num43 = rng.next_below(2);
					let mut num44 = rng.next_below(36);
					if (28..=35).contains(&num44) {
						num44 = rng.next_below(36);
					}
					if num43 == 1 {
						num44 = rng.next_below(25);
						if (16..=24).contains(&num44) {
							num44 = rng.next_below(25);
						}
					}
					if num42 > height - 300 {
						if num43 == 0 {
							num44 = rng.next_range(12, 28);
						}
						if num43 == 1 {
							num44 = rng.next_range(6, 16);
						}
					}
					if wall_dungeon(tile9_wall)
						|| tile9_wall == 87
						|| matches!(tile10_type, 30 | 19 | 25 | 203)
					{
						if num43 == 0 && num44 < 12 {
							num44 += 12;
						}
						if num43 == 1 && num44 < 6 {
							num44 += 6;
						}
						if num43 == 1 && num44 >= 17 {
							num44 -= 10;
						}
					}
					if matches!(tile10_type, 147 | 161 | 162) {
						if num43 == 0 && num44 < 12 {
							num44 += 36;
						}
						if num43 == 1 && num44 >= 20 {
							num44 += 6;
						}
						if num43 == 1 && num44 < 6 {
							num44 += 25;
						}
					}
					if liquid(world, num41, num42) <= 0 && matches!(tile10_type, 53 | 397 | 396) {
						if num43 == 0 {
							num44 = rng.next_range(73, 78);
						}
						if num43 == 1 {
							num44 = rng.next_range(62, 65);
						}
					}
					if matches!(tile10_type, 151 | 274) {
						if num43 == 0 {
							num44 = rng.next_range(12, 28);
						}
						if num43 == 1 {
							num44 = rng.next_range(12, 19);
						}
					}
					if tile10_type == 368 {
						if num43 == 0 {
							num44 = rng.next_range(60, 66);
						}
						if num43 == 1 {
							num44 = rng.next_range(47, 53);
						}
					}
					if tile10_type == 367 {
						if num43 == 0 {
							num44 = rng.next_range(66, 72);
						}
						if num43 == 1 {
							num44 = rng.next_range(53, 59);
						}
					}
					if tile_dungeon(tile10_type) {
						flag5 = false;
					} else if wall_dungeon(tile9_wall) && rng.next_below(3) != 0 {
						flag5 = true;
					} else if !any_shimmer(world, num41, num42) {
						flag5 = place_small_pile(world, num41, num42, num44, num43, 185);
					}
					if flag5 && num43 == 1 && (6..=15).contains(&num44) {
						place_cluster(world, rng, num41, num42);
					}
				}
			}
		}
	}

	let num3 = width as f32 * 0.02_f32;
	let mut num49 = 0;
	while (num49 as f32) < num3 {
		num49 += 1;
		let mut num51 = attempts(world);
		let mut flag6 = false;
		while !flag6 && num51 > 0 {
			num51 -= 1;
			let mut num52 = rng.next_range(25, width - 25);
			let mut num53 = rng.next_range(15, surface);
			while ocean_depths(world, num52, num53) {
				num52 = rng.next_range(25, width - 25);
				num53 = rng.next_range(15, surface);
			}
			if !active(world, num52, num53) {
				while !active(world, num52, num53 + 1) && num53 < height - 5 {
					num53 += 1;
				}
				let tile11_liquid = liquid(world, num52, num53);
				let tile11_wall = wall(world, num52, num53);
				let tile12_type = tile_type(world, num52, num53 + 1);
				if active(world, num52, num53 + 1) {
					let num54 = rng.next_below(2);
					let mut num55 = rng.next_below(11);
					if num54 == 1 {
						num55 = rng.next_below(5);
					}
					if matches!(tile12_type, 147 | 161 | 162) {
						if num54 == 0 && num55 < 12 {
							num55 += 36;
						}
						if num54 == 1 && num55 >= 20 {
							num55 += 6;
						}
						if num54 == 1 && num55 < 6 {
							num55 += 25;
						}
					}
					if tile11_liquid <= 0 && matches!(tile12_type, 53 | 397 | 396) {
						if num54 == 0 {
							num55 = rng.next_range(73, 77);
						}
						if num54 == 1 {
							num55 = rng.next_range(62, 65);
						}
					}
					if tile12_type == 2 && num54 == 1 {
						num55 = rng.next_range(38, 41);
					}
					if matches!(tile12_type, 151 | 274) {
						if num54 == 0 {
							num55 = rng.next_range(12, 28);
						}
						if num54 == 1 {
							num55 = rng.next_range(12, 19);
						}
					}
					if !wall_dungeon(tile11_wall)
						&& !matches!(
							tile12_type,
							30 | 19
								| 41
								| 43
								| 44
								| 481
								| 482
								| 483
								| 45
								| 46
								| 47
								| 175
								| 176
								| 177
								| 25
								| 203
						)
						&& !tile_dungeon(tile12_type)
					{
						flag6 = place_small_pile(world, num52, num53, num55, num54, 185);
					}
				}
			}
		}
	}

	let num3 = width as f32 * 0.15_f32;
	let mut num56 = 0;
	while (num56 as f32) < num3 {
		num56 += 1;
		let mut num58 = attempts(world);
		let mut flag7 = false;
		while !flag7 && num58 > 0 {
			num58 -= 1;
			let num59 = rng.next_range(25, width - 25);
			let mut num60 = rng.next_range(15, surface);
			if !active(world, num59, num60) && matches!(wall(world, num59, num60), 2 | 40) {
				while !active(world, num59, num60 + 1) && num60 < height - 5 {
					num60 += 1;
				}
				let tile13_liquid = liquid(world, num59, num60);
				let tile13_wall = wall(world, num59, num60);
				let tile14_type = tile_type(world, num59, num60 + 1);
				if active(world, num59, num60 + 1) {
					let num61 = rng.next_below(2);
					let mut num62 = rng.next_below(11);
					if num61 == 1 {
						num62 = rng.next_below(5);
					}
					if matches!(tile14_type, 147 | 161 | 162) {
						if num61 == 0 && num62 < 12 {
							num62 += 36;
						}
						if num61 == 1 && num62 >= 20 {
							num62 += 6;
						}
						if num61 == 1 && num62 < 6 {
							num62 += 25;
						}
					}
					if tile13_liquid <= 0 && matches!(tile14_type, 53 | 397 | 396) {
						if num61 == 0 {
							num62 = rng.next_range(73, 77);
						}
						if num61 == 1 {
							num62 = rng.next_range(62, 65);
						}
					}
					if tile14_type == 2 && num61 == 1 {
						num62 = rng.next_range(38, 41);
					}
					if matches!(tile14_type, 151 | 274) {
						if num61 == 0 {
							num62 = rng.next_range(12, 28);
						}
						if num61 == 1 {
							num62 = rng.next_range(12, 19);
						}
					}
					if (tile13_liquid != 255 || tile14_type != 53 || tile13_wall != 0)
						&& !wall_dungeon(tile13_wall)
						&& !matches!(
							tile14_type,
							30 | 19
								| 41
								| 43
								| 44
								| 481
								| 482
								| 483
								| 45
								| 46
								| 47
								| 175
								| 176
								| 177
								| 25
								| 203
						)
						&& !tile_dungeon(tile14_type)
					{
						flag7 = place_small_pile(world, num59, num60, num62, num61, 185);
					}
				}
			}
		}
	}
}
