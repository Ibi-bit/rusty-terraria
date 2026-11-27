//! Pass 55: `FragileIceOverIceBiomeWater`.
//!
//! Replays the inline `GenPassNameID.FragileIceOverIceBiomeWater` callback and
//! `WorldGen.MakeWateryIceThing`. Normal generation: `notTheBees`,
//! `remixWorldGen` and `SecretSeed.worldIsFrozen` are off, so `NotTheBees` and
//! `DoWorldIsFrozen` never run and the lava exclusion stays active. The pass
//! consumes no RNG.
//!
//! `PlaceTile` clears an inactive tile and `SquareTileFrame` writes frame 0/0
//! for type 162; the recorded v2 snapshots only change active/type/frame on the
//! placed cells, so the four fields are written directly.

use super::World;
use crate::utilities::UnifiedRandom;

const SNOW: u16 = 147;
const ICE: u16 = 161;
const FRAGILE_ICE: u16 = 162;
const CORRUPT_ICE: u16 = 163;
const HALLOWED_ICE: u16 = 164;
const PURPLE_ICE: u16 = 200;
const LAVA: u8 = 1;

/// `TileID.Sets.Snow` and `TileID.Sets.Ices`.
fn is_snow_or_ice(tile_type: u16) -> bool {
	matches!(
		tile_type,
		SNOW | ICE | CORRUPT_ICE | HALLOWED_ICE | PURPLE_ICE
	)
}

/// `WorldGen.MakeWateryIceThing`.
fn make_watery_ice_thing(world: &mut World, i: i32, j: i32) {
	if !world.tiles.in_world(i, j, 1) {
		return;
	}
	let Some(tile) = world.tiles.get(i, j) else {
		return;
	};
	if tile.liquid == 0 || tile.active || tile.liquid_type == LAVA {
		return;
	}
	let mut num = j;
	loop {
		let Some(tile) = world.tiles.get(i, num) else {
			return;
		};
		if tile.active || tile.liquid == 0 {
			break;
		}
		num += 1;
		if num > world.tiles.height - 50 {
			return;
		}
	}
	let Some(tile) = world.tiles.get(i, num) else {
		return;
	};
	if !tile.active || !is_snow_or_ice(tile.tile_type) {
		return;
	}
	num -= 1;
	loop {
		let Some(tile) = world.tiles.get(i, num) else {
			return;
		};
		if tile.liquid == 0 {
			break;
		}
		num -= 1;
		if num < 10 {
			return;
		}
	}
	if world.tiles.get(i, num).is_some_and(|tile| tile.active) {
		return;
	}
	num += 1;
	if world.tiles.get(i, num).is_some_and(|tile| tile.active) {
		return;
	}

	let mut x = i;
	while world.tiles.in_world(x, num, 1)
		&& world
			.tiles
			.get(x, num)
			.is_some_and(|tile| !tile.active && tile.liquid > 0)
		&& world
			.tiles
			.get(x, num - 1)
			.is_some_and(|tile| tile.liquid == 0 && !tile.active)
		&& !world.tiles.half_brick(x - 1, num)
	{
		place_fragile_ice(world, x, num);
		x -= 1;
	}

	x = i + 1;
	while world.tiles.in_world(x, num, 1)
		&& world
			.tiles
			.get(x, num)
			.is_some_and(|tile| !tile.active && tile.liquid > 0)
		&& world
			.tiles
			.get(x, num - 1)
			.is_some_and(|tile| tile.liquid == 0 && !tile.active)
		&& !world.tiles.half_brick(x + 1, num)
	{
		place_fragile_ice(world, x, num);
		x += 1;
	}
}

/// The type-162 path of `WorldGen.PlaceTile`.
fn place_fragile_ice(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = FRAGILE_ICE;
	}
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let start = world.main_world_surface as i32;
	let end = world.tiles.height - 100;
	for i in 10..(world.tiles.width - 10) {
		for j in start..end {
			let convert = world.tiles.get(i, j).is_some_and(|tile| {
				tile.liquid > 0 && tile.liquid_type != LAVA
			});
			if convert {
				make_watery_ice_thing(world, i, j);
			}
		}
	}
}
