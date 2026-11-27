//! Pass 69: `FloatingIslandHouses`.
//!
//! Ports the normal-seed path of the inline `GenPassNameID.FloatingIslandHouses`
//! callback and `WorldGen.IslandHouse`, including the `PlaceTile` object paths
//! for doors (10), tables (14), chairs (15) and banners (91), and the
//! `AddBuriedChest` style-13 item fill.
//!
//! The `FloatingIslands` pass sets every island style to zero, so the fountain
//! (`islandStyle > 0`) and tree (`islandStyle == 1`) branches of `IslandHouse`
//! do not run. `remixWorldGen`, `drunkWorldGen`, `getGoodWorldGen`,
//! `tenthAnniversaryWorldGen`, `SecretSeed` and `Skyblock` are off.

use super::World;
use crate::placement;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{self, SOLID_TOP};

const DIRT: u16 = 0;
const CLOUD: u16 = 202;
const CLOUD_WALL: u16 = 82;
const WINDOW_WALL: u16 = 21;
const DOOR: u16 = 10;
const TABLE: u16 = 14;
const CHAIR: u16 = 15;
const BANNER: u16 = 91;

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type_at(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn set_active(world: &mut World, x: i32, y: i32, value: bool) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = value;
	}
}

fn set_wall(world: &mut World, x: i32, y: i32, value: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.wall = value;
	}
}

/// `Tile.Clear(Tile | TilePaint | Slope)`.
fn clear_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = DIRT;
		tile.active = false;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& tile_traits::is_solid(tile.tile_type)
		&& !SOLID_TOP.get(tile.tile_type as usize).copied().unwrap_or(false)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	let platform = tile.tile_type == 19;
	let slope = world.tiles.slope(x, y);
	tile.active
		&& tile_traits::is_solid(tile.tile_type)
		&& ((platform && (world.tiles.half_brick(x, y) || matches!(slope, 1 | 2)))
			|| slope == 0)
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `WorldGen.PlaceDoor`.
fn place_door(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, style: i32) -> bool {
	let num = style / 36;
	let num2 = style % 36;
	let num3 = 54 * num;
	let num4 = 54 * num2;
	if !(world.tiles.get(i, j - 2).is_some_and(|tile| tile.active)
		&& !world.tiles.in_active(i, j - 2)
		&& tile_traits::is_solid(tile_type_at(world, i, j - 2))
		&& solid_tile(world, i, j + 2))
	{
		return false;
	}
	for (offset, frame_y) in [(-1, num4), (0, num4 + 18), (1, num4 + 36)] {
		let frame_x = num3 + rng.next_below(3) * 18;
		if let Some(tile) = world.tiles.get_mut(i, j + offset) {
			tile.active = true;
			tile.tile_type = DOOR;
		}
		world
			.tiles
			.set_frame(i, j + offset, frame_x as i16, frame_y as i16);
	}
	true
}

/// `WorldGen.Place1x2`.
fn place_1x2(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
	let frame_x = 0i16;
	if solid_tile2(world, x, y + 1) && !active(world, x, y - 1) {
		let num = (style * 40) as i16;
		for (dy, frame_y) in [(-1, num), (0, num + 18)] {
			if let Some(tile) = world.tiles.get_mut(x, y + dy) {
				tile.active = true;
				tile.tile_type = tile_type;
			}
			world.tiles.set_frame(x, y + dy, frame_x, frame_y);
		}
	}
}

/// `WorldGen.Place3x2`.
fn place_3x2(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if x < 5 || x > max_x - 5 || y < 5 || y > max_y - 5 {
		return;
	}
	let top = y - 1;
	let mut valid = true;
	for i in x - 1..=x + 1 {
		for j in top..=y {
			if active(world, i, j) {
				valid = false;
			}
		}
		if !solid_tile2(world, i, y + 1) {
			valid = false;
		}
	}
	if !valid {
		return;
	}
	let num = (54 * style) as i16;
	for (row, frame_y) in [(top, 0i16), (y, 18i16)] {
		for (k, dx) in [-1, 0, 1].into_iter().enumerate() {
			if let Some(tile) = world.tiles.get_mut(x + dx, row) {
				tile.active = true;
				tile.tile_type = tile_type;
			}
			world
				.tiles
				.set_frame(x + dx, row, num + (k as i16) * 18, frame_y);
		}
	}
}

/// `WorldGen.PlaceBanner`.
fn place_banner(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
	let mut num = style * 18;
	let mut num2 = 0;
	let mut num3 = style;
	while num3 >= 111 {
		num3 -= 111;
		num -= 1998;
		num2 += 54;
	}
	if !(world.tiles.get(x, y - 1).is_some_and(|tile| tile.active)
		&& !world.tiles.in_active(x, y - 1)
		&& tile_traits::is_solid(tile_type_at(world, x, y - 1))
		&& !SOLID_TOP
			.get(tile_type_at(world, x, y - 1) as usize)
			.copied()
			.unwrap_or(false)
		&& !active(world, x, y)
		&& !active(world, x, y + 1)
		&& !active(world, x, y + 2))
	{
		return;
	}
	for k in 0..3 {
		if let Some(tile) = world.tiles.get_mut(x, y + k) {
			tile.active = true;
			tile.tile_type = tile_type;
		}
		world
			.tiles
			.set_frame(x, y + k, num as i16, (num2 + k * 18) as i16);
	}
}

/// The subset of `WorldGen.PlaceTile` these house objects reach. Each object
/// type is non-solid, so the `Main.tileSolid` gate always passes.
fn place_tile(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	tile_type: u16,
	style: i32,
) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}
	if !active(world, x, y) {
		clear_tile(world, x, y);
	}
	let placed = match tile_type {
		DOOR => {
			if !active(world, x, y - 1)
				&& !active(world, x, y - 2)
				&& active(world, x, y - 3)
				&& tile_traits::is_solid(tile_type_at(world, x, y - 3))
			{
				place_door(world, rng, x, y - 1, style)
			} else {
				if active(world, x, y + 1)
					|| active(world, x, y + 2)
					|| !active(world, x, y + 3)
					|| !tile_traits::is_solid(tile_type_at(world, x, y + 3))
				{
					false
				} else {
					place_door(world, rng, x, y + 1, style)
				}
			}
		}
		TABLE => {
			place_3x2(world, x, y, tile_type, style);
			true
		}
		CHAIR => {
			place_1x2(world, x, y, tile_type, style);
			true
		}
		BANNER => {
			place_banner(world, x, y, tile_type, style);
			true
		}
		_ => false,
	};
	// `SquareTileFrame` runs while `generatingWorld` is set, so it only invokes
	// the frame-important `Check*` helpers; these placements are already
	// valid, and the helpers leave their frames unchanged.
	placed && active(world, x, y)
}

/// `Chest.NearOtherChests` is not called: `notNearOtherChests` is false.
///
/// Prefix tables from `Item.Prefix(-1)`; the item fill has to roll prefixes even
/// though chest contents are not part of the tile recording.
const PREFIXES_FOR_SWORDS: [i32; 40] = [
	1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 36, 37, 38, 53, 54, 55, 39, 40, 56, 41,
	57, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 59, 60, 61, 81,
];
const PREFIXES_FOR_ACCESSORIES: [i32; 19] = [
	62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
];
const REDUCED_NATURAL_CHANCE: [i32; 18] = [
	7, 8, 9, 10, 11, 22, 23, 24, 29, 30, 31, 39, 40, 56, 41, 47, 48, 49,
];

fn prefix_array(item_type: i32) -> Option<&'static [i32]> {
	match item_type {
		65 => Some(&PREFIXES_FOR_SWORDS),
		158 | 159 | 2219 | 4978 => Some(&PREFIXES_FOR_ACCESSORIES),
		_ => None,
	}
}

/// `(damage, useAnimation, mana, knockBack)` for the prefixable items.
fn item_stats(item_type: i32) -> (i32, i32, i32, f32) {
	match item_type {
		65 => (25, 20, 0, 5.0),
		// Accessory prefixes leave every checked multiplier at 1.
		_ => (0, 0, 0, 0.0),
	}
}

/// The four multipliers `TryGetPrefixStatMultipliersForItem` checks.
fn prefix_multipliers(prefix: i32) -> (f32, f32, f32, f32) {
	match prefix {
		3 => (1.05, 1.0, 1.0, 1.0),
		4 => (1.1, 1.0, 1.0, 1.1),
		5 | 60 | 87 => (1.15, 1.0, 1.0, 1.0),
		6 | 90 => (1.1, 1.0, 1.0, 0.9),
		8 => (0.85, 1.0, 1.0, 0.85),
		10 => (0.85, 1.0, 1.0, 1.0),
		11 => (1.0, 1.1, 1.0, 0.9),
		12 => (1.05, 1.15, 1.0, 1.1),
		13 => (0.9, 1.0, 1.0, 0.8),
		14 => (1.0, 1.1, 1.0, 1.15),
		15 => (1.0, 0.85, 1.0, 0.9),
		16 => (1.1, 1.0, 1.0, 1.0),
		17 => (1.0, 0.85, 1.0, 1.0),
		18 => (1.0, 0.9, 1.0, 1.0),
		19 => (1.0, 1.0, 1.0, 1.15),
		20 => (1.1, 0.95, 1.0, 1.05),
		21 => (1.1, 1.0, 1.0, 1.15),
		22 => (0.85, 1.0, 1.0, 0.9),
		23 => (1.0, 1.15, 1.0, 1.0),
		24 => (1.0, 1.1, 1.0, 0.8),
		25 => (1.15, 1.1, 1.0, 1.0),
		26 => (1.1, 1.0, 0.85, 1.0),
		27 => (1.0, 1.0, 0.85, 1.0),
		28 => (1.15, 1.0, 0.85, 1.05),
		29 => (1.0, 1.0, 1.1, 1.0),
		30 => (0.9, 1.0, 1.2, 1.0),
		31 => (0.9, 1.0, 1.0, 0.9),
		32 => (1.1, 1.0, 1.15, 1.0),
		33 => (1.0, 0.9, 1.1, 1.1),
		34 => (1.1, 1.1, 0.9, 1.1),
		35 => (1.15, 1.0, 1.2, 1.15),
		37 => (1.1, 1.0, 1.0, 1.1),
		38 => (1.0, 1.0, 1.0, 1.15),
		39 => (0.7, 1.0, 1.0, 0.8),
		40 => (0.85, 1.0, 1.0, 1.0),
		41 => (0.9, 1.0, 1.0, 0.85),
		42 => (1.0, 0.9, 1.0, 1.0),
		43 => (1.1, 0.9, 1.0, 1.0),
		44 => (1.0, 0.9, 1.0, 1.0),
		45 => (1.0, 0.95, 1.0, 1.0),
		46 => (1.07, 0.94, 1.0, 1.0),
		47 => (1.0, 1.15, 1.0, 1.0),
		48 => (1.0, 1.2, 1.0, 1.0),
		49 => (1.0, 1.08, 1.0, 1.0),
		50 => (0.8, 1.15, 1.0, 1.0),
		51 => (1.05, 0.9, 1.0, 0.9),
		52 => (0.9, 0.9, 0.9, 1.0),
		53 => (1.1, 1.0, 1.0, 1.0),
		54 => (1.0, 1.0, 1.0, 1.15),
		55 => (1.05, 1.0, 1.0, 1.15),
		56 => (1.0, 1.0, 1.0, 0.8),
		57 => (1.18, 1.0, 1.0, 0.9),
		58 => (0.85, 0.85, 1.0, 1.0),
		59 => (1.15, 1.0, 1.0, 1.15),
		61 => (1.0, 1.0, 1.0, 1.0),
		81 | 82 => (1.15, 0.9, 1.0, 1.15),
		83 => (1.15, 0.9, 0.9, 1.15),
		84 => (1.17, 1.0, 1.0, 1.17),
		85 => (1.15, 1.0, 1.0, 1.15),
		86 => (1.1, 1.0, 1.0, 1.05),
		88 => (1.1, 1.0, 1.0, 1.0),
		89 => (0.95, 1.0, 1.0, 1.0),
		91 => (0.95, 1.0, 1.0, 1.0),
		92 => (0.7, 1.0, 1.0, 1.0),
		93 => (1.0, 1.0, 1.0, 0.75),
		94 => (0.85, 1.0, 1.0, 0.9),
		97 => (1.0, 1.0, 1.0, 1.25),
		_ => (1.0, 1.0, 1.0, 1.0),
	}
}

/// C# `Math.Round(float)` on a non-negative value: half to even.
fn round_to_even(value: f32) -> f32 {
	let floor = value.floor();
	let fraction = value - floor;
	if fraction < 0.5 {
		floor
	} else if fraction > 0.5 {
		floor + 1.0
	} else if (floor as i64) % 2 == 0 {
		floor
	} else {
		floor + 1.0
	}
}

fn prefix_is_valid(prefix: i32, item_type: i32) -> bool {
	let (dmg, spd, mcst, kb) = prefix_multipliers(prefix);
	let (damage, use_animation, mana, knock_back) = item_stats(item_type);
	if dmg != 1.0 && round_to_even(damage as f32 * dmg) == damage as f32 {
		return false;
	}
	if spd != 1.0 && round_to_even(use_animation as f32 * spd) == use_animation as f32 {
		return false;
	}
	if mcst != 1.0 && round_to_even(mana as f32 * mcst) == mana as f32 {
		return false;
	}
	if kb != 1.0 && knock_back == 0.0 {
		return false;
	}
	true
}

/// `Item.Prefix(-1)` for the item types the sky-chest fill can create.
fn roll_prefix(rng: &mut UnifiedRandom, item_type: i32) {
	let Some(prefixes) = prefix_array(item_type) else {
		return;
	};
	loop {
		let mut rolled = -1;
		if rng.next_below(4) == 0 {
			rolled = 0;
		}
		if rolled == -1 {
			rolled = prefixes[rng.next_below(prefixes.len() as i32) as usize];
		}
		if REDUCED_NATURAL_CHANCE.contains(&rolled) && rng.next_below(3) != 0 {
			rolled = 0;
		}
		if prefix_is_valid(rolled, item_type) {
			return;
		}
	}
}

/// The `AddBuriedChest` style-13 item fill for a sky island house chest.
fn fill_chest(rng: &mut UnifiedRandom, main_item: i32) {
	roll_prefix(rng, main_item);
	if rng.next_below(40) == 0 {
		roll_prefix(rng, 4978);
	}

	if rng.next_below(3) == 0 {
		rng.next_range(10, 20);
	}
	if rng.next_below(5) == 0 {
		// item 52
	}
	if rng.next_below(3) == 0 {
		rng.next_range(50, 101);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(2);
		rng.next_below(10);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(2);
		rng.next_below(25);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(3);
	}
	if rng.next_below(3) > 0 {
		rng.next_below(9);
		rng.next_range(1, 3);
	}
	if rng.next_below(3) != 0 {
		rng.next_range(2, 5);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(11);
	}
	if rng.next_below(2) == 0 {
		rng.next_range(50, 90);
	}

	// Shared `itemIndex > 0 && chestTileType == 21` block, with flag12 set.
	if rng.next_below(3) == 0 {
		// item 2197
	}
	rng.next_below(6);
	rng.next_range(50, 101);

	if rng.next_below(12) == 0 {
		// `AddVoiceChangeItemToChest`: `Item.GetRandomVoiceItem` draws Next(14);
		// the voice item is a vanity accessory, so `Prefix(-1)` consumes nothing.
		rng.next_below(14);
	}
}

/// `WorldGen.AddBuriedChest(i, j, mainItemInChest, notNearOtherChests: false,
/// chestStyle: 13, trySlope: false, 0)`.
fn add_buried_chest(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	main_item: i32,
) {
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	for k in j..max_y - 10 {
		if world
			.tiles
			.get(i, k)
			.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
		{
			return;
		}
		if active(world, i, k) && tile_type_at(world, i, k) == 231 {
			return;
		}
		for n in i - 2..=i + 2 {
			for m in k - 2..=k + 2 {
				if world.tiles.in_world(n, m, 100)
					&& active(world, n, m)
					&& (is_boulder(tile_type_at(world, n, m))
						|| tile_type_at(world, n, m) == 26
						|| tile_type_at(world, n, m) == 237)
				{
					return;
				}
			}
		}
		if !solid_tile(world, i, k) {
			continue;
		}

		let num7 = k;
		let _flag15 = f64::from(num7) >= world_surface + 25.0;
		if placement::place_chest_object(&mut world.tiles, i - 1, num7 - 1, 13) {
			fill_chest(rng, main_item);
		}
		return;
	}
}

/// `WorldGen.IslandHouse` for `islandStyle == 0`.
fn island_house(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	for k in i - 30..=i + 30 {
		for l in j - 30..=j + 30 {
			if world.tiles.in_world(k, l, 0)
				&& (wall_dungeon(wall(world, k, l))
					|| matches!(wall(world, k, l), 87 | 3 | 83))
			{
				return;
			}
		}
	}

	let mut num2 = 1;
	if rng.next_below(2) == 0 {
		num2 = -1;
	}
	let num3 = rng.next_range(7, 12);
	let num4 = rng.next_range(5, 7);
	let mut val_x = f64::from(i + (num3 + 2) * num2);
	let mut val_y = f64::from(j);
	if f64::from(j) > world.main_world_surface {
		val_y = f64::from(j - 5);
	} else {
		for m in j - 15..j + 30 {
			let Some(tile) = world.tiles.get(val_x as i32, m) else {
				continue;
			};
			if tile.wall > 0
				&& tile.active
				&& solid_tile(world, val_x as i32, m)
				&& !matches!(tile.tile_type, 192 | 191 | 384)
			{
				val_y = f64::from(m - 1);
				break;
			}
		}
	}
	val_x = f64::from(i);

	let mut num5 = (val_x - f64::from(num3) - 1.0) as i32;
	let mut num6 = (val_x + f64::from(num3) + 1.0) as i32;
	let mut num7 = (val_y - f64::from(num4) - 1.0) as i32;
	let mut num8 = (val_y + 2.0) as i32;
	if num5 < 0 {
		num5 = 0;
	}
	if num6 > world.tiles.width {
		num6 = world.tiles.width;
	}
	if num7 < 0 {
		num7 = 0;
	}
	if num8 > world.tiles.height {
		num8 = world.tiles.height;
	}

	for n in num5..=num6 {
		for num9 in num7 - 1..num8 + 1 {
			if num9 != num7 - 1 || (n != num5 && n != num6) {
				if let Some(tile) = world.tiles.get_mut(n, num9) {
					tile.active = true;
					tile.liquid = 0;
					tile.tile_type = CLOUD;
					tile.wall = 0;
				}
				world.tiles.set_half_brick(n, num9, false);
				world.tiles.set_slope(n, num9, 0);
			}
		}
	}

	num5 = (val_x - f64::from(num3)) as i32;
	num6 = (val_x + f64::from(num3)) as i32;
	num7 = (val_y - f64::from(num4)) as i32;
	num8 = (val_y + 1.0) as i32;
	if num5 < 0 {
		num5 = 0;
	}
	if num6 > world.tiles.width {
		num6 = world.tiles.width;
	}
	if num7 < 0 {
		num7 = 0;
	}
	if num8 > world.tiles.height {
		num8 = world.tiles.height;
	}

	for num10 in num5..=num6 {
		for num11 in num7..num8 {
			if (num11 != num7 || (num10 != num5 && num10 != num6))
				&& wall(world, num10, num11) == 0
			{
				set_active(world, num10, num11, false);
				set_wall(world, num10, num11, CLOUD_WALL);
			}
		}
	}

	let mut num12 = i + (num3 + 1) * num2;
	let num13 = val_y as i32;
	for num14 in num12 - 2..=num12 + 2 {
		set_active(world, num14, num13, false);
		set_active(world, num14, num13 - 1, false);
		set_active(world, num14, num13 - 2, false);
	}
	place_tile(world, rng, num12, num13, DOOR, 9);

	num12 = i + (num3 + 1) * -num2 - num2;
	for num15 in num7..=num8 + 1 {
		if let Some(tile) = world.tiles.get_mut(num12, num15) {
			tile.active = true;
			tile.liquid = 0;
			tile.tile_type = CLOUD;
			tile.wall = 0;
		}
		world.tiles.set_half_brick(num12, num15, false);
		world.tiles.set_slope(num12, num15, 0);
	}

	let mut num16 = world.gen.sky_island_house_count;
	if num16 > 3 {
		num16 = rng.next_below(4);
	}
	let main_item = match num16 {
		0 => 159,
		1 => 65,
		2 => 158,
		_ => 2219,
	};
	add_buried_chest(world, rng, i, num13 - 3, main_item);

	world.gen.sky_island_house_count += 1;

	let num20 = i - num3 / 2 + 1;
	let num21 = i + num3 / 2 - 1;
	let num22 = if num3 > 10 { 2 } else { 1 };
	let num23 = (num7 + num8) / 2 - 1;
	for num24 in num20 - num22..=num20 + num22 {
		for num25 in num23 - 1..=num23 + 1 {
			set_wall(world, num24, num25, WINDOW_WALL);
		}
	}
	for num26 in num21 - num22..=num21 + num22 {
		for num27 in num23 - 1..=num23 + 1 {
			set_wall(world, num26, num27, WINDOW_WALL);
		}
	}

	let num28 = i + (num3 / 2 + 1) * -num2;
	place_tile(world, rng, num28, num8 - 1, TABLE, 7);
	place_tile(world, rng, num28 - 2, num8 - 1, CHAIR, 10);
	place_tile(world, rng, num28 + 2, num8 - 1, CHAIR, 10);
	if world.tiles.get(num28 - 2, num8 - 1).is_some() {
		let frame = world.tiles.frame_x(num28 - 2, num8 - 1) + 18;
		world.tiles.set_frame(
			num28 - 2,
			num8 - 1,
			frame,
			world.tiles.frame_y(num28 - 2, num8 - 1),
		);
		let frame = world.tiles.frame_x(num28 - 2, num8 - 2) + 18;
		world.tiles.set_frame(
			num28 - 2,
			num8 - 2,
			frame,
			world.tiles.frame_y(num28 - 2, num8 - 2),
		);
	}

	let style = rng.next_range(7, 10);
	place_tile(world, rng, num5 + 1, num7, BANNER, style);
	let style = rng.next_range(7, 10);
	place_tile(world, rng, num6 - 1, num7, BANNER, style);
	let (i2, j2) = if num2 > 0 {
		(num5, num7 + 1)
	} else {
		(num6, num7 + 1)
	};
	let style = rng.next_range(7, 10);
	place_tile(world, rng, i2, j2, BANNER, style);
}

/// Runs `GenPassNameID.FloatingIslandHouses`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	for index in 0..world.gen.num_island_houses as usize {
		if !world.gen.sky_lake[index] {
			island_house(
				world,
				rng,
				world.gen.floating_island_house_x[index],
				world.gen.floating_island_house_y[index],
			);
		}
	}
}
