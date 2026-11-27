//! Pass 60: `SurfaceChests`.
//!
//! Ports the inline `GenPassNameID.SurfaceChests` callback and the
//! `WorldGen.AddBuriedChest` path it takes. Normal-seed generation runs with
//! `skyblockWorldGen`, `remixWorldGen`, `notTheBees`, the secret seeds and the
//! other biome flags off, so every successful chest is a type 21 chest on or
//! above the surface and uses the surface item table.
//!
//! Chest contents are not part of the tile recording, but their RNG draws are:
//! each placed chest advances `genRand`, which decides the next search point.

use super::World;
use crate::placement;
use crate::utilities::UnifiedRandom;

/// `Main.tileSolid` is irrelevant here; these are `TileID.Sets.Boulders`.
const BOULDERS: [u16; 10] = [138, 484, 664, 665, 711, 712, 713, 714, 715, 716];
const CONTAINERS: u16 = 21;
const CONTAINERS2: u16 = 467;
/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// The retry cap `num` for a normal (non-skyblock) world.
const MAX_ATTEMPTS: i32 = 2000;

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
	let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
	if f64::from(y) > ocean_level {
		return false;
	}
	x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE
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

/// `Tile.anyShimmer()`.
fn any_shimmer(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
}

/// `Chest.NearOtherChests`: the loops use exclusive upper bounds.
fn near_other_chests(world: &World, x: i32, y: i32) -> bool {
	for i in x - 25..x + 25 {
		for j in y - 8..y + 8 {
			if world.tiles.get(i, j).is_some_and(|tile| {
				tile.active && (tile.tile_type == CONTAINERS || tile.tile_type == CONTAINERS2)
			}) {
				return true;
			}
		}
	}
	false
}

/// `WorldGen.AddBuriedChest` for the surface-chest call (style `-1` or `12`,
/// `trySlope = false`, type 21).
fn add_buried_chest(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	chest_style: i32,
) -> bool {
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let num = 15; // tenthAnniversaryWorldGen is off.

	for k in j..max_y - 10 {
		if any_shimmer(world, i, k) {
			return false;
		}
		if active(world, i, k) && tile_type(world, i, k) == 231 {
			return false;
		}

		// `num5 = 2` boulder check, with `InWorld(..., 100)`.
		for n in i - 2..=i + 2 {
			for m in k - 2..=k + 2 {
				if world.tiles.in_world(n, m, 100)
					&& active(world, n, m)
					&& (BOULDERS.contains(&tile_type(world, n, m))
						|| tile_type(world, n, m) == 26
						|| tile_type(world, n, m) == 237)
				{
					return false;
				}
			}
		}

		if !placement::solid_tile(&world.tiles, i, k) {
			continue;
		}

		let num7 = k;
		let mut num9 = 0;
		let flag15 = f64::from(num7) >= world_surface + 25.0;
		if flag15 {
			num9 = 1;
		}
		if chest_style >= 0 {
			num9 = chest_style;
		}

		let mut flag = false;
		let mut flag6 = false;
		if chest_style == 0 || (chest_style == -1 && num9 == 0) {
			flag = true;
		}

		// `chestTileType == 21 && num9 == 12`.
		if num9 == 12 {
			if wall(world, i - 1, num7 - 1) != 244 {
				num9 = 0;
				flag = true;
			} else {
				flag6 = true;
			}
		}

		if !near_other_chests(world, i - 2, num7 - 2)
			&& placement::place_chest_object(&mut world.tiles, i - 1, num7 - 1, num9)
		{
			// `AddBuriedChest` always fills the chest when `PlaceChest` succeeds.
			let flag23 = f64::from(num7) < world_surface + 25.0;
			if flag23 && (flag || flag6) {
				surface_chest_items(rng);
			}
			return true;
		}
		return false;
	}
	false
}

// Prefix rolling (`Item.Prefix(-1)`) also draws from `genRand`, so the item
// fill has to run it even though item contents are not recorded.
const PREFIXES_FOR_SWORDS: [i32; 40] = [
	1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 36, 37, 38, 53, 54, 55, 39, 40, 56, 41,
	57, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 59, 60, 61, 81,
];
const PREFIXES_FOR_SPEARS: [i32; 14] = [
	36, 37, 38, 53, 54, 55, 39, 40, 56, 41, 57, 59, 60, 61,
];
const PREFIXES_FOR_GUNS_BOWS: [i32; 35] = [
	16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 58, 36, 37, 38, 53, 54, 55, 39, 40, 56, 41, 57, 42,
	44, 45, 46, 47, 48, 49, 50, 51, 59, 60, 61, 82,
];
const PREFIXES_FOR_MAGIC: [i32; 36] = [
	26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 52, 36, 37, 38, 53, 54, 55, 39, 40, 56, 41, 57, 42,
	43, 44, 45, 46, 47, 48, 49, 50, 51, 59, 60, 61, 83,
];
const PREFIXES_FOR_BOOMERANGS: [i32; 14] = [
	36, 37, 38, 53, 54, 55, 39, 40, 56, 41, 57, 59, 60, 61,
];
const PREFIXES_FOR_ACCESSORIES: [i32; 19] = [
	62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
];
const REDUCED_NATURAL_CHANCE: [i32; 18] = [
	7, 8, 9, 10, 11, 22, 23, 24, 29, 30, 31, 39, 40, 56, 41, 47, 48, 49,
];

fn prefix_array(item_type: i32) -> &'static [i32] {
	match item_type {
		280 => &PREFIXES_FOR_SPEARS,
		281 => &PREFIXES_FOR_GUNS_BOWS,
		284 => &PREFIXES_FOR_BOOMERANGS,
		946 => &PREFIXES_FOR_SWORDS,
		3069 => &PREFIXES_FOR_MAGIC,
		_ => &PREFIXES_FOR_ACCESSORIES,
	}
}

/// `(damage, useAnimation, mana, knockBack)` for the prefixable surface items.
fn item_stats(item_type: i32) -> (i32, i32, i32, f32) {
	match item_type {
		280 => (8, 31, 0, 6.5),
		281 => (9, 25, 0, 3.5),
		284 => (10, 20, 0, 5.0),
		946 => (10, 22, 0, 5.0),
		3069 => (14, 26, 2, 0.0),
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

/// `Item.Prefix(-1)` for the item types the surface table can create.
fn roll_prefix(rng: &mut UnifiedRandom, item_type: i32) {
	let prefixes = prefix_array(item_type);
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

/// The surface branch of the chest item fill, reduced to its RNG draws.
fn surface_chest_items(rng: &mut UnifiedRandom) {
	let main_type = match rng.next_below(11) {
		0 => 280,
		1 => 281,
		2 => 284,
		3 => 285,
		4 => 953,
		5 => 946,
		6 => 3068,
		7 => 3069,
		8 => 3084,
		9 => 4341,
		_ => 6165,
	};
	roll_prefix(rng, main_type);

	if rng.next_below(6) == 0 {
		rng.next_range(40, 76);
	}
	if rng.next_below(6) == 0 {
		rng.next_range(150, 301);
	}
	if rng.next_below(6) == 0 {
		if rng.next_below(5) == 0 {
			rng.next_below(2);
		}
		if rng.next_below(10) == 0 {
			rng.next_below(3);
		}
	}
	if rng.next_below(6) == 0 {
		if rng.next_below(5) == 0 {
			rng.next_below(2);
		}
		if rng.next_below(10) == 0 {
			rng.next_below(3);
		}
	}
	if rng.next_below(3) == 0 {
		rng.next_range(3, 6);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(2);
		rng.next_below(8);
	}
	if rng.next_below(2) == 0 {
		rng.next_range(50, 101);
	}
	if rng.next_below(3) != 0 {
		rng.next_below(2);
		rng.next_below(26);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(3);
	}
	if rng.next_below(3) != 0 {
		rng.next_range(3, 6);
	}
	if rng.next_below(3) > 0 {
		rng.next_below(6);
		rng.next_range(1, 3);
	}
	if rng.next_below(2) == 0 {
		rng.next_below(2);
		rng.next_below(11);
	}
	if rng.next_below(2) == 0 {
		rng.next_range(10, 30);
	}
	if rng.next_below(2) == 0 {
		rng.next_range(50, 100);
	}

	// `if (genRand.Next(12) == 0) AddVoiceChangeItemToChest`, whose
	// `Item.GetRandomVoiceItem` draws `Next(14)`. Voice items are vanity
	// accessories, so `Prefix(-1)` cannot roll and consumes nothing.
	if rng.next_below(12) == 0 {
		rng.next_below(14);
	}
}

/// The `GenPassNameID.SurfaceChests` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface as i32;
	let world_surface_low = world.gen.world_surface_low as i32;
	// `(int)((double)Main.maxTilesX * 0.005)`.
	let count = (f64::from(max_x) * 0.005) as i32;

	for _ in 0..count {
		let mut placed = false;
		let mut attempts = 0;
		while !placed {
			let mut num3 = rng.next_range(200, max_x - 200);
			let mut num4 = rng.next_range(world_surface_low, world_surface);
			while ocean_depths(world, num3, num4) {
				num3 = rng.next_range(300, max_x - 300);
				num4 = rng.next_range(world_surface_low, world_surface);
			}

			let mut flag2 = false;
			let mut flag3 = false;
			if !active(world, num3, num4) {
				if matches!(wall(world, num3, num4), 2 | 59 | 244) {
					if wall(world, num3, num4) == 244 {
						flag2 = true;
					}
					flag3 = true;
				}
			} else {
				let num5 = 50;
				let num6 = num3;
				let num7 = num4;
				let mut num8 = 1;
				for j in (num6 - num5..=num6 + num5).step_by(2) {
					for k in (num7 - num5..=num7 + num5).step_by(2) {
						if f64::from(k) < world.main_world_surface
							&& !active(world, j, k)
							&& wall(world, j, k) == 244
							&& rng.next_below(num8) == 0
						{
							flag2 = true;
							num8 += 1;
							flag3 = true;
							num3 = j;
							num4 = k;
						}
					}
				}
			}

			let style = if flag2 { 12 } else { -1 };
			if flag3 && add_buried_chest(world, rng, num3, num4, style) {
				placed = true;
			} else {
				attempts += 1;
				if attempts >= MAX_ATTEMPTS {
					placed = true;
				}
			}
		}
	}
}

