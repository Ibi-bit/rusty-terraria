//! Pass 36 (`/tmp/wg36` -> `wg37`): `GravitatingSandCleanup`.
//!
//! Ports the `GenPassNameID.GravitatingSandCleanup` callback. Fill is only
//! applied where the gap below a falling tile is at least two rows; the
//! `Skyblock` / `roundLandmasses` guards are off, so the normal branch always
//! runs.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `TileID.Sets.Falling`.
fn falling(tile_type: u16) -> bool {
	matches!(
		tile_type,
		53 | 234 | 112 | 116 | 224 | 123 | 330 | 331 | 332 | 333 | 495
	)
}

/// `WorldGen.SolidOrSlopedTile` without the platform option. `inActive` is not
/// tracked, so it is always false.
fn solid_or_sloped(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
	})
}

/// `Tile.ResetToType`: keep the wall, drop liquid and slopes.
fn reset_to_type(tile: &mut crate::world::Tile, tile_type: u16) {
	tile.liquid = 0;
	tile.liquid_type = 0;
	tile.active = true;
	tile.tile_type = tile_type;
}

pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface as i32;

	for i in 0..max_x {
		let mut flag = false;
		let mut num = 0;
		for num2 in (1..max_y).rev() {
			if !solid_or_sloped(world, i, num2) {
				continue;
			}
			let tile_type = world.tiles.get(i, num2).expect("cleanup tile").tile_type;
			if flag && num2 < world_surface && num2 != num - 1 && falling(tile_type) {
				for j in num2..num {
					reset_to_type(world.tiles.get_mut(i, j).expect("cleanup tile"), tile_type);
				}
			}
			flag = true;
			num = num2;
		}
	}
}
