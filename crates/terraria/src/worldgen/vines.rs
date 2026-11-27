//! Pass 89: `Vines`.
//!
//! Ports the inline `GenPassNameID.Vines` callback and `WorldGen.GrowMoreVines`
//! for a normal seed: `Skyblock.denySomeGeneration`, `remixWorldGen` and
//! `notTheBees` are false. Also ports `TooManyJungleVinesNearby`,
//! `CountNearBlocksTypes` and the `Collision.CanHitLine` probe used by the
//! density check.
//!
//! Each of the six per-column loops places a propagated vine through the
//! preceding `num` counter, then checks the surface tile and draws from the
//! pass RNG. Paint and coating are not part of the tile model, so
//! `CopyPaintAndCoating` is a no-op.

use super::World;
use crate::placement::is_cut;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const GRASS_VINE: u16 = 52;
const DUNGEON_VINE: u16 = 382;
const JUNGLE_VINE: u16 = 62;
const MUSHROOM_VINE: u16 = 528;
const CRIMSON_VINE: u16 = 205;
const CORRUPTION_VINE: u16 = 636;
const HALLOW_VINE: u16 = 638;

/// `TileID.Sets.IsVine`.
const IS_VINE: [u16; 8] = [52, 382, 62, 115, 205, 528, 636, 638];

/// `Main.wallHouse` at this point in world generation.
fn wall_house(wall: u16) -> bool {
	matches!(
		wall,
		1 | 4
			| 5
			| 6
			| 10
			| 11
			| 12
			| 16..=27
			| 29..=39
			| 41..=47
			| 60
			| 66..=68
			| 72..=78
			| 82
			| 84
			| 85
			| 88..=93
			| 100..=169
			| 172..=177
			| 179
			| 181..=184
			| 186
			| 224..=243
			| 245..=348
			| 351..=366
	)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

/// `Tile.bottomSlope()`: slope 3 or 4.
fn bottom_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 3 | 4)
}

/// `Tile.ClearSlope()`: zero the slope and clear the half-brick bit.
fn clear_slope(world: &mut World, x: i32, y: i32) {
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

fn place_vine(world: &mut World, x: i32, y: i32, kind: u16) {
	{
		let tile = world.tiles.get_mut(x, y).expect("vine cell is inside");
		tile.active = true;
		tile.tile_type = kind;
	}
	clear_slope(world, x, y);
}

/// `WorldGen.KillTile`'s durable effect on one cell during generation.
fn kill_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		if !tile.active {
			return;
		}
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_in_active(x, y, false);
}

/// The per-tile term of `Collision.CanHitLine`: null or solid-non-top blocks.
fn tile_line_open(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	!(tile.active
		&& !world.tiles.in_active(x, y)
		&& world.is_solid(tile.tile_type)
		&& !SOLID_TOP.get(tile.tile_type as usize).copied().unwrap_or(false))
}

/// `Collision.CanHitLine` between two point-sized probes, in tile coordinates.
fn can_hit_line(world: &World, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
	let mut num = x1;
	let mut num2 = y1;
	let mut num3 = x2;
	let mut num4 = y2;
	if num <= 1 {
		num = 1;
	}
	if num >= world.tiles.width {
		num = world.tiles.width - 1;
	}
	if num3 <= 1 {
		num3 = 1;
	}
	if num3 >= world.tiles.width {
		num3 = world.tiles.width - 1;
	}
	if num2 <= 1 {
		num2 = 1;
	}
	if num2 >= world.tiles.height - 40 {
		num2 = world.tiles.height - 40;
	}
	if num4 <= 1 {
		num4 = 1;
	}
	if num4 >= world.tiles.height - 40 {
		num4 = world.tiles.height - 40;
	}

	let num5 = (num - num3).abs() as f32;
	let num6 = (num2 - num4).abs() as f32;
	if num5 == 0.0 && num6 == 0.0 {
		return true;
	}
	let mut num7 = 1.0f32;
	let mut num8 = 1.0f32;
	if num5 == 0.0 || num6 == 0.0 {
		if num5 == 0.0 {
			num7 = 0.0;
		}
		if num6 == 0.0 {
			num8 = 0.0;
		}
	} else if num5 > num6 {
		num7 = num5 / num6;
	} else {
		num8 = num6 / num5;
	}

	let mut num9 = 0.0f32;
	let mut num10 = 0.0f32;
	let mut num11 = if num2 < num4 { 2 } else { 1 };
	let mut num12 = num5 as i32;
	let mut num13 = num6 as i32;
	let num14 = (num3 - num).signum();
	let num15 = (num4 - num2).signum();
	let mut flag = false;
	let mut flag2 = false;

	loop {
		match num11 {
			2 => {
				num9 += num7;
				let num17 = num9 as i32;
				num9 -= num17 as f32;
				for _ in 0..num17 {
					if !tile_line_open(world, num, num2 - 1)
						|| !tile_line_open(world, num, num2)
						|| !tile_line_open(world, num, num2 + 1)
					{
						return false;
					}
					if num12 == 0 && num13 == 0 {
						flag = true;
						break;
					}
					num += num14;
					num12 -= 1;
					if num12 == 0 && num13 == 0 && num17 == 1 {
						flag2 = true;
					}
				}
				if num13 != 0 {
					num11 = 1;
				}
			}
			1 => {
				num10 += num8;
				let num16 = num10 as i32;
				num10 -= num16 as f32;
				for _ in 0..num16 {
					if !tile_line_open(world, num - 1, num2)
						|| !tile_line_open(world, num, num2)
						|| !tile_line_open(world, num + 1, num2)
					{
						return false;
					}
					if num12 == 0 && num13 == 0 {
						flag = true;
						break;
					}
					num2 += num15;
					num13 -= 1;
					if num12 == 0 && num13 == 0 && num16 == 1 {
						flag2 = true;
					}
				}
				if num12 != 0 {
					num11 = 2;
				}
			}
			_ => {}
		}
		if !tile_line_open(world, num, num2) {
			return false;
		}
		if flag || flag2 {
			return true;
		}
	}
}

/// `WorldGen.GrowMoreVines`.
fn grow_more_vines(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 30) {
		return false;
	}
	let num = 4;
	let num2 = 6;
	let num3 = 10;
	let mut num4 = 60;
	let mut num5 = 0;
	if tile_type(world, x, y) == MUSHROOM_VINE {
		num4 /= 5;
	}
	for i in x - num..=x + num {
		for j in y - num2..=y + num3 {
			if IS_VINE.contains(&tile_type(world, i, j)) {
				num5 += 1;
				if j > y && can_hit_line(world, x, y, i, j) {
					if tile_type(world, i, j) != MUSHROOM_VINE {
						num5 += (j - y) * 2;
					} else {
						num5 += (j - y) * 20;
					}
				}
				if num5 > num4 {
					return false;
				}
			}
		}
	}
	true
}

/// `WorldGen.TooManyJungleVinesNearby` with `maxCount = 6`.
fn too_many_jungle_vines_nearby(world: &World, i: i32, j: i32) -> bool {
	let num = (i - 9).clamp(10, world.tiles.width - 1 - 10);
	let num2 = (i + 9).clamp(10, world.tiles.width - 1 - 10);
	let num3 = (j - 5).clamp(10, world.tiles.height - 1 - 10);
	let num4 = (j + 5).clamp(10, world.tiles.height - 1 - 10);
	let mut num5 = 0;
	for k in num..=num2 {
		for l in num3..=num4 {
			if active(world, k, l) && tile_type(world, k, l) == JUNGLE_VINE {
				num5 += 1;
				if num5 > 6 {
					return true;
				}
			}
		}
	}
	false
}

/// `WorldGen.CountNearBlocksTypes(i, j, radius, cap, tiletypes)`.
fn count_near_blocks_types(world: &World, i: i32, j: i32, radius: i32, cap: i32) -> i32 {
	let num = (i - radius).clamp(0, world.tiles.width - 1);
	let num2 = (i + radius).clamp(0, world.tiles.width - 1);
	let num3 = (j - radius).clamp(0, world.tiles.height - 1);
	let num4 = (j + radius).clamp(0, world.tiles.height - 1);
	let mut num5 = 0;
	for k in num..=num2 {
		for l in num3..=num4 {
			if !active(world, k, l) {
				continue;
			}
			if tile_type(world, k, l) == 444 {
				num5 += 1;
				if cap <= 0 || num5 < cap {
					continue;
				}
				return num5;
			}
		}
	}
	num5
}

/// The `else if` jungle branch: replace a 2x3 patch below `(i, k)` with the
/// frame-important `444` tile. Returns whether the patch was placed.
fn place_jungle_shelf(world: &mut World, rng: &mut UnifiedRandom, i: i32, k: i32) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if !(i < max_x - 1
		&& k < max_y - 2
		&& active(world, i + 1, k)
		&& tile_type(world, i + 1, k) == 60
		&& !bottom_slope(world, i + 1, k)
		&& rng.next_below(40) == 0)
	{
		return false;
	}

	let mut flag = true;
	for n in i..i + 2 {
		for m in k + 1..k + 3 {
			if active(world, n, m) && (!is_cut(tile_type(world, n, m)) || tile_type(world, n, m) == 444) {
				flag = false;
				break;
			}
			if world.tiles.get(n, m).is_some_and(|tile| tile.liquid > 0)
				|| wall_house(world.tiles.get(n, m).map_or(0, |tile| tile.wall))
			{
				flag = false;
				break;
			}
		}
		if !flag {
			break;
		}
	}
	if flag && count_near_blocks_types(world, i, k, 20, 1) > 0 {
		flag = false;
	}
	if !flag {
		return false;
	}

	for n in i..i + 2 {
		for m in k + 1..k + 3 {
			kill_tile(world, n, m);
		}
	}
	for n in i..i + 2 {
		for m in k + 1..k + 3 {
			{
				let tile = world.tiles.get_mut(n, m).expect("shelf cell is inside");
				tile.active = true;
				tile.tile_type = 444;
			}
			world
				.tiles
				.set_frame(n, m, ((n - i) * 18) as i16, ((m - k - 1) * 18) as i16);
		}
	}
	true
}

/// `GenPassNameID.Vines`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface as i32;

	for i in 5..max_x - 5 {
		// Grass/dirt columns.
		let mut num = 0;
		let mut kind = GRASS_VINE;
		for j in 0..world_surface {
			if num > 0 && !active(world, i, j) {
				place_vine(world, i, j, kind);
				num -= 1;
			} else {
				num = 0;
			}
			if active(world, i, j)
				&& !bottom_slope(world, i, j)
				&& (tile_type(world, i, j) == 2
					|| (tile_type(world, i, j) == 192 && rng.next_below(4) == 0))
				&& grow_more_vines(world, i, j)
			{
				kind = GRASS_VINE;
				let wall = world.tiles.get(i, j).map_or(0, |tile| tile.wall);
				if matches!(wall, 68 | 65 | 66 | 63) {
					kind = DUNGEON_VINE;
				} else {
					let below_wall = world.tiles.get(i, j + 1).map_or(0, |tile| tile.wall);
					if matches!(below_wall, 68 | 65 | 66 | 63) {
						kind = DUNGEON_VINE;
					}
				}
				if rng.next_below(5) < 3 {
					num = rng.next_range(1, 10);
				}
			}
		}

		// Jungle columns.
		num = 0;
		for k in 5..max_y - 5 {
			if num > 0 && !active(world, i, k) {
				place_vine(world, i, k, JUNGLE_VINE);
				num -= 1;
			} else {
				num = 0;
			}
			if active(world, i, k)
				&& (tile_type(world, i, k) == 60 || tile_type(world, i, k) == 226)
				&& !bottom_slope(world, i, k)
				&& grow_more_vines(world, i, k)
			{
				if place_jungle_shelf(world, rng, i, k) {
					continue;
				}
				let mut flag = true;
				if tile_type(world, i, k) == 226 && too_many_jungle_vines_nearby(world, i, k) {
					flag = false;
				}
				if flag && rng.next_below(5) < 3 {
					num = rng.next_range(1, 10);
				}
			}
		}

		// Glowing mushroom columns.
		num = 0;
		for k in 0..max_y {
			if num > 0 && !active(world, i, k) {
				place_vine(world, i, k, MUSHROOM_VINE);
				num -= 1;
			} else {
				num = 0;
			}
			if active(world, i, k)
				&& tile_type(world, i, k) == 70
				&& rng.next_below(5) == 0
				&& !bottom_slope(world, i, k)
				&& grow_more_vines(world, i, k)
				&& rng.next_below(5) < 3
			{
				num = rng.next_range(1, 10);
			}
		}

		// Corruption columns.
		num = 0;
		for k in 0..max_y {
			if num > 0 && !active(world, i, k) {
				place_vine(world, i, k, CORRUPTION_VINE);
				num -= 1;
			} else {
				num = 0;
			}
			if active(world, i, k)
				&& !bottom_slope(world, i, k)
				&& tile_type(world, i, k) == 23
				&& grow_more_vines(world, i, k)
				&& rng.next_below(5) < 3
			{
				num = rng.next_range(1, 10);
			}
		}

		// Crimson columns.
		num = 0;
		for k in 0..max_y {
			if num > 0 && !active(world, i, k) {
				place_vine(world, i, k, CRIMSON_VINE);
				num -= 1;
			} else {
				num = 0;
			}
			if active(world, i, k)
				&& !bottom_slope(world, i, k)
				&& tile_type(world, i, k) == 199
				&& grow_more_vines(world, i, k)
				&& rng.next_below(5) < 3
			{
				num = rng.next_range(1, 10);
			}
		}

		// Hallow columns.
		num = 0;
		for k in 0..max_y {
			if num > 0 && !active(world, i, k) {
				place_vine(world, i, k, HALLOW_VINE);
				num -= 1;
			} else {
				num = 0;
			}
			if active(world, i, k)
				&& !bottom_slope(world, i, k)
				&& tile_type(world, i, k) == 633
				&& grow_more_vines(world, i, k)
				&& rng.next_below(5) < 3
			{
				num = rng.next_range(1, 10);
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn corruption_column_grows_636_vines() {
		// No recorded snapshot has the type-23 columns this loop targets.
		let mut world = World::new(100, 100, 1);
		let tile = world.tiles.get_mut(50, 50).unwrap();
		tile.active = true;
		tile.tile_type = 23;
		let mut rng = UnifiedRandom::new(1);
		apply_pass(&mut world, &mut rng);
		let grown = world.tiles.get(50, 51).unwrap();
		assert!(grown.active);
		assert_eq!(grown.tile_type, CORRUPTION_VINE);
	}
}
