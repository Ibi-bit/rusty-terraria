//! Pass 31: `StoneToIceAndSiltPlusMudIntoSlush`.
//!
//! Ports the inline `GenPassNameID.StoneToIceAndSiltPlusMudIntoSlush`
//! callback: it sweeps the snow biome rows recorded by `IceBiome` and turns
//! silt and jungle-grass-adjacent mud into slush, and stone into ice. No RNG
//! is consumed and `SquareTileFrame` is a no-op (frames are not tracked).
//! The secret-seed `noSurface` variants are unreachable for numeric seeds.

use super::World;
use crate::utilities::UnifiedRandom;

const STONE: u16 = 1;
const MUD: u16 = 59;
const JUNGLE_GRASS: u16 = 60;
const MUSHROOM_GRASS: u16 = 70;
const MUSHROOM_PLANTS: u16 = 71;
const MUSHROOM_TREES: u16 = 72;
const SILT: u16 = 123;
const ICE: u16 = 161;
const SLUSH: u16 = 224;

pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	for i in world.gen.snow_top..world.gen.snow_bottom {
		for j in world.gen.snow_min_x[i as usize]..world.gen.snow_max_x[i as usize] {
			// The switch reads `type` without an active check, so stale types
			// on inactive tiles convert too (and stay inactive).
			let Some(tile_type) = world.tiles.get(j, i).map(|tile| tile.tile_type) else {
				continue;
			};
			match tile_type {
				SILT => {
					world.tiles.get_mut(j, i).unwrap().tile_type = SLUSH;
				}
				MUD => {
					// Slush only where no mushroom growth is nearby. The C#
					// `break` exits only the inner scan loop; the outer one
					// keeps scanning (with no further effect).
					let mut flag = true;
					for k in (j - 3)..=(j + 3) {
						for l in (i - 3)..=(i + 3) {
							if world.tiles.get(k, l).is_some_and(|tile| {
								tile.active
									&& matches!(
										tile.tile_type,
										JUNGLE_GRASS
											| MUSHROOM_GRASS
											| MUSHROOM_PLANTS
											| MUSHROOM_TREES
									)
							}) {
								flag = false;
								break;
							}
						}
					}
					if flag {
						world.tiles.get_mut(j, i).unwrap().tile_type = SLUSH;
					}
				}
				STONE => {
					world.tiles.get_mut(j, i).unwrap().tile_type = ICE;
				}
				_ => {}
			}
		}
	}
}
