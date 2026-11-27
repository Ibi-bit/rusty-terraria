//! Pass 81: `SunflowersPart2`.
//!
//! Ports the inline `GenPassNameID.SunflowersPart2` callback together with the
//! `WorldGen.PlaceTile` path for sunflower (`27`) placement, `PlaceSunflower`
//! and the frame validation `CheckSunflower` performs. Normal-seed generation
//! runs: `Skyblock.denySomeGeneration` and the remix/secret seeds are off.
//!
//! The callback clears each attempted `PlaceTile` target before `PlaceSunflower`
//! inspects it, so failed attempts still reset the target's tile type and
//! frame fields.

use super::World;
use crate::utilities::UnifiedRandom;

const SUNFLOWER: u16 = 27;
const GRASS: u16 = 2;
const JUNGLE_GRASS: u16 = 109;
const TILE_488: u16 = 488;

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

fn nactive(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && !world.tiles.in_active(x, y))
}

fn half_brick(world: &World, x: i32, y: i32) -> bool {
	world.tiles.half_brick(x, y)
}

fn slope(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.slope(x, y)
}

/// `Tile.Clear(TileDataType.Tile | TileDataType.TilePaint | TileDataType.Slope)`.
fn clear_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = 0;
		tile.active = false;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// `WorldGen.PlaceSunflower(x, y, 27)`.
fn place_sunflower(world: &mut World, x: i32, y: i32, rng: &mut UnifiedRandom) {
	if f64::from(y) > world.main_world_surface - 1.0 {
		return;
	}
	let mut flag = true;
	for i in x..x + 2 {
		for j in y - 3..y + 1 {
			if active(world, i, j) || wall(world, i, j) > 0 {
				flag = false;
			}
		}
		if !nactive(world, i, y + 1)
			|| half_brick(world, i, y + 1)
			|| slope(world, i, y + 1) != 0
			|| !matches!(tile_type(world, i, y + 1), GRASS | JUNGLE_GRASS)
		{
			flag = false;
		}
	}
	if !flag {
		return;
	}
	let num = rng.next_below(3);
	for k in 0..2 {
		for l in -3..1 {
			let draw = rng.next_below(3);
			let mut num2 = k * 18 + draw * 36;
			if l <= -2 {
				num2 = k * 18 + num * 36;
			}
			let num3 = (l + 3) * 18;
			if let Some(tile) = world.tiles.get_mut(x + k, y + l) {
				tile.active = true;
				tile.tile_type = SUNFLOWER;
			}
			world.tiles.set_frame(x + k, y + l, num2 as i16, num3 as i16);
		}
	}
}

/// `WorldGen.PlaceTile(i, j, 27, mute: true)`.
fn place_tile(world: &mut World, i: i32, j: i32, rng: &mut UnifiedRandom) -> bool {
	if !world.tiles.in_world(i, j, 0) {
		return false;
	}
	if active(world, i, j) && tile_type(world, i, j) == TILE_488 {
		return false;
	}
	if liquid(world, i, j) > 0 {
		return false;
	}
	if !active(world, i, j) {
		clear_tile(world, i, j);
	}
	place_sunflower(world, i, j, rng);
	active(world, i, j)
}

/// `GenPassNameID.SunflowersPart2`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_tiles_x = world.tiles.width;
	let count = f64::from(max_tiles_x) * 0.002;
	let mut i = 0;
	while f64::from(i) < count {
		let num4 = rng.next_below(max_tiles_x);
		let mut num2 = num4 - rng.next_below(10) - 7;
		let mut num3 = num4 + rng.next_below(10) + 7;
		if num2 < 0 {
			num2 = 0;
		}
		if num3 > max_tiles_x - 1 {
			num3 = max_tiles_x - 1;
		}
		let num5 = 1;
		let num6 = world.main_world_surface as i32 - 1;
		for j in num2..num3 {
			for k in num5..num6 {
				if tile_type(world, j, k) == GRASS
					&& active(world, j, k)
					&& !active(world, j, k - 1)
				{
					place_tile(world, j, k - 1, rng);
				}
				if active(world, j, k) {
					break;
				}
			}
		}
		i += 1;
	}
}
