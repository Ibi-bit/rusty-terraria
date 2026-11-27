//! Pass 43: `LivingTreeWalls`.
//!
//! Ports the inline `GenPassNameID.LivingTreeWalls` callback. Only the normal
//! branch is reachable: `Skyblock.denyAllGeneration` is false. A tile just
//! below the surface receives the living-wood wall when it touches a living
//! wood tile and each of its four diagonal neighbours is either active living
//! wood or already carries that wall.

use super::World;
use crate::utilities::UnifiedRandom;

const LIVING_WOOD: u16 = 191;
const LIVING_WOOD_WALL: u16 = 244;

/// The `GenPassNameID.LivingTreeWalls` callback.
pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;

	for i in 25..max_x - 25 {
		for j in 25.. {
			if f64::from(j) >= world_surface {
				break;
			}
			let touches_living_wood = [(i, j), (i, j - 1), (i - 1, j), (i + 1, j), (i, j + 1)]
				.iter()
				.any(|&(x, y)| {
					world
						.tiles
						.get(x, y)
						.is_some_and(|tile| tile.tile_type == LIVING_WOOD)
				});
			if !touches_living_wood {
				continue;
			}

			let mut flag = true;
			'neighbours: for k in i - 1..=i + 1 {
				for l in j - 1..=j + 1 {
					if k == i || l == j {
						continue;
					}
					let tile = world
						.tiles
						.get(k, l)
						.expect("living tree wall scan stays inside the world");
					if !(tile.active && tile.tile_type == LIVING_WOOD)
						&& tile.wall != LIVING_WOOD_WALL
					{
						flag = false;
						break 'neighbours;
					}
				}
			}
			if flag {
				world
					.tiles
					.get_mut(i, j)
					.expect("living tree wall scan stays inside the world")
					.wall = LIVING_WOOD_WALL;
			}
		}
	}
}
