//! Pass 95: `DirtWallsIntoMudWallsInJungleAndJungleMinMax`.
//!
//! Ports the inline `GenPassNameID.DirtWallsIntoMudWallsInJungleAndJungleMinMax`
//! callback. `Skyblock.denyAllGeneration` is false.
//!
//! The pass finds the first and last columns with an active jungle-grass tile
//! (`60`) in the top `Main.worldSurface + 20` rows, stores them in
//! `GenVars.jungleMinX`/`jungleMaxX`, then turns dirt (`2`) and cave6 (`59`)
//! background walls inside those columns into mud walls (`15`). Columns near
//! the jungle edges are randomly skipped.

use super::World;
use crate::utilities::UnifiedRandom;

const JUNGLE_GRASS: u16 = 60;
const DIRT_WALL: u16 = 2;
const CAVE6_WALL: u16 = 59;
const MUD_WALL: u16 = 15;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let limit = world.main_world_surface + 20.0;

	// First column with active jungle grass.
	let mut jungle_min_x = 0;
	let mut found = false;
	for x in 5..max_x - 5 {
		let mut y = 0;
		while (y as f64) < limit {
			let tile = world
				.tiles
				.get(x, y)
				.expect("jungle scan stays inside the world");
			if tile.active && tile.tile_type == JUNGLE_GRASS {
				jungle_min_x = x;
				found = true;
				break;
			}
			y += 1;
		}
		if found {
			break;
		}
	}

	// Last column with active jungle grass.
	let mut jungle_max_x = 0;
	found = false;
	for x in (6..=max_x - 5).rev() {
		let mut y = 0;
		while (y as f64) < limit {
			let tile = world
				.tiles
				.get(x, y)
				.expect("jungle scan stays inside the world");
			if tile.active && tile.tile_type == JUNGLE_GRASS {
				jungle_max_x = x;
				found = true;
				break;
			}
			y += 1;
		}
		if found {
			break;
		}
	}

	world.gen.jungle_min_x = jungle_min_x;
	world.gen.jungle_max_x = jungle_max_x;

	for x in jungle_min_x..=jungle_max_x {
		let mut y = 0;
		while (y as f64) < limit {
			// Both `||` arms short-circuit exactly like the C# conditions, so
			// the edge columns consume the RNG in the same order.
			let inside_two = x >= jungle_min_x + 2 && x <= jungle_max_x - 2;
			if !(inside_two || rng.next_below(2) != 0) {
				y += 1;
				continue;
			}
			let inside_three = x >= jungle_min_x + 3 && x <= jungle_max_x - 3;
			if !(inside_three || rng.next_below(3) != 0) {
				y += 1;
				continue;
			}

			let tile = world
				.tiles
				.get_mut(x, y)
				.expect("jungle wall loop stays inside the world");
			if tile.wall == DIRT_WALL || tile.wall == CAVE6_WALL {
				tile.wall = MUD_WALL;
			}
			y += 1;
		}
	}
}
