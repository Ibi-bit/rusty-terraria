//! Pass 57: `LifeCrystals`.
//!
//! Ports the inline `GenPassNameID.LifeCrystals` callback and
//! `WorldGen.AddLifeCrystal`. Normal-seed generation runs only the first
//! placement loop: `Skyblock.denySomeGeneration`, the secret-seed flags,
//! `remixWorldGen`, `tenthAnniversaryWorldGen`, `Main.starGame` and
//! `getGoodWorldGen` are all off. `Main.tileSolid[225] = false` at the end of
//! the callback is not stored in the recordings, so it is not modelled.
//!
//! `AddLifeCrystal` writes the 2x2 crystal directly; it does not call
//! `PlaceTile`. The only other writes are `slope(0)`/`halfBrick(false)` on the
//! two supporting tiles when they are sloped or half-bricked.

use super::World;
use crate::utilities::UnifiedRandom;

const LIFE_CRYSTAL: u16 = 12;
/// `Main.offLimitBorderTiles`.
const OFF_LIMIT_BORDER_TILES: i32 = 40;
/// The retry cap `num2` for a normal (non-skyblock) world.
const MAX_ATTEMPTS: i32 = 10_000;
const LAVA: u8 = 1;
const SHIMMER: u8 = 3;

/// Types the preceding passes leave non-solid when `LifeCrystals` starts.
///
/// These are `Main.tileSolid` overrides made by earlier callbacks:
/// `SmoothWorld` (190, 192, 481-483), `FragileIceOverIceBiomeWater` (162, 226),
/// the `DesertBiome`/`Gems`/`ShellPiles` runs (484) and world setup (659).
/// The base snapshot is a pass-only replay, so the overrides are applied here
/// instead of by those passes.
const NON_SOLID: [u16; 9] = [162, 190, 192, 226, 481, 482, 483, 484, 659];

/// `Main.wallDungeon`.
fn is_dungeon_wall(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

/// `Main.tileSolid[type]` at the start of this pass.
fn is_solid(world: &World, tile_type: u16) -> bool {
	!NON_SOLID.contains(&tile_type) && world.is_solid(tile_type)
}

/// `Tile.nactive()`: active and not actuated.
fn nactive(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && !world.tiles.in_active(x, y))
}

fn any_liquid(world: &World, x: i32, y: i32, liquid_type: u8) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == liquid_type)
}

/// `WorldGen.EmptyTileCheck` with the default `ignoreID = -1`.
fn empty_tile_check(world: &World, start_x: i32, end_x: i32, start_y: i32, end_y: i32) -> bool {
	if start_x < 0
		|| end_x >= world.tiles.width
		|| start_y < 0
		|| end_y >= world.tiles.height
	{
		return false;
	}
	for x in start_x..=end_x {
		for y in start_y..=end_y {
			if world.tiles.get(x, y).is_some_and(|tile| tile.active) {
				return false;
			}
		}
	}
	true
}

/// `tile.blockType() != 0`: sloped or half-bricked.
fn has_block_type(world: &World, x: i32, y: i32) -> bool {
	world.tiles.slope(x, y) != 0 || world.tiles.half_brick(x, y)
}

fn clear_slope(world: &mut World, x: i32, y: i32) {
	if has_block_type(world, x, y) {
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
	}
}

fn place_crystal(world: &mut World, x: i32, y: i32, frame_x: i16, frame_y: i16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = LIFE_CRYSTAL;
	}
	world.tiles.set_frame(x, y, frame_x, frame_y);
}

/// `WorldGen.AddLifeCrystal`.
fn add_life_crystal(world: &mut World, i: i32, j: i32) -> bool {
	for k in j..world.tiles.height {
		let Some(base) = world.tiles.get(i, k) else {
			continue;
		};
		if !base.active || !is_solid(world, base.tile_type) {
			continue;
		}

		let num = k - 1;
		if any_liquid(world, i, num - 1, LAVA) || any_liquid(world, i - 1, num - 1, LAVA) {
			return false;
		}
		if any_liquid(world, i, num - 1, SHIMMER) {
			return false;
		}
		if !empty_tile_check(world, i - 1, i, num - 1, num) {
			return false;
		}
		if world
			.tiles
			.get(i, num)
			.is_some_and(|tile| is_dungeon_wall(tile.wall))
		{
			return false;
		}

		let left = (i - 1, num + 1);
		if !nactive(world, left.0, left.1)
			|| !is_solid(world, world.tiles.get(left.0, left.1).unwrap().tile_type)
		{
			return false;
		}
		let right = (i, num + 1);
		if !nactive(world, right.0, right.1)
			|| !is_solid(world, world.tiles.get(right.0, right.1).unwrap().tile_type)
		{
			return false;
		}

		clear_slope(world, left.0, left.1);
		clear_slope(world, right.0, right.1);

		place_crystal(world, i - 1, num - 1, 0, 0);
		place_crystal(world, i, num - 1, 18, 0);
		place_crystal(world, i - 1, num, 0, 18);
		place_crystal(world, i, num, 18, 18);
		return true;
	}
	false
}

/// The `GenPassNameID.LifeCrystals` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num = (max_x * max_y) as f64 * 2E-05;
	let count = num as i32;
	let low = ((world.main_world_surface * 2.0 + world.main_rock_layer) as i32) / 3;
	let high = max_y - 300;

	for _ in 0..count {
		let mut placed = false;
		let mut attempts = 0;
		while !placed {
			let j = rng.next_range(low, high);
			let i = rng.next_range(
				OFF_LIMIT_BORDER_TILES,
				max_x - OFF_LIMIT_BORDER_TILES,
			);
			if add_life_crystal(world, i, j) {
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
