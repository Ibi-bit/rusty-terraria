//! Pass 83: `AlchemyHerbs`.
//!
//! Ports `WorldGen.PlantAlch`, `PlaceSuitableHerbHere` and `PlaceAlch`. Normal
//! generation runs the main branch only: `Skyblock.denyAllGeneration` and
//! `remixWorldGen` are off. Tiles 82-84 are the herb types counted by
//! `Main.tileAlch`.

use super::World;
use crate::utilities::UnifiedRandom;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `Main.tileAlch` covers the three herb tile types.
const HERB_TYPES: [u16; 3] = [82, 83, 84];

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

fn liquid(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.get(x, y).map_or(0, |tile| tile.liquid)
}

fn lava(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid_type == 1)
}

fn clamp(value: i32, min: i32, max: i32) -> i32 {
	if value > max {
		max
	} else if value < min {
		min
	} else {
		value
	}
}

/// `WorldGen.PlaceAlch(x, y, style)`.
fn place_alch(world: &mut World, x: i32, y: i32, style: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y).copied() else {
		return false;
	};
	let Some(tile2) = world.tiles.get(x, y + 1).copied() else {
		return false;
	};
	if tile.active || !nactive(world, x, y + 1) {
		return false;
	}
	if world.tiles.half_brick(x, y + 1) || world.tiles.slope(x, y + 1) != 0 {
		return false;
	}
	let liquid = tile.liquid;
	let lava = tile.liquid_type == 1;
	let mut flag = false;
	match style {
		0 => {
			if !matches!(tile2.tile_type, 2 | 477 | 492 | 78 | 380 | 109) {
				flag = true;
			}
			if liquid > 0 {
				flag = true;
			}
		}
		1 => {
			if !matches!(tile2.tile_type, 60 | 78 | 380) {
				flag = true;
			}
			if liquid > 0 {
				flag = true;
			}
		}
		2 => {
			if !matches!(tile2.tile_type, 0 | 59 | 78 | 380) {
				flag = true;
			}
			if liquid > 0 {
				flag = true;
			}
		}
		3 => {
			if !matches!(tile2.tile_type, 661 | 662 | 203 | 199 | 23 | 25 | 78 | 380) {
				flag = true;
			}
			if liquid > 0 {
				flag = true;
			}
		}
		4 => {
			if !matches!(tile2.tile_type, 53 | 78 | 380 | 116) {
				flag = true;
			}
			if liquid > 0 && lava {
				flag = true;
			}
		}
		5 => {
			if !matches!(tile2.tile_type, 57 | 633 | 78 | 380) {
				flag = true;
			}
			if liquid > 0 && !lava {
				flag = true;
			}
		}
		6 => {
			if !matches!(tile2.tile_type, 78 | 380 | 147 | 161 | 163 | 164 | 200) {
				flag = true;
			}
			if liquid > 0 && lava {
				flag = true;
			}
		}
		_ => {}
	}
	if flag {
		return false;
	}
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = 82;
	}
	world.tiles.set_frame(x, y, (18 * style) as i16, 0);
	true
}

/// `WorldGen.PlaceSuitableHerbHere(x, y)`.
fn place_suitable_herb_here(world: &mut World, x: i32, y: i32) {
	let support = tile_type(world, x, y);
	if matches!(support, 2 | 109) {
		place_alch(world, x, y - 1, 0);
	}
	if support == 60 {
		place_alch(world, x, y - 1, 1);
	}
	if matches!(support, 0 | 59) {
		place_alch(world, x, y - 1, 2);
	}
	if matches!(support, 23 | 661 | 25 | 203 | 199 | 662) {
		place_alch(world, x, y - 1, 3);
	}
	if matches!(support, 53 | 116) && x >= BEACH_DISTANCE && x <= world.tiles.width - BEACH_DISTANCE
	{
		place_alch(world, x, y - 1, 4);
	}
	if matches!(support, 57 | 633) {
		place_alch(world, x, y - 1, 5);
	}
	if matches!(support, 147 | 163 | 164 | 161 | 200) {
		place_alch(world, x, y - 1, 6);
	}
}

/// `WorldGen.PlantAlch()`.
fn plant_alch(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num = rng.next_range(20, max_x - 20);
	// `Main.remixWorld` is false for normal generation.
	let mut num2 = if rng.next_below(40) != 0 {
		if rng.next_below(10) != 0 {
			rng.next_range(world.main_world_surface as i32, max_y - 20)
		} else {
			rng.next_range(20, max_y - 20)
		}
	} else {
		let low = ((world.main_rock_layer + f64::from(max_y)) as i32) / 2;
		rng.next_range(low, max_y - 20)
	};
	while num2 < max_y - 20 && !active(world, num, num2) {
		num2 += 1;
	}
	if !nactive(world, num, num2)
		|| active(world, num, num2 - 1)
		|| liquid(world, num, num2 - 1) != 0
	{
		return;
	}
	let num3 = (15.0 * (f64::from(max_x) / 4200.0)) as i32;
	let num4 = 5;
	let mut num5 = 0;
	let num6 = clamp(num - num3, 4, max_x - 4);
	let num7 = clamp(num + num3, 4, max_x - 4);
	let num8 = clamp(num2 - num3, 4, max_y - 4);
	let num9 = clamp(num2 + num3, 4, max_y - 4);
	for i in num6..=num7 {
		for j in num8..=num9 {
			if HERB_TYPES.contains(&tile_type(world, i, j)) {
				num5 += 1;
			}
		}
	}
	if num5 < num4 {
		place_suitable_herb_here(world, num, num2);
	}
}

/// `GenPassNameID.AlchemyHerbs`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let count = f64::from(world.tiles.width) * 1.7;
	let mut i = 0;
	while f64::from(i) < count {
		plant_alch(world, rng);
		i += 1;
	}
}
