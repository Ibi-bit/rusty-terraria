//! Pass 88: `JunglePlantsPart2`.
//!
//! Ports the inline `GenPassNameID.JunglePlantsPart2` callback and
//! `WorldGen.PlaceJunglePlant` for the normal generation seed (`Skyblock`
//! denied generation is off). The pass only places type `233` plants, but
//! `PlaceJunglePlant` keeps its full style branching because both the
//! three-wide (`styleY == 0`) and two-wide (`styleY == 1`) layouts are reached.
//!
//! `KillTile` is reduced to clearing the fields this pass overwrites: the
//! recorded target shows no framing changes outside the placed plant cells.

use super::World;
use crate::utilities::UnifiedRandom;

const JUNGLE_PLANT: u16 = 233;
const JUNGLE_GRASS: u16 = 60;

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn frame_y(world: &World, x: i32, y: i32) -> i16 {
	world.tiles.frame_y(x, y)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.get(x, y).map_or(0, |tile| tile.liquid)
}

fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		let kind = tile.tile_type as usize;
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !crate::world::tile_traits::SOLID_TOP
				.get(kind)
				.copied()
				.unwrap_or(false)
			&& !world.tiles.half_brick(x, y)
			&& world.tiles.slope(x, y) == 0
			&& !world.tiles.in_active(x, y)
	})
}

fn kill_tile(world: &mut World, x: i32, y: i32) {
	if !active(world, x, y) {
		return;
	}
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_in_active(x, y, false);
}

fn set_plant(world: &mut World, x: i32, y: i32, frame_x: i16, frame_y: i16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = JUNGLE_PLANT;
	}
	world.tiles.set_frame(x, y, frame_x, frame_y);
}

/// `WorldGen.PlaceJunglePlant`.
fn place_jungle_plant(
	world: &mut World,
	x: i32,
	y: i32,
	kind: u16,
	style_x: i32,
	style_y: i32,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if style_y > 0 || kind == 236 || kind == 238 || kind == 702 {
		let mut num = y;
		if kind == 95 || kind == 126 {
			num += 1;
		}
		if x < 5 || x > max_x - 5 || num < 5 || num > max_y - 5 {
			return;
		}
		let mut flag = true;
		for i in x - 1..x + 1 {
			for j in num - 1..num + 1 {
				let ty = tile_type(world, i, j);
				if active(world, i, j)
					&& ty != 61
					&& ty != 703
					&& ty != 62
					&& ty != 655
					&& ty != 69
					&& ty != 74
					&& (kind != 236 || ty != JUNGLE_PLANT)
					&& (kind != 702 || ty != JUNGLE_PLANT)
					&& (kind != 238 || ty != JUNGLE_PLANT)
					&& (ty != 185 || frame_y(world, i, j) != 0)
				{
					flag = false;
				}
				if kind == 98 && liquid(world, i, j) > 0 {
					flag = false;
				}
			}
			if !solid_tile(world, i, num + 1) || tile_type(world, i, num + 1) != JUNGLE_GRASS {
				flag = false;
			}
		}
		if !flag {
			return;
		}
		for k in x - 1..x + 1 {
			for l in num - 1..num + 1 {
				kill_tile(world, k, l);
			}
		}
		let num2 = (36 * style_x) as i16;
		let num3 = 36i16;
		set_plant(world, x - 1, num - 1, num2, num3);
		set_plant(world, x, num - 1, num2 + 18, num3);
		set_plant(world, x - 1, num, num2, num3 + 18);
		set_plant(world, x, num, num2 + 18, num3 + 18);
	} else {
		if x < 5 || x > max_x - 5 || y < 5 || y > max_y - 5 {
			return;
		}
		let mut flag2 = true;
		for m in x - 1..x + 2 {
			for n in y - 1..y + 1 {
				let ty = tile_type(world, m, n);
				if active(world, m, n)
					&& ty != 61
					&& ty != 703
					&& ty != 62
					&& ty != 69
					&& ty != 655
					&& ty != 74
					&& (ty != 185 || frame_y(world, m, n) != 0)
				{
					flag2 = false;
				}
			}
			if !solid_tile(world, m, y + 1) || tile_type(world, m, y + 1) != JUNGLE_GRASS {
				flag2 = false;
			}
		}
		if !flag2 {
			return;
		}
		for num4 in x - 1..x + 2 {
			for num5 in y - 1..y + 1 {
				kill_tile(world, num4, num5);
			}
		}
		let num6 = (54 * style_x) as i16;
		set_plant(world, x - 1, y - 1, num6, 0);
		set_plant(world, x, y - 1, num6 + 18, 0);
		set_plant(world, x + 1, y - 1, num6 + 36, 0);
		set_plant(world, x - 1, y, num6, 18);
		set_plant(world, x, y, num6 + 18, 18);
		set_plant(world, x + 1, y, num6 + 36, 18);
	}
}

/// `GenPassNameID.JunglePlantsPart2`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	for _ in 0..max_x * 100 {
		let mut num = rng.next_range(40, max_x / 2 - 40);
		if !world.gen.dungeon_side_right {
			num += max_x / 2;
		}
		let mut j = rng.next_below(max_y - 300);
		while !active(world, num, j) && j < max_y - 300 {
			j += 1;
		}
		if active(world, num, j) && tile_type(world, num, j) == JUNGLE_GRASS {
			j -= 1;
			place_jungle_plant(world, num, j, JUNGLE_PLANT, rng.next_below(8), 0);
			if tile_type(world, num, j) != JUNGLE_PLANT {
				place_jungle_plant(world, num, j, JUNGLE_PLANT, rng.next_below(12), 1);
			}
		}
	}
}
