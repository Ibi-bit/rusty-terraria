//! Pass 57: `SmoothWorld` (pass index 53 in the replay harness).
//!
//! Ports the inline `GenPassNameID.SmoothWorld` callback. Only the normal-seed
//! branch is reachable: `SecretSeed.addTeleporters` and
//! `Skyblock.denySomeGeneration` are off.
//!
//! `Main.tileSolid` is a live array in the oracle. At the start of this pass
//! `SetCrackedBrickSolidity(true)` makes 481-483 solid; entering the pass 137
//! and 484 are non-solid and 659 is non-solid (set during `Reset`). 190 and 192
//! are still solid until the pass ends, so those defaults are used here.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP, TILE_COUNT};

/// `WorldGen.beachDistance` is not read by this pass.

/// `TileID.Sets.PreventsSlopesDuringGeneration`.
fn prevents_slopes(tile_type: u16) -> bool {
	matches!(tile_type, 48 | 137 | 232 | 191 | 151 | 274 | 135 | 442 | 428)
}

/// `TileID.Sets.CanBeClearedDuringGeneration`.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400 | 401 | 397 | 398 | 399 | 404 | 368 | 367 | 41 | 43 | 44 | 481 | 482 | 483 | 226 | 237
	)
}

/// `TileID.Sets.Conversion.Sand`.
fn conversion_sand(tile_type: u16) -> bool {
	matches!(tile_type, 53 | 112 | 116 | 234)
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `Main.tileSolid[tile_type]` as it stands during this pass.
fn solid_type(tile_type: u16) -> bool {
	if matches!(tile_type, 137 | 484 | 659) {
		false
	} else {
		is_solid(tile_type)
	}
}

/// `WorldGen.ForbidsSloping`.
fn forbids_sloping(tile_type: u16) -> bool {
	matches!(
		tile_type,
		21 | 26 | 77 | 88 | 235 | 237 | 441 | 467 | 468 | 470 | 475 | 488 | 597
	)
}

/// `TileID.Sets.IsATreeTrunk`.
fn is_tree_trunk(tile_type: u16) -> bool {
	matches!(
		tile_type,
		5 | 72 | 583 | 584 | 585 | 586 | 587 | 588 | 589 | 596 | 616 | 634
	)
}

/// `TileID.Sets.PreventsTileRemovalIfOnTopOfIt`.
fn prevents_removal(tile_type: u16) -> bool {
	matches!(
		tile_type,
		5 | 323 | 72 | 488 | 26 | 583 | 584 | 585 | 586 | 587 | 588 | 589 | 596 | 616 | 470 | 475 | 634
	)
}

/// `WorldGen.IsAContainer`.
fn is_a_container(tile_type: u16) -> bool {
	matches!(tile_type, 21 | 467 | 88 | 470 | 475 | 441 | 468)
}

/// `WorldGen.IsLockedDoor`.
fn is_locked_door(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.tile_type == 10
			&& (594..=646).contains(&world.tiles.frame_y(x, y))
			&& world.tiles.frame_x(x, y) < 54
	})
}

/// `WorldGen.SolidTile`.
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

/// `WorldGen.SolidOrSlopedTile`.
fn solid_or_sloped(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& solid_type(tile.tile_type)
			&& !SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
			&& !world.tiles.in_active(x, y)
	})
}

/// `WorldGen.TileEmpty`.
fn tile_empty(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_none_or(|tile| !tile.active || world.tiles.in_active(x, y))
}

/// `Tile.blockType`.
fn block_type(world: &World, x: i32, y: i32) -> i32 {
	if world.tiles.half_brick(x, y) {
		return 1;
	}
	let slope = i32::from(world.tiles.slope(x, y));
	if slope > 0 {
		slope + 1
	} else {
		0
	}
}

/// `WorldGen.CheckTileBreakability_HasReasonToReturnEarly`.
fn has_reason_to_return_early(
	world: &World,
	ignore_type: u16,
	target: Option<&crate::world::Tile>,
	target_x: i32,
	target_y: i32,
	scan_for_container: bool,
) -> bool {
	let Some(target) = target else {
		return false;
	};
	if ignore_type != target.tile_type {
		if target.tile_type == 77 {
			return true;
		}
		if prevents_removal(target.tile_type) {
			return true;
		}
	}
	if is_locked_door(world, target_x, target_y) {
		return true;
	}
	if scan_for_container && is_a_container(target.tile_type) {
		return true;
	}
	false
}

/// `WorldGen.CheckBoulderChest`.
fn check_boulder_chest(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	let mut num = i32::from(world.tiles.frame_x(x, y)) / 18 * -1;
	if num < -1 {
		num += 2;
	}
	let chest_x = x + num;
	let mut num2 = i32::from(world.tiles.frame_y(x, y));
	while num2 >= 36 {
		num2 -= 36;
	}
	let chest_y = y - num2 / 18;
	has_reason_to_return_early(
		world,
		tile.tile_type,
		world.tiles.get(chest_x, chest_y - 1),
		chest_x,
		chest_y - 1,
		true,
	) || has_reason_to_return_early(
		world,
		tile.tile_type,
		world.tiles.get(chest_x + 1, chest_y - 1),
		chest_x + 1,
		chest_y - 1,
		true,
	)
}

/// `WorldGen.CanKillTile`.
fn can_kill_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if !tile.active {
		return false;
	}
	if tile.wall == 350 {
		return false;
	}
	if let Some(above) = world.tiles.get(x, y - 1) {
		if above.active {
			let above_type = above.tile_type;
			if is_tree_trunk(above_type)
				&& tile.tile_type != above_type
				&& (world.tiles.frame_x(x, y - 1) != 66
					|| !(0..=44).contains(&world.tiles.frame_y(x, y - 1)))
				&& (world.tiles.frame_x(x, y - 1) != 88
					|| !(66..=110).contains(&world.tiles.frame_y(x, y - 1)))
				&& world.tiles.frame_y(x, y - 1) < 198
			{
				return false;
			}
			match above_type {
				323 => {
					if tile.tile_type != above_type
						&& matches!(world.tiles.frame_x(x, y - 1), 66 | 220)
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
						let num = i32::from(world.tiles.frame_x(x, y - 1)) / 18;
						if (0..=1).contains(&num) || (4..=5).contains(&num) {
							return false;
						}
					}
				}
				_ => {}
			}
		}
	}
	if is_boulder(tile.tile_type) && check_boulder_chest(world, x, y) {
		return false;
	}
	match tile.tile_type {
		10 => {
			if is_locked_door(world, x, y) {
				return false;
			}
		}
		235 => {
			let frame_x = i32::from(world.tiles.frame_x(x, y));
			let num2 = x - frame_x % 54 / 18;
			for k in 0..3 {
				if let Some(tile3) = world.tiles.get(num2 + k, y - 1) {
					if tile3.active
						&& has_reason_to_return_early(
							world,
							tile.tile_type,
							Some(tile3),
							num2 + k,
							y - 1,
							true,
						)
					{
						return false;
					}
				}
			}
		}
		21 | 467 | 88 => {
			// `Chest.CanDestroyChest` is true for the generated, empty chests
			// present at this point.
		}
		_ => {}
	}
	true
}

/// `WorldGen.CheckTileBreakability`: 0 = breakable, 1 = fail (still breaks),
/// 2 = abort.
fn check_tile_breakability(world: &World, x: i32, y: i32) -> i32 {
	let Some(tile) = world.tiles.get(x, y) else {
		return 0;
	};
	if !(1..=world.tiles.height - 1).contains(&y) {
		return 0;
	}
	let below = world.tiles.get(x, y + 1);
	if below.is_some_and(|tile3| tile3.active && is_locked_door(world, x, y + 1)) {
		return 2;
	}
	if !solid_type(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
	{
		return 0;
	}
	if let Some(above) = world.tiles.get(x, y - 1) {
		if above.active {
			let flag = is_a_container(tile.tile_type);
			if has_reason_to_return_early(world, tile.tile_type, Some(above), x, y - 1, !flag) {
				if is_tree_trunk(above.tile_type) {
					let frame_x = world.tiles.frame_x(x, y - 1);
					let frame_y = world.tiles.frame_y(x, y - 1);
					if (frame_x == 66 && (0..=44).contains(&frame_y))
						|| (frame_x == 88 && (66..=110).contains(&frame_y))
						|| frame_y >= 198
					{
						return 0;
					}
					return 2;
				}
				if above.tile_type == 323 {
					let frame_x = world.tiles.frame_x(x, y - 1);
					if matches!(frame_x, 66 | 220) {
						return 0;
					}
					return 0;
				}
				return 2;
			}
			if above.tile_type == 80 && above.tile_type != tile.tile_type {
				let num = i32::from(world.tiles.frame_x(x, y - 1)) / 18;
				if (0..=1).contains(&num) || (4..=5).contains(&num) {
					return 2;
				}
			}
			if tile.tile_type == 10 && is_locked_door(world, x, y) {
				return 1;
			}
			if is_boulder(tile.tile_type) {
				if check_boulder_chest(world, x, y) {
					return 1;
				}
				return 0;
			}
		}
	}
	if tile.tile_type == 235 {
		let frame_x = i32::from(world.tiles.frame_x(x, y));
		let num2 = x - frame_x % 54 / 18;
		for i in 0..3 {
			if let Some(tile4) = world.tiles.get(num2 + i, y - 1) {
				if tile4.active
					&& has_reason_to_return_early(
						world,
						tile.tile_type,
						Some(tile4),
						num2 + i,
						y - 1,
						true,
					)
				{
					return 2;
				}
			}
		}
	}
	0
}

/// `WorldGen.CanPoundTile`.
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
	if is_boulder(tile.tile_type) {
		return false;
	}
	if matches!(tile.tile_type, 190 | 30) {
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

/// `WorldGen.SlopeTile`.
fn slope_tile(world: &mut World, x: i32, y: i32, slope: u8) {
	if !can_pound_tile(world, x, y) {
		return;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_slope(x, y, slope);
}

/// `WorldGen.PoundTile`.
fn pound_tile(world: &mut World, x: i32, y: i32) {
	if !can_pound_tile(world, x, y) {
		return;
	}
	let half_brick = world.tiles.half_brick(x, y);
	world.tiles.set_half_brick(x, y, !half_brick);
}

/// `Tile.SmoothSlope` with `applyToNeighbors: false`.
fn smooth_slope(world: &mut World, x: i32, y: i32) {
	if !can_pound_tile(world, x, y) || !solid_or_sloped(world, x, y) {
		return;
	}
	let flag = !tile_empty(world, x, y - 1);
	let flag2 = !solid_or_sloped(world, x, y - 1) & flag;
	let flag3 = solid_or_sloped(world, x, y + 1);
	let flag4 = solid_or_sloped(world, x - 1, y);
	let flag5 = solid_or_sloped(world, x + 1, y);
	let num = (i32::from(flag) << 3)
		| (i32::from(flag3) << 2)
		| (i32::from(flag4) << 1)
		| i32::from(flag5);
	match num {
		10 => {
			if !flag2 {
				world.tiles.set_half_brick(x, y, false);
				world.tiles.set_slope(x, y, 3);
			}
		}
		9 => {
			if !flag2 {
				world.tiles.set_half_brick(x, y, false);
				world.tiles.set_slope(x, y, 4);
			}
		}
		6 => {
			world.tiles.set_half_brick(x, y, false);
			world.tiles.set_slope(x, y, 1);
		}
		5 => {
			world.tiles.set_half_brick(x, y, false);
			world.tiles.set_slope(x, y, 2);
		}
		4 => {
			world.tiles.set_slope(x, y, 0);
			world.tiles.set_half_brick(x, y, true);
		}
		_ => {
			world.tiles.set_half_brick(x, y, false);
			world.tiles.set_slope(x, y, 0);
		}
	}
}

/// `WorldGen.KillTile_GetTileDustAmount` with `fail == false`.
fn dust_amount(tile_type: u16) -> i32 {
	match tile_type {
		654 | 630 | 631 => 0,
		231 => 6,
		481 | 482 | 483 => 3,
		541 => 1,
		549 => 2,
		125 | 138 | 172 | 287 | 300..=308 | 354 | 355 | 373 | 374 | 375 | 376 | 461 | 484
		| 499 | 564 | 565 | 593 | 594 | 617 | 664 | 665 | 699 | 709 | 711..=716 => 0,
		534 | 536 | 539 | 625 | 627 => 5,
		184 => 5,
		_ => 10,
	}
}

/// The `genRand` draws inside `WorldGen.KillTile_MakeTileDust`.
fn dust_draw(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32, tile_type: u16) {
	match tile_type {
		583..=589 => {
			rng.next_below(10);
		}
		633 => {
			rng.next_below(6);
		}
		634 => {
			rng.next_below(10);
			rng.next_below(12);
		}
		641 | 370 | 171 | 204 | 478 | 2 | 477 | 243 | 244 | 58 | 76 | 77 | 684 | 37 | 32
		| 23 | 24 | 661 | 27 | 34 | 42 | 109 | 492 => {
			rng.next_below(2);
		}
		352 | 231 | 238 => {
			rng.next_below(3);
		}
		25 | 31 | 696 => {
			if !(matches!(tile_type, 31 | 696) && world.tiles.frame_x(x, y) >= 36) {
				rng.next_below(2);
			}
		}
		26 | 695 => {
			if world.tiles.frame_x(x, y) < 54 {
				rng.next_below(2);
			}
		}
		385 => {
			rng.next_range(68, 71);
		}
		35 => {
			if world.tiles.frame_x(x, y) < 36 {
				rng.next_below(2);
			}
		}
		254 => {
			let frame_x = i32::from(world.tiles.frame_x(x, y));
			if frame_x < 72 {
			} else if frame_x < 108 {
				rng.next_below(3);
			} else if frame_x < 144 {
				rng.next_below(2);
			} else {
				rng.next_below(4);
			}
		}
		314 => {
			rng.next_range(-2, 3);
			rng.next_range(-2, 3);
			rng.next_range(0, 51);
		}
		_ => {}
	}
}

/// `WorldGen.TileFrame` for the only frame-important tile this pass needs:
/// the 2x2 antlion larva. During world generation other tiles only reset
/// their slope when inactive.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	if x <= 5 || y <= 5 || x >= width - 5 || y >= height - 5 {
		return;
	}
	let Some(tile) = world.tiles.get(x, y).copied() else {
		return;
	};
	if !tile.active {
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_slope(x, y, 0);
		return;
	}
	if tile.tile_type == 485 {
		check_super_485(world, rng, x, y);
	}
}

/// `WorldGen.CheckSuper` for tile 485, whose `TileObjectData` is the 2x2
/// style.
fn check_super_485(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let Some(tile) = world.tiles.get(x, y).copied() else {
		return;
	};
	if !tile.active || tile.tile_type != 485 {
		return;
	}
	let width = 2;
	let height = 2;
	let frame_x = i32::from(world.tiles.frame_x(x, y));
	let frame_y = i32::from(world.tiles.frame_y(x, y));
	let num2 = x - frame_x / 18 % width;
	let num3 = y - frame_y / 18 % height;
	let num4 = frame_x / 36;
	let mut flag5 = false;
	for i in 0..width {
		for j in 0..height {
			let Some(t) = world.tiles.get(num2 + i, num3 + j) else {
				flag5 = true;
				continue;
			};
			if !t.active
				|| t.tile_type != 485
				|| world.tiles.frame_x(num2 + i, num3 + j) != (num4 * 36 + i * 18) as i16
				|| world.tiles.frame_y(num2 + i, num3 + j) != (j * 18) as i16
			{
				flag5 = true;
			}
		}
	}
	let mut flag10 = true;
	for i in 0..width {
		if !solid_tile(world, num2 + i, num3 + height) {
			flag10 = false;
		}
	}
	if !flag10 {
		flag5 = true;
	}
	if !flag5 {
		return;
	}
	for i in 0..width {
		for j in 0..height {
			let Some(t) = world.tiles.get(num2 + i, num3 + j) else {
				continue;
			};
			if t.active && t.tile_type == 485 {
				kill_tile(world, rng, num2 + i, num3 + j);
			}
		}
	}
}

fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	for dx in -1..=1 {
		for dy in -1..=1 {
			tile_frame(world, rng, x + dx, y + dy);
		}
	}
}

/// `WorldGen.KillTile` during world generation.
fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	if !tile.active {
		return;
	}
	if check_tile_breakability(world, x, y) == 2 {
		return;
	}
	// `KillTile_GetTileDustAmount` + `KillTile_MakeTileDust` draws.
	let amount = dust_amount(tile.tile_type);
	for _ in 0..amount {
		dust_draw(world, rng, x, y, tile.tile_type);
	}
	if (481..=483).contains(&tile.tile_type) {
		for m in 0..8 {
			let num16 = if m == 2 { 3 } else { 6 };
			let (nx, ny) = match m {
				0 => (x - 1, y),
				1 => (x + 1, y),
				2 => (x, y - 1),
				3 => (x, y + 1),
				4 => (x - 1, y - 1),
				5 => (x + 1, y - 1),
				6 => (x - 1, y + 1),
				_ => (x + 1, y + 1),
			};
			if world.tiles.get(nx, ny).is_some_and(|tile3| tile3.active) {
				let neighbour_type = world.tiles.get(nx, ny).expect("inside").tile_type;
				if rng.next_below(num16) == 0 && (481..=483).contains(&neighbour_type) {
					if let Some(tile) = world.tiles.get_mut(x, y) {
						tile.active = false;
					}
					kill_tile(world, rng, nx, ny);
				}
			}
		}
	}
	let underworld_layer = world.tiles.height - 200;
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		if tile.tile_type == 58 && y > underworld_layer {
			tile.liquid = 128;
			tile.liquid_type = 1;
		}
		tile.tile_type = 0;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_in_active(x, y, false);
	square_tile_frame(world, rng, x, y);
}

/// `WorldGen.PlaceTile` for an inactive target.
///
/// The target is always empty, so the placement checks reduce to the early
/// grass/door rejections and the generic placement. Paint branches are off for
/// a normal seed.
fn place_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if tile_type as usize >= TILE_COUNT {
		return;
	}
	// Placing these requires the existing tile to already be the right type.
	// The target is inactive here, so every one of them rejects the placement.
	if matches!(
		tile_type,
		23 | 199 | 2 | 109 | 60 | 661 | 662 | 70 | 633
	) {
		return;
	}
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = tile_type;
	}
}

/// The `GenPassNameID.SmoothWorld` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	for i in 20..max_x - 20 {
		for j in 20..max_y - 20 {
			let tile = *world.tiles.get(i, j).expect("SmoothWorld scan is inside");
			let above = *world.tiles.get(i, j - 1).expect("SmoothWorld scan is inside");
			if (!tile.active || !prevents_slopes(tile.tile_type))
				&& (!above.active || !prevents_slopes(above.tile_type))
			{
				if !above.active
					&& (!world.tiles.get(i - 1, j).expect("inside").active
						|| world.tiles.get(i - 1, j).expect("inside").tile_type != 136)
					&& (!world.tiles.get(i + 1, j).expect("inside").active
						|| world.tiles.get(i + 1, j).expect("inside").tile_type != 136)
				{
					if solid_tile(world, i, j) && can_be_cleared(tile.tile_type) {
						if (!world.tiles.get(i - 1, j).expect("inside").active
							|| block_type(world, i - 1, j) == 0)
							&& (!world.tiles.get(i + 1, j).expect("inside").active
								|| block_type(world, i + 1, j) == 0)
						{
							if solid_tile(world, i, j + 1) {
								if !solid_tile(world, i - 1, j)
									&& !world.tiles.half_brick(i - 1, j + 1)
									&& solid_tile(world, i - 1, j + 1)
									&& solid_tile(world, i + 1, j)
									&& !world.tiles.get(i + 1, j - 1).expect("inside").active
								{
									if rng.next_below(2) == 0 {
										slope_tile(world, i, j, 2);
									} else {
										pound_tile(world, i, j);
									}
								} else if !solid_tile(world, i + 1, j)
									&& !world.tiles.half_brick(i + 1, j + 1)
									&& solid_tile(world, i + 1, j + 1)
									&& solid_tile(world, i - 1, j)
									&& !world.tiles.get(i - 1, j - 1).expect("inside").active
								{
									if rng.next_below(2) == 0 {
										slope_tile(world, i, j, 1);
									} else {
										pound_tile(world, i, j);
									}
								} else if solid_tile(world, i + 1, j + 1)
									&& solid_tile(world, i - 1, j + 1)
									&& !world.tiles.get(i + 1, j).expect("inside").active
									&& !world.tiles.get(i - 1, j).expect("inside").active
								{
									pound_tile(world, i, j);
								}
								if solid_tile(world, i, j) {
									if solid_tile(world, i - 1, j)
										&& solid_tile(world, i + 1, j + 2)
										&& !world.tiles.get(i + 1, j).expect("inside").active
										&& !world.tiles.get(i + 1, j + 1).expect("inside").active
										&& !world.tiles.get(i - 1, j - 1).expect("inside").active
									{
										kill_tile(world, rng, i, j);
									} else if solid_tile(world, i + 1, j)
										&& solid_tile(world, i - 1, j + 2)
										&& !world.tiles.get(i - 1, j).expect("inside").active
										&& !world.tiles.get(i - 1, j + 1).expect("inside").active
										&& !world.tiles.get(i + 1, j - 1).expect("inside").active
									{
										kill_tile(world, rng, i, j);
									} else if !world.tiles.get(i - 1, j + 1).expect("inside").active
										&& !world.tiles.get(i - 1, j).expect("inside").active
										&& solid_tile(world, i + 1, j)
										&& solid_tile(world, i, j + 2)
									{
										if rng.next_below(5) == 0 {
											kill_tile(world, rng, i, j);
										} else if rng.next_below(5) == 0 {
											pound_tile(world, i, j);
										} else {
											slope_tile(world, i, j, 2);
										}
									} else if !world.tiles.get(i + 1, j + 1).expect("inside").active
										&& !world.tiles.get(i + 1, j).expect("inside").active
										&& solid_tile(world, i - 1, j)
										&& solid_tile(world, i, j + 2)
									{
										if rng.next_below(5) == 0 {
											kill_tile(world, rng, i, j);
										} else if rng.next_below(5) == 0 {
											pound_tile(world, i, j);
										} else {
											slope_tile(world, i, j, 1);
										}
									}
								}
							}
							if solid_tile(world, i, j)
								&& !world.tiles.get(i - 1, j).expect("inside").active
								&& !world.tiles.get(i + 1, j).expect("inside").active
							{
								kill_tile(world, rng, i, j);
							}
						}
					} else if !tile.active
						&& solid_tile(world, i, j + 1)
						&& world.tiles.get(i, j + 1).expect("inside").tile_type != 151
						&& world.tiles.get(i, j + 1).expect("inside").tile_type != 274
					{
						if world.tiles.get(i + 1, j).expect("inside").tile_type != 190
							&& world.tiles.get(i + 1, j).expect("inside").tile_type != 48
							&& world.tiles.get(i + 1, j).expect("inside").tile_type != 232
							&& solid_tile(world, i - 1, j + 1)
							&& solid_tile(world, i + 1, j)
							&& !world.tiles.get(i - 1, j).expect("inside").active
							&& !world.tiles.get(i + 1, j - 1).expect("inside").active
						{
							let place = if world.tiles.get(i + 1, j).expect("inside").tile_type == 495 {
								world.tiles.get(i + 1, j).expect("inside").tile_type
							} else {
								world.tiles.get(i, j + 1).expect("inside").tile_type
							};
							place_tile(world, i, j, place);
							if rng.next_below(2) == 0 {
								slope_tile(world, i, j, 2);
							} else {
								pound_tile(world, i, j);
							}
						}
						if world.tiles.get(i - 1, j).expect("inside").tile_type != 190
							&& world.tiles.get(i - 1, j).expect("inside").tile_type != 48
							&& world.tiles.get(i - 1, j).expect("inside").tile_type != 232
							&& solid_tile(world, i + 1, j + 1)
							&& solid_tile(world, i - 1, j)
							&& !world.tiles.get(i + 1, j).expect("inside").active
							&& !world.tiles.get(i - 1, j - 1).expect("inside").active
						{
							let place = if world.tiles.get(i - 1, j).expect("inside").tile_type == 495 {
								world.tiles.get(i - 1, j).expect("inside").tile_type
							} else {
								world.tiles.get(i, j + 1).expect("inside").tile_type
							};
							place_tile(world, i, j, place);
							if rng.next_below(2) == 0 {
								slope_tile(world, i, j, 1);
							} else {
								pound_tile(world, i, j);
							}
						}
					}
				} else if !world.tiles.get(i, j + 1).expect("inside").active
					&& rng.next_below(2) == 0
					&& solid_tile(world, i, j)
					&& solid_tile(world, i, j - 1)
					&& (!world.tiles.get(i + 1, j).expect("inside").active
						|| block_type(world, i + 1, j) == 0)
					&& (!world.tiles.get(i - 1, j).expect("inside").active
						|| block_type(world, i - 1, j) == 0)
				{
					if solid_tile(world, i - 1, j)
						&& !solid_tile(world, i + 1, j)
						&& solid_tile(world, i - 1, j - 1)
					{
						slope_tile(world, i, j, 3);
					} else if solid_tile(world, i + 1, j)
						&& !solid_tile(world, i - 1, j)
						&& solid_tile(world, i + 1, j - 1)
					{
						slope_tile(world, i, j, 4);
					}
				}
			}
		}
	}

	for k in 20..max_x - 20 {
		for l in 20..max_y - 20 {
			if rng.next_below(2) == 0
				&& !world.tiles.get(k, l - 1).expect("inside").active
				&& !matches!(
					world.tiles.get(k, l).expect("inside").tile_type,
					137 | 48 | 232 | 191 | 151 | 274 | 75 | 76
				)
				&& solid_tile(world, k, l)
				&& (!world.tiles.get(k - 1, l).expect("inside").active
					|| world.tiles.get(k - 1, l).expect("inside").tile_type != 137)
				&& (world.tiles.get(k + 1, l).expect("inside").active
					|| world.tiles.get(k + 1, l).expect("inside").tile_type != 137)
			{
				if solid_tile(world, k, l + 1)
					&& solid_tile(world, k + 1, l)
					&& !world.tiles.get(k - 1, l).expect("inside").active
				{
					slope_tile(world, k, l, 2);
				}
				if solid_tile(world, k, l + 1)
					&& solid_tile(world, k - 1, l)
					&& !world.tiles.get(k + 1, l).expect("inside").active
				{
					slope_tile(world, k, l, 1);
				}
			}
			let tile = *world.tiles.get(k, l).expect("inside");
			if tile.active && conversion_sand(tile.tile_type) {
				smooth_slope(world, k, l);
			}
			if world.tiles.slope(k, l) == 1 && !solid_tile(world, k - 1, l) {
				slope_tile(world, k, l, 0);
				pound_tile(world, k, l);
			}
			if world.tiles.slope(k, l) == 2 && !solid_tile(world, k + 1, l) {
				slope_tile(world, k, l, 0);
				pound_tile(world, k, l);
			}
		}
	}
}
