//! `SurfaceOreAndStone` generation pass.
//!
//! Ports the inline `GenPassNameID.SurfaceOreAndStone` callback plus
//! `WorldGen.OrePatch`, `WorldGen.StonePatch`, `WorldGen.OreHelper`,
//! `WorldGen.PlaceSmallPile` and the `PlaceTile(..., 186, ...)` path
//! (`WorldGen.Place3x2`), for the normal seed. `Skyblock.denyAllGeneration`,
//! `remixWorldGen`, `drunkWorldGen`, `tenthAnniversaryWorldGen` and the secret
//! seeds are off.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{is_solid, SOLID_TOP};

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `GenVars.maxOrePatch`.
const MAX_ORE_PATCH: i32 = 50;

/// `TileID.Sets.Conversion.Grass`.
fn is_grass(tile_type: u16) -> bool {
	matches!(tile_type, 2 | 23 | 199 | 109 | 477 | 492)
}

/// `TileID.Sets.Clouds`.
fn is_cloud(tile_type: u16) -> bool {
	matches!(tile_type, 189 | 196 | 460 | 717 | 718 | 719)
}

/// `TileID.Sets.Conversion.Sand`.
fn is_sand(tile_type: u16) -> bool {
	matches!(tile_type, 53 | 112 | 116 | 234)
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `Main.tileDungeon`.
fn tile_dungeon(tile_type: u16) -> bool {
	matches!(tile_type, 41 | 43 | 44 | 677 | 678 | 679)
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

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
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

fn set_type(world: &mut World, x: i32, y: i32, ty: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = ty;
	}
}

fn set_active_type(world: &mut World, x: i32, y: i32, ty: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = ty;
		tile.active = true;
	}
}

/// `WorldGen.OreHelper`: dirt and wood in the 3x3 become dirt.
fn ore_helper(world: &mut World, x: i32, y: i32) {
	for i in x - 1..=x + 1 {
		for j in y - 1..=y + 1 {
			if matches!(tile_type(world, i, j), 1 | 40) {
				set_type(world, i, j, 0);
			}
		}
	}
}

/// `Tile.anyLava()`.
fn any_lava(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 1)
}

/// `WorldGen.PlaceSmallPile`.
fn place_small_pile(world: &mut World, i: i32, j: i32, pile_style: i32, pile_size: i32, ty: u16) {
	let frame_y = (pile_size * 18) as i16;
	let frame_x = (pile_style * 18) as i16;
	if any_lava(world, i, j) {
		return;
	}
	if pile_size == 1 {
		let frame_x = (pile_style * 36) as i16;
		let mut flag = solid_tile2(world, i, j + 1)
			&& solid_tile2(world, i + 1, j + 1)
			&& !active(world, i, j)
			&& !active(world, i + 1, j);
		if flag
			&& ty == 185
			&& (invalid_tile_for_piles_or_speleothems(world, i, j + 1)
				|| invalid_tile_for_piles_or_speleothems(world, i + 1, j + 1))
		{
			flag = false;
		}
		if flag {
			for (x, fx) in [(i, frame_x), (i + 1, frame_x + 18)] {
				set_active_type(world, x, j, ty);
				world.tiles.set_frame(x, j, fx, frame_y);
			}
		}
	} else if solid_tile2(world, i, j + 1) && !active(world, i, j) {
		set_active_type(world, i, j, ty);
		world.tiles.set_frame(i, j, frame_x, frame_y);
	}
}

/// `WorldGen.Place3x2` for the large pile type `186`.
fn place_3x2(world: &mut World, x: i32, y: i32, ty: u16, style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	let mut flag2 = true;
	// `flag` is false for type 186, so the inner loop only visits `y - 1`.
	for i in x - 1..x + 2 {
		if active(world, i, y - 1) {
			flag2 = false;
		}
		if (ty == 186 || ty == 187) && invalid_tile_for_piles_or_speleothems(world, i, y + 1) {
			flag2 = false;
		}
		if !solid_tile2(world, i, y + 1) {
			flag2 = false;
		}
	}
	if flag2 {
		let base_x = (54 * style) as i16;
		for i in x - 1..x + 2 {
			for j in y - 1..y + 1 {
				set_active_type(world, i, j, ty);
				world
					.tiles
					.set_frame(i, j, base_x + (i - (x - 1)) as i16 * 18, (j - (y - 1)) as i16 * 18);
			}
		}
	}
}

/// The `PlaceTile(x, y, 186, mute: true, forced: false, -1, style)` path.
///
/// `isGeneratingOrLoadingWorld` is true, so `SquareTileFrame` and the
/// runtime-only branches are skipped. The target is always inactive, so
/// `Tile.Clear(Tile | TilePaint | Slope)` runs before `Place3x2`.
fn place_tile_186(world: &mut World, x: i32, y: i32, style: i32) {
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
	place_3x2(world, x, y, 186, style);
}

/// `WorldGen.OrePatch`.
fn ore_patch(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
	let mut ty = world.gen.copper;
	if rng.next_below(3) == 0 {
		ty = world.gen.iron;
	}
	let mut num = x;
	let mut num2 = y;
	while !solid_tile(world, num, num2) {
		num2 += 1;
		if f64::from(num2) > world.main_world_surface {
			return false;
		}
	}
	if !is_grass(tile_type(world, num, num2))
		|| !is_grass(tile_type(world, num - 1, num2))
		|| !is_grass(tile_type(world, num + 1, num2))
	{
		return false;
	}
	if wall(world, num, num2) > 0 {
		return false;
	}
	for i in num - 10..=num + 10 {
		for j in num2 + 7..=num2 + 30 {
			let Some(tile) = world.tiles.get(i, j) else {
				return false;
			};
			if !tile.active
				|| tile_dungeon(tile.tile_type)
				|| is_cloud(tile.tile_type)
				|| is_sand(tile.tile_type)
				|| tile.wall == 0
			{
				return false;
			}
		}
	}

	num2 += rng.next_below(2);
	set_active_type(world, num, num2, ty);
	ore_helper(world, num, num2);

	let num3 = num2;
	while num2 < num3 + rng.next_range(8, 13) {
		num += rng.next_range(-1, 2);
		num2 += rng.next_range(1, 3);
		if rng.next_below(3) == 0 {
			num2 += 1;
		}
		set_active_type(world, num, num2, ty);
		ore_helper(world, num, num2);
		if rng.next_below(4) == 0 {
			let num4 = num + rng.next_range(-2, 3);
			let num5 = num2 + rng.next_below(2);
			set_active_type(world, num4, num5, ty);
			ore_helper(world, num4, num5);
		}
	}

	let mut val_x = f64::from(num);
	let mut val_y = f64::from(num2);
	let mut val2_x = rng.next_double() * 0.6 - 0.3;
	let mut val2_y = rng.next_double() * 0.5 + 0.5;
	let mut num6 = f64::from(rng.next_range(5, 9));
	let mut num7 = rng.next_range(9, 14);
	if rng.next_below(3) == 0 {
		num6 += f64::from(rng.next_below(2));
	}
	if rng.next_below(3) == 0 {
		num7 += rng.next_below(2);
	}
	while num7 > 0 {
		num7 -= 1;
		let k_end = f64::from(num) + num6 * 4.0;
		let l_end = f64::from(num2) + num6 * 4.0;
		let mut k = num - (num6 as i32) * 4;
		while f64::from(k) <= k_end {
			let mut l = num2 - (num6 as i32) * 4;
			while f64::from(l) <= l_end {
				let num8 = num6 * (0.5 + rng.next_double() * 0.5) * 0.1;
				let mut num9 = num6 * (0.7 + rng.next_double() * 0.6) * 0.3;
				if rng.next_below(8) == 0 {
					num9 *= 2.0;
				}
				let dx = val_x - f64::from(k);
				let dy = val_y - f64::from(l);
				let length = (dx * dx + dy * dy).sqrt();
				if length < num8 {
					if let Some(tile) = world.tiles.get_mut(k, l) {
						tile.active = false;
					}
				} else if length < num9 {
					set_type(world, k, l, ty);
					if rng.next_below(4) == 0 {
						if let Some(tile) = world.tiles.get_mut(k, l) {
							tile.active = true;
						}
					}
					ore_helper(world, k, l);
				}
				l += 1;
			}
			k += 1;
		}
		val_x += val2_x;
		val_y += val2_y;
		val2_x += rng.next_double() * 0.2 - 0.1;
		val2_y += rng.next_double() * 0.2 - 0.1;
		// The decompiled `Utils.Clamp(val2.X/Y, ...)` calls discard the return
		// value, so they leave the drift unclamped.
	}
	true
}

/// `WorldGen.StonePatch`.
fn stone_patch(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
	let mut num = y;
	while !solid_tile(world, x, num) {
		num += 1;
		if f64::from(num) > world.main_world_surface {
			return false;
		}
	}
	if !is_grass(tile_type(world, x, num))
		|| !is_grass(tile_type(world, x - 1, num))
		|| !is_grass(tile_type(world, x + 1, num))
	{
		return false;
	}
	if wall(world, x, num) > 0 {
		return false;
	}
	for i in x - 10..=x + 10 {
		for j in num + 7..=num + 30 {
			let Some(tile) = world.tiles.get(i, j) else {
				return false;
			};
			if !tile.active
				|| tile_dungeon(tile.tile_type)
				|| is_cloud(tile.tile_type)
				|| is_sand(tile.tile_type)
				|| tile.wall == 0
				|| tile.tile_type == 199
				|| tile.tile_type == 23
			{
				return false;
			}
		}
	}

	let mut val_x = f64::from(x);
	let mut val_y = f64::from(num);
	let mut val2_x = rng.next_double() * 0.6 - 0.3;
	let mut val2_y = rng.next_double() * 0.5 + 0.5;
	let mut num2 = f64::from(rng.next_range(13, 18));
	let mut num3 = rng.next_range(13, 19);
	if rng.next_below(3) == 0 {
		num2 += f64::from(rng.next_below(3));
	}
	if rng.next_below(3) == 0 {
		num3 += rng.next_below(3);
	}
	while num3 > 0 {
		num3 -= 1;
		let k_end = f64::from(x) + num2 * 4.0;
		let l_end = f64::from(num) + num2 * 4.0;
		let mut k = x - (num2 as i32) * 4;
		while f64::from(k) <= k_end {
			let mut l = num - (num2 as i32) * 4;
			while f64::from(l) <= l_end {
				let mut num4 = num2 * (0.7 + rng.next_double() * 0.6) * 0.3;
				if rng.next_below(8) == 0 {
					num4 *= 2.0;
				}
				let dx = val_x - f64::from(k);
				let dy = val_y - f64::from(l);
				let length = (dx * dx + dy * dy).sqrt();
				if length < num4 * 2.0
					&& !active(world, k, l)
					&& active(world, k, l + 1)
					&& tile_type(world, k, l + 1) == 1
					&& rng.next_below(7) == 0
					&& solid_tile(world, k - 1, l + 1)
					&& solid_tile(world, k + 1, l + 1)
				{
					if rng.next_below(3) != 0 {
						place_tile_186(world, k, l, rng.next_range(7, 13));
					}
					if rng.next_below(3) != 0 {
						place_small_pile(world, k, l, rng.next_below(6), 1, 185);
					}
					place_small_pile(world, k, l, rng.next_below(6), 0, 185);
				}
				if length < num4 {
					if world
						.tiles
						.get(k, l)
						.is_some_and(|tile| world.is_solid(tile.tile_type))
					{
						set_type(world, k, l, 1);
					}
				}
				l += 1;
			}
			k += 1;
		}
		val_x += val2_x;
		val_y += val2_y;
		val2_x += rng.next_double() * 0.2 - 0.1;
		val2_y += rng.next_double() * 0.2 - 0.1;
	}
	true
}

/// The `GenPassNameID.SurfaceOreAndStone` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let beach_distance = BEACH_DISTANCE;
	let world_surface_low = world.gen.world_surface_low as i32;
	let world_surface = world.gen.world_surface as i32;

	let num = rng.next_range(max_x * 5 / 4200, max_x * 10 / 4200);
	for _ in 0..num {
		let mut num2 = max_x / 420;
		while num2 > 0 {
			num2 -= 1;
			let mut num3 = rng.next_range(beach_distance, max_x - beach_distance);
			while f64::from(num3) >= f64::from(max_x) * 0.48
				&& f64::from(num3) <= f64::from(max_x) * 0.52
			{
				num3 = rng.next_range(beach_distance, max_x - beach_distance);
			}
			let y = rng.next_range(world_surface_low, world_surface);
			let mut flag = false;
			for j in 0..world.gen.num_ore_patch {
				if (num3 - world.gen.ore_patch_x[j as usize]).abs() < 200 {
					flag = true;
				}
			}
			if !flag && ore_patch(world, rng, num3, y) {
				if world.gen.num_ore_patch < MAX_ORE_PATCH - 1 {
					let index = world.gen.num_ore_patch as usize;
					world.gen.ore_patch_x[index] = num3;
					world.gen.num_ore_patch += 1;
				}
				break;
			}
		}
	}

	let num = rng.next_range(1, max_x * 7 / 4200);
	for _ in 0..num {
		let mut num4 = max_x / 420;
		while num4 > 0 {
			num4 -= 1;
			let mut num5 = rng.next_range(beach_distance, max_x - beach_distance);
			while f64::from(num5) >= f64::from(max_x) * 0.47
				&& f64::from(num5) <= f64::from(max_x) * 0.53
			{
				num5 = rng.next_range(beach_distance, max_x - beach_distance);
			}
			let y2 = rng.next_range(world_surface_low, world_surface);
			let mut flag2 = false;
			for l in 0..world.gen.num_ore_patch {
				if (num5 - world.gen.ore_patch_x[l as usize]).abs() < 100 {
					flag2 = true;
				}
			}
			if !flag2 && stone_patch(world, rng, num5, y2) {
				break;
			}
		}
	}
}
