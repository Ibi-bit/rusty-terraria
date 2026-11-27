//! Pass 61: `ChestsInJungleShrines`.
//!
//! Ports the inline `GenPassNameID.ChestsInJungleShrines` callback and the
//! normal-seed path of `WorldGen.AddBuriedChest` for chest style 10. The
//! chest contents themselves are not stored; only the RNG draws they consume
//! are replayed, because they shift every later chest in the pass.
//!
//! `GenVars.numJChests`/`JChestX`/`JChestY` are consumed from the world's
//! `GenVars`, written by the `JungleShrines` pass.

use super::World;
use crate::utilities::UnifiedRandom;

const CHEST: u16 = 21;
const CHEST_STYLE: i32 = 10;

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !crate::world::tile_traits::SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

fn any_shimmer(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
}

/// `WorldGen.PlaceChest` for the 2x2 chest object.
fn place_chest(world: &mut World, x: i32, y: i32) -> bool {
	let top = y - 1;
	if x < 5
		|| x + 2 > world.tiles.width - 5
		|| top < 5
		|| top + 2 > world.tiles.height - 5
	{
		return false;
	}
	if !solid_tile(world, x, y + 1) || !solid_tile(world, x + 1, y + 1) {
		return false;
	}
	for k in 0..2 {
		for l in 0..2 {
			if world
				.tiles
				.get(x + k, top + l)
				.is_some_and(|tile| tile.active)
			{
				return false;
			}
		}
	}
	for k in 0..2 {
		for l in 0..2 {
			if let Some(tile) = world.tiles.get_mut(x + k, top + l) {
				tile.active = true;
				tile.tile_type = CHEST;
			}
			world.tiles.set_frame(
				x + k,
				top + l,
				(CHEST_STYLE * 36 + k * 18) as i16,
				(l * 18) as i16,
			);
		}
	}
	true
}

/// `WorldGen.GetNextJungleChestItem`.
fn next_jungle_chest_item(rng: &mut UnifiedRandom, item_count: &mut i32) -> i32 {
	let mut result = match item_count.rem_euclid(4) {
		0 => 211,
		1 => 212,
		2 => 213,
		_ => 964,
	};
	if rng.next_below(15) == 0 {
		result = 2292;
	} else if rng.next_below(20) == 0 {
		result = 3017;
	}
	*item_count += 1;
	result
}

/// The RNG `Item.Prefix(-1)` consumes for the jungle chest main items.
///
/// `Next(4)` is always drawn first; a non-zero result rolls one prefix from the
/// item's rollable-prefix list. The list lengths are the values observed for
/// the only item types `GetNextJungleChestItem` can return.
fn apply_prefix_rng(rng: &mut UnifiedRandom, item: i32) {
	let prefix_count = match item {
		211 | 212 | 3017 => 19,
		213 => 40,
		964 => 35,
		// 2292 cannot take a prefix.
		_ => return,
	};
	if rng.next_below(4) != 0 {
		let _ = rng.next_below(prefix_count);
	}
}

/// The normal-seed `WorldGen.AddBuriedChest` with `trySlope = false`,
/// `notNearOtherChests = false` and `chestTileType = 21`.
fn add_buried_chest(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	main_item_in_chest: i32,
	genned_living_mahogany_wands: &mut bool,
) -> bool {
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;

	let mut k = j;
	while k < max_y - 10 {
		if any_shimmer(world, i, k) {
			return false;
		}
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
					&& world.tiles.get(n, num6).is_some_and(|tile| {
						tile.active
							&& (is_boulder(tile.tile_type)
								|| tile.tile_type == 26
								|| tile.tile_type == 237)
					})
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
		let num10 = main_item_in_chest;
		// `flag4` is true for chest style 10; `flag2`, `flag3`, `flag5`,
		// `flag6`, `flag8`, `flag9`, `flag11`, `flag12` and `flag13` are all
		// false for a normal-seed jungle shrine chest.
		if !place_chest(world, i - 1, num7 - 1) {
			return false;
		}

		// Every `num10 > 0` loot branch starts with the main item's prefix roll.
		apply_prefix_rng(rng, num10);

		let flag23 = f64::from(num7) < world_surface + 25.0;
		if flag23 {
			// `flag | flag6` is false for style 10.
		} else if f64::from(num7) < rock_layer {
			// Underground branch: the main item and its prefix are the only
			// draws.
		} else if num7 < max_y - 250 {
			// Cavern branch. `flag4` adds the living-mahogany pair.
			if !*genned_living_mahogany_wands || rng.next_below(5) == 0 {
				*genned_living_mahogany_wands = true;
			}
			let _ = rng.next_below(10);
			let _ = rng.next_below(10);
			// Branch-local loot rolls.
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
			// Underworld branch. `flag8` is false because `num10 > 0`.
			let _ = rng.next_below(3);
			let _ = rng.next_below(2);
			let _ = rng.next_below(2);
			let _ = rng.next_below(2);
			let _ = rng.next_below(4);
			let _ = rng.next_below(3);
			let _ = rng.next_below(3);
			let _ = rng.next_below(2);
			let _ = rng.next_below(2);
		}

		// Shared `itemIndex > 0 && chestTileType == 21` additions.
		let _ = rng.next_below(4);
		let _ = rng.next_below(50);
		let _ = rng.next_below(12);
		return true;
	}
	false
}

fn kill_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
	}
}

/// The `GenPassNameID.ChestsInJungleShrines` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_y = world.tiles.height;
	let mut item_count = 0;
	let mut genned_living_mahogany_wands = false;

	for i in 0..world.gen.num_jungle_chests {
		let index = i as usize;
		let main_item_in_chest = next_jungle_chest_item(rng, &mut item_count);
		let chest_x = world.gen.jungle_chest_x[index];
		let chest_y = world.gen.jungle_chest_y[index];
		let target_x = chest_x + rng.next_below(2);

		if !add_buried_chest(
			world,
			rng,
			target_x,
			chest_y,
			main_item_in_chest,
			&mut genned_living_mahogany_wands,
		) {
			for j in chest_x - 1..=chest_x + 1 {
				for k in chest_y..=chest_y + 2 {
					kill_tile(world, j, k);
				}
			}
			for l in chest_x - 1..=chest_x + 1 {
				for m in chest_y..=chest_y + 3 {
					if m < max_y {
						world.tiles.set_slope(l, m, 0);
						world.tiles.set_half_brick(l, m, false);
					}
				}
			}
			add_buried_chest(
				world,
				rng,
				chest_x,
				chest_y,
				main_item_in_chest,
				&mut genned_living_mahogany_wands,
			);
		}
	}
}
