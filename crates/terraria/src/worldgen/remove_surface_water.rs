//! Pass 50: `RemoveSurfaceWaterAboveSand`.
//!
//! Ports the inline `GenPassNameID.RemoveSurfaceWaterAboveSand` callback. Only
//! the normal-seed branch is reachable: `Skyblock.denyAllGeneration` and
//! `SecretSeed.extraLiquid` are false.
//!
//! The pass consumes no RNG. It clears standing liquid in the empty cells above
//! the first active sand-like tile in each column. `Main.tileSolid[192] = true`
//! is state for later passes and does not change the tile grid, so it is not
//! modelled in this pass-only replay.

use super::World;
use crate::utilities::UnifiedRandom;

/// Sand, sandstone, hardened sand, and the two shell-pile tile types.
const SAND_TILES: [u16; 6] = [53, 396, 397, 404, 407, 151];

pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let limit = world.main_world_surface - 1.0;

	for i in 400..max_x - 400 {
		let mut j = 100;
		while f64::from(j) < limit {
			if world
				.tiles
				.get(i, j)
				.expect("RemoveSurfaceWaterAboveSand scan is inside the world")
				.active
			{
				let tile_type = world
					.tiles
					.get(i, j)
					.expect("RemoveSurfaceWaterAboveSand scan is inside the world")
					.tile_type;
				if SAND_TILES.contains(&tile_type) {
					let mut num = j;
					while num > 100 {
						num -= 1;
						if world
							.tiles
							.get(i, num)
							.expect("RemoveSurfaceWaterAboveSand walk is inside the world")
							.active
						{
							break;
						}
						world
							.tiles
							.get_mut(i, num)
							.expect("RemoveSurfaceWaterAboveSand walk is inside the world")
							.liquid = 0;
					}
				}
				break;
			}
			j += 1;
		}
	}
}
