//! Pass 62: `UnderwaterChests` (water chests).
//!
//! Ports the normal-seed branch of the inline `GenPassNameID.UnderwaterChests`
//! callback and the `WorldGen.AddBuriedChest`/`PlaceChest` path used with
//! chest style 17. `remixWorldGen`, `drunkWorldGen`, `tenthAnniversaryWorldGen`,
//! `notTheBees`, `getGoodWorldGen`, `noTrapsWorldGen`, `Skyblock` and every
//! `SecretSeed` flag are off.
//!
//! The pass reads `GenVars.numOceanCaveTreasure`/`oceanCaveTreasure` written by
//! the earlier `OceanCaves` pass. A pass-only replay therefore has to restore
//! those values from the same world state, not from a fresh terrain world.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{self, SOLID_TOP};

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `GenVars.maxOceanCaveTreasure`.
const MAX_OCEAN_CAVE_TREASURE: usize = 2;

/// `Main.tileCut`, from `Main.Initialize`'s assignments.
const TILE_CUT: [u16; 41] = [
	654, 518, 519, 549, 529, 637, 231, 484, 711, 201, 3, 24, 28, 32, 51, 52, 61, 62, 69, 655,
	71, 73, 74, 82, 83, 84, 110, 113, 115, 184, 205, 352, 382, 528, 636, 638, 444, 485, 454,
	254, 236,
];

/// `TileID.Sets.BreakableWhenPlacing`.
const BREAKABLE_WHEN_PLACING: [u16; 11] = [324, 186, 187, 185, 165, 530, 233, 227, 485, 81, 624];

/// `TileObjectData`'s `anchorInvalidTiles` for chests.
const ANCHOR_INVALID_TILES: [u16; 11] =
	[127, 138, 664, 665, 484, 711, 712, 713, 714, 715, 716];

/// `Main.tileNoAttach`.
const NO_ATTACH: [u16; 41] = [
	3, 4, 10, 13, 14, 15, 16, 17, 18, 19, 20, 21, 27, 50, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
	96, 97, 98, 99, 101, 102, 110, 114, 134, 387, 388, 390, 427, 441, 467, 468, 469,
];

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

fn is_cut(tile_type: u16) -> bool {
	TILE_CUT.contains(&tile_type)
}

fn breakable_when_placing(tile_type: u16) -> bool {
	BREAKABLE_WHEN_PLACING.contains(&tile_type)
}

fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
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

/// `WorldGen.SolidTile`: active, solid, not solid-on-top, not half-bricked,
/// not sloped and not inactive.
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

/// `Tile.topSlope`.
fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 1 | 2)
}

/// `Tile.blockType`.
fn block_type(world: &World, x: i32, y: i32) -> u8 {
	if world.tiles.half_brick(x, y) {
		return 1;
	}
	let slope = world.tiles.slope(x, y);
	if slope > 0 {
		slope + 1
	} else {
		0
	}
}

/// `WorldGen.IsDungeon`.
fn is_dungeon(world: &World, x: i32, y: i32) -> bool {
	if f64::from(y) < world.main_world_surface || y >= world.tiles.height {
		return false;
	}
	if x < 0 || x >= world.tiles.width {
		return false;
	}
	wall_dungeon(wall(world, x, y))
}

/// `TileObjectData.isValidTileAnchor` for a chest.
fn valid_anchor(tile_type: u16) -> bool {
	!ANCHOR_INVALID_TILES.contains(&tile_type)
}

/// The bottom anchor check in `TileObject.CanPlace` for a chest: either a
/// plain solid tile, a solid-on-top tile, or a solid side slope.
fn valid_bottom_anchor(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if !tile.active || world.tiles.in_active(x, y) {
		return false;
	}
	let solid = world.is_solid(tile.tile_type);
	let solid_top = SOLID_TOP
		.get(tile.tile_type as usize)
		.copied()
		.unwrap_or(false);
	let no_attach = NO_ATTACH.contains(&tile.tile_type);
	if solid
		&& !solid_top
		&& !no_attach
		&& block_type(world, x, y) == 0
		&& valid_anchor(tile.tile_type)
	{
		return true;
	}
	if solid && solid_top && valid_anchor(tile.tile_type) {
		return true;
	}
	if solid
		&& !solid_top
		&& matches!(block_type(world, x, y), 2 | 4)
		&& valid_anchor(tile.tile_type)
	{
		return true;
	}
	false
}

/// The tile clear in `TileObject.Place` for a placement-blocking tile.
fn kill_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// `WorldGen.PlaceChest(x, y, 21, notNearOtherChests: false, style)` for the
/// 2x2 chest object. Returns whether the chest was placed.
pub(crate) fn place_chest(world: &mut World, x: i32, y: i32, style: i32) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	// `TileID.Sets.Boulders` on the two tiles below the chest.
	if is_boulder(tile_type(world, x, y + 1)) || is_boulder(tile_type(world, x + 1, y + 1)) {
		return false;
	}

	// `TileObject.CanPlace` with origin (0, 1).
	let top = y - 1;
	if x < 5 || x + 2 > max_x - 5 || top < 5 || top + 2 > max_y - 5 {
		return false;
	}
	for k in 0..2 {
		for l in 0..2 {
			let Some(tile) = world.tiles.get(x + k, top + l) else {
				return false;
			};
			if tile.liquid > 0 && tile.liquid_type == 1 {
				return false;
			}
			if tile.active
				&& (!is_cut(tile.tile_type) || tile.tile_type == 484 || tile.tile_type == 654)
				&& !breakable_when_placing(tile.tile_type)
			{
				return false;
			}
		}
	}
	for k in 0..2 {
		if !valid_bottom_anchor(world, x + k, y + 1) {
			return false;
		}
	}

	// `TileObject.Place`: clear placement blockers, then write the object.
	for k in 0..2 {
		for l in 0..2 {
			let tile_type = tile_type(world, x + k, top + l);
			if active(world, x + k, top + l)
				&& tile_type != 484
				&& (is_cut(tile_type) || breakable_when_placing(tile_type))
			{
				kill_tile(world, x + k, top + l);
			}
		}
	}
	for k in 0..2 {
		for l in 0..2 {
			if !active(world, x + k, top + l) {
				let frame_x = 36 * style + 18 * k;
				let frame_y = if l == 0 { 0 } else { 18 };
				if let Some(tile) = world.tiles.get_mut(x + k, top + l) {
					tile.active = true;
					tile.tile_type = 21;
				}
				world
					.tiles
					.set_frame(x + k, top + l, frame_x as i16, frame_y);
			}
		}
	}
	true
}

/// `WorldGen.AddBuriedChest(i, j, ..., chestStyle: 17, trySlope: true)`.
fn add_buried_chest(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	main_item_in_chest: i32,
	generated_shadow_key: &mut bool,
	generated_ram_rune: &mut bool,
) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;
	let mut k = j;
	while k < max_y - 10 {
		if world
			.tiles
			.get(i, k)
			.is_some_and(|tile| tile.active && tile.tile_type == 231)
		{
			return false;
		}
		let mut num2 = -1i32;
		let mut num3 = -1i32;
		if active(world, i, k)
			&& world.is_solid(tile_type(world, i, k))
			&& !SOLID_TOP
				.get(tile_type(world, i, k) as usize)
				.copied()
				.unwrap_or(false)
		{
			// Chest style 17 rejects a placement within 30 tiles of any chest.
			for l in i - 30..=i + 30 {
				for m in k - 30..=k + 30 {
					if !world.tiles.in_world(l, m, 5) {
						return false;
					}
					if active(world, l, m) && matches!(tile_type(world, l, m), 21 | 467) {
						return false;
					}
				}
			}
			if top_slope(world, i - 1, k) {
				num2 = i32::from(world.tiles.slope(i - 1, k));
				world.tiles.set_slope(i - 1, k, 0);
			}
			if top_slope(world, i, k) {
				num3 = i32::from(world.tiles.slope(i, k));
				world.tiles.set_slope(i, k, 0);
			}
		}

		for n in i - 2..=i + 2 {
			for num6 in k - 2..=k + 2 {
				if world.tiles.in_world(n, num6, 100)
					&& active(world, n, num6)
					&& (is_boulder(tile_type(world, n, num6))
						|| tile_type(world, n, num6) == 26
						|| tile_type(world, n, num6) == 237)
				{
					return false;
				}
			}
		}
		if !solid_tile(world, i, k) {
			k += 1;
			continue;
		}

		let num7 = k;
		let num9 = 17;
		let num10 = main_item_in_chest;
		let flag9 = num9 != 0 && is_dungeon(world, i, k);
		let flag5 = true;

		let placed = place_chest(world, i - 1, num7 - 1, num9);
		if placed {
			fill_chest(
				rng,
				num7,
				num10,
				flag5,
				flag9,
				world_surface,
				rock_layer,
				max_y,
				generated_shadow_key,
				generated_ram_rune,
			);
			return true;
		}

		if num2 > -1 {
			world.tiles.set_slope(i - 1, k, num2 as u8);
		}
		if num3 > -1 {
			world.tiles.set_slope(i, k, num3 as u8);
		}
		return false;
	}
	false
}

/// The item-population half of `AddBuriedChest`, which shares `genRand` with
/// the placement loop. Only the RNG calls matter for the tile replay.
#[allow(clippy::too_many_arguments)]
fn fill_chest(
	rng: &mut UnifiedRandom,
	num7: i32,
	num10: i32,
	flag5: bool,
	flag9: bool,
	world_surface: f64,
	rock_layer: f64,
	max_y: i32,
	generated_shadow_key: &mut bool,
	generated_ram_rune: &mut bool,
) {
	// `flag23 && (flag | flag6)` is false for style 17.
	if f64::from(num7) < rock_layer {
		// Rock-layer branch.
		let _ = num10;
		prefix_draws(rng, num10);
		if flag5 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(2);
		}
		if flag9 {
			dungeon_loot(rng, generated_shadow_key, generated_ram_rune);
		}
		if rng.next_below(3) == 0 {
			let _ = rng.next_range(10, 20);
		}
		let _ = rng.next_below(5);
		if rng.next_below(3) == 0 {
			let _ = rng.next_range(50, 101);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(10);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(25);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(3);
		}
		if rng.next_below(3) > 0 {
			let _ = rng.next_below(9);
			let _ = rng.next_range(1, 3);
		}
		if rng.next_below(3) != 0 {
			let _ = rng.next_range(2, 5);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(11);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_range(50, 90);
		}
	} else if num7 < max_y - 250 {
		// Underground branch.
		let _ = num10;
		prefix_draws(rng, num10);
		if flag5 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(2);
		}
		if flag9 {
			dungeon_loot(rng, generated_shadow_key, generated_ram_rune);
		}
		let _ = rng.next_below(5);
		let _ = rng.next_below(3);
		if rng.next_below(4) == 0 {
			let _ = rng.next_below(26);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(8);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_below(26);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(3);
		}
		if rng.next_below(3) > 0 {
			let _ = rng.next_below(6);
			let _ = rng.next_range(1, 3);
		}
		if rng.next_below(3) > 1 {
			let _ = rng.next_below(6);
			let _ = rng.next_range(1, 3);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_range(2, 5);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_below(2);
			let _ = rng.next_range(15, 31);
		}
		if rng.next_below(2) == 0 {
			let _ = rng.next_range(1, 3);
		}
	} else {
		// Hell branch: num10 > 0 adds only the main item.
		prefix_draws(rng, num10);
	}
	let _ = world_surface;
	if flag9 {
		let _ = rng.next_below(8);
	}
	if rng.next_below(12) == 0 {
		let _ = voice_item(rng.next_below(14));
	}
}

/// `PrefixLegacy.Prefixes.PrefixesForSwords`.
const PREFIXES_FOR_SWORDS: [i32; 40] = [
	1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 36, 37, 38, 53, 54, 55, 39, 40, 56,
	41, 57, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 59, 60, 61, 81,
];

/// `PrefixLegacy.Prefixes.PrefixesForSpears`.
const PREFIXES_FOR_SPEARS: [i32; 14] =
	[36, 37, 38, 53, 54, 55, 39, 40, 56, 41, 57, 59, 60, 61];

/// `PrefixLegacy.Prefixes.PrefixesForAccessories`.
const PREFIXES_FOR_ACCESSORIES: [i32; 19] =
	[62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80];

/// `PrefixID.Sets.ReducedNaturalChance`.
const REDUCED_NATURAL_CHANCE: [i32; 18] =
	[7, 8, 9, 10, 11, 22, 23, 24, 29, 30, 31, 39, 40, 56, 41, 47, 48, 49];

/// Consumes the draws made by `Item.Prefix(-1)` for the item types this pass
/// places.
fn prefix_draws(rng: &mut UnifiedRandom, item_type: i32) {
	let prefixes: &[i32] = match item_type {
		186 => &PREFIXES_FOR_SWORDS,
		277 => &PREFIXES_FOR_SPEARS,
		863 | 187 | 4404 => &PREFIXES_FOR_ACCESSORIES,
		_ => return,
	};
	if rng.next_below(4) == 0 {
		return;
	}
	let rolled = prefixes[rng.next_below(prefixes.len() as i32) as usize];
	if REDUCED_NATURAL_CHANCE.contains(&rolled) {
		let _ = rng.next_below(3);
	}
}

/// `Item.GetRandomVoiceItem`.
fn voice_item(roll: i32) -> i32 {
	match roll {
		1 => 5500,
		2 => 5501,
		3 => 5502,
		4 => 5503,
		5 => 5504,
		6 => 5505,
		7 => 5506,
		8 => 5507,
		9 => 5508,
		10 => 5509,
		11 => 5484,
		12 => 5485,
		13 => 5534,
		_ => 5499,
	}
}

/// The dungeon-item block shared by the middle branches.
fn dungeon_loot(
	rng: &mut UnifiedRandom,
	generated_shadow_key: &mut bool,
	generated_ram_rune: &mut bool,
) {
	if !*generated_shadow_key || rng.next_below(3) == 0 {
		*generated_shadow_key = true;
	}
	if !*generated_ram_rune || rng.next_below(8) == 0 {
		*generated_ram_rune = true;
	}
	let _ = rng.next_below(4);
}

/// The `GenPassNameID.UnderwaterChests` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let surface = world.main_world_surface;
	let mut generated_shadow_key = false;
	let mut generated_ram_rune = false;

	// Ocean-cave treasure chests.
	for i in 0..world.gen.num_ocean_cave_treasure {
		let list = [863i32, 186, 277, 187, 4404];
		let main_item_in_chest = list[rng.next_below(5) as usize];
		let mut flag = false;
		let mut num = 2.0f64;
		while !flag && num < 50.0 {
			num += 0.1;
			let (x, y) = world.gen.ocean_cave_treasure[i];
			let num2 = rng.next_range(x - (num as i32), x + (num as i32) + 1);
			let num3 = rng.next_range(y - (num as i32) / 2, y + (num as i32) / 2 + 1);
			let num2 = if num2 >= max_x {
				(num2 as f64 + num / 2.0) as i32
			} else {
				(num2 as f64 - num / 2.0) as i32
			};
			if world.tiles.in_world(num2, num3, 0)
				&& world
					.tiles
					.get(num2, num3)
					.is_some_and(|tile| tile.liquid > 250 && tile.liquid_type == 0)
			{
				flag = add_buried_chest(
					world,
					rng,
					num2,
					num3,
					main_item_in_chest,
					&mut generated_shadow_key,
					&mut generated_ram_rune,
				);
			}
		}
	}

	let num5 = f64::from(max_x) / 4200.0;
	let count = (9.0 * num5) as i32;
	let mut num4 = 0;
	for j in 0..count {
		let _ = f64::from(j) / (9.0 * num5);
		let mut num6;
		num4 += 1;
		if rng.next_below(10) == 0 {
			num6 = 863;
		} else {
			match num4 {
				1 => num6 = 186,
				2 => num6 = 4404,
				3 => num6 = 277,
				_ => {
					num6 = 187;
					num4 = 0;
				}
			}
		}

		// First random loop: anywhere under the underworld layer.
		let mut flag2 = false;
		let mut num7 = 0;
		while !flag2 {
			let mut num8 = rng.next_range(50, max_x - 50);
			let mut num9 = rng.next_range(1, max_y - 200);
			while !liquid_ok(world, num8, num9, false) {
				num8 = rng.next_range(50, max_x - 50);
				num9 = rng.next_range(50, max_y - 200);
			}
			let try_slope = num8 < BEACH_DISTANCE || num8 > max_x - BEACH_DISTANCE;
			flag2 = add_buried_chest_water(
				world,
				rng,
				num8,
				num9,
				num6,
				try_slope,
				&mut generated_shadow_key,
				&mut generated_ram_rune,
			);
			num7 += 1;
			if num7 > 10000 {
				break;
			}
		}

		// Second random loop: below the surface.
		flag2 = false;
		num7 = 0;
		while !flag2 {
			let mut num10 = rng.next_range(50, max_x - 50);
			let mut num11 = rng.next_range(surface as i32, max_y - 200);
			while !liquid_ok(world, num10, num11, false) {
				num10 = rng.next_range(50, max_x - 50);
				num11 = rng.next_range(surface as i32, max_y - 200);
			}
			let try_slope = num10 < BEACH_DISTANCE || num10 > max_x - BEACH_DISTANCE;
			flag2 = add_buried_chest_water(
				world,
				rng,
				num10,
				num11,
				num6,
				try_slope,
				&mut generated_shadow_key,
				&mut generated_ram_rune,
			);
			num7 += 1;
			if num7 > 10000 {
				break;
			}
		}
	}
}

fn liquid_ok(world: &World, x: i32, y: i32, remix: bool) -> bool {
	let _ = remix;
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid >= 250 && tile.liquid_type == 0)
}

/// `AddBuriedChest` with `trySlope` either true or false; the style-17 chest
/// scan only runs when `trySlope` is true.
#[allow(clippy::too_many_arguments)]
fn add_buried_chest_water(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	main_item_in_chest: i32,
	try_slope: bool,
	generated_shadow_key: &mut bool,
	generated_ram_rune: &mut bool,
) -> bool {
	if try_slope {
		return add_buried_chest(
			world,
			rng,
			i,
			j,
			main_item_in_chest,
			generated_shadow_key,
			generated_ram_rune,
		);
	}
	add_buried_chest_no_slope(
		world,
		rng,
		i,
		j,
		main_item_in_chest,
		generated_shadow_key,
		generated_ram_rune,
	)
}

/// The `trySlope: false` path: no style-17 chest scan or slope clearing.
#[allow(clippy::too_many_arguments)]
fn add_buried_chest_no_slope(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	main_item_in_chest: i32,
	generated_shadow_key: &mut bool,
	generated_ram_rune: &mut bool,
) -> bool {
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;
	let mut k = j;
	while k < max_y - 10 {
		if world
			.tiles
			.get(i, k)
			.is_some_and(|tile| tile.active && tile.tile_type == 231)
		{
			return false;
		}
		for n in i - 2..=i + 2 {
			for num6 in k - 2..=k + 2 {
				if world.tiles.in_world(n, num6, 100)
					&& active(world, n, num6)
					&& (is_boulder(tile_type(world, n, num6))
						|| tile_type(world, n, num6) == 26
						|| tile_type(world, n, num6) == 237)
				{
					return false;
				}
			}
		}
		if !solid_tile(world, i, k) {
			k += 1;
			continue;
		}
		let num7 = k;
		let num9 = 17;
		let num10 = main_item_in_chest;
		let flag9 = num9 != 0 && is_dungeon(world, i, k);
		let placed = place_chest(world, i - 1, num7 - 1, num9);
		if placed {
			fill_chest(
				rng,
				num7,
				num10,
				true,
				flag9,
				world_surface,
				rock_layer,
				max_y,
				generated_shadow_key,
				generated_ram_rune,
			);
			return true;
		}
		return false;
	}
	false
}

// Keep the imported trait module referenced even if the anchor list changes.
const _: fn(u16) -> bool = tile_traits::is_solid;
