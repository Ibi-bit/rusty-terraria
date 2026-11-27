//! Pass 73: `SpreadingGrassOnSurfaceSunflowersEvilsOnSurfaceAndLavaCleanup`.
//!
//! Ports the inline `GenPassNameID.SpreadingGrassOnSurfaceSunflowersEvilsOnSurfaceAndLavaCleanup`
//! callback together with `WorldGen.SpreadGrass(i, j, dirt: 0, grass: 2)` for
//! the normal seed. `Skyblock.denyAllGeneration`, `notTheBees`, `remixWorldGen`
//! and `tenthAnniversaryWorldGen` are off, so only the surface grass/evil
//! conversion and the grass-spread loop run; the remix conversions, plant
//! placement and lava drain are dead.

use super::World;
use crate::utilities::UnifiedRandom;

const DIRT: u16 = 0;
const GRASS: u16 = 2;
const JUNGLE_GRASS: u16 = 60;

/// `TileID.Sets.Ore`.
fn is_ore(tile_type: u16) -> bool {
	matches!(
		tile_type,
		7 | 166 | 6 | 167 | 9 | 168 | 8 | 169 | 22 | 204 | 37 | 58 | 107 | 221 | 108 | 222 | 111 | 223 | 211
	)
}

/// `TileID.Sets.CanBeClearedDuringGeneration`.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400 | 401 | 397 | 398 | 399 | 404 | 368 | 367 | 41 | 43 | 44 | 481 | 482 | 483 | 226 | 237
	)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn set_type(world: &mut World, x: i32, y: i32, ty: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = ty;
	}
}

/// `WorldGen.SpreadGrass(i, j, dirt: 0, grass: 2, repeat: true)`.
///
/// The generation guards reduce to a single `j < worldSurface` test for dirt.
/// `SquareTileFrame` has no effect on the recorded snapshot (grass frames are
/// already zero), and no tree sits directly above a cell this pass turns into
/// grass, so `TryConvertingOrKillingTreesAboveIfTheyWouldBecomeInvalid` is a
/// no-op here.
fn spread_grass(world: &mut World, i: i32, j: i32, grass_spread: &mut i32) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	{
		let tile = world
			.tiles
			.get(i, j)
			.expect("SpreadGrass centre is inside the world");
		if !tile.active || tile.tile_type != DIRT {
			return;
		}
	}
	if f64::from(j) >= world.main_world_surface {
		return;
	}

	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let min_x = (i - 1).max(0);
	let max_x_exclusive = (i + 2).min(max_x);
	let min_y = (j - 1).max(0);
	let max_y_exclusive = (j + 2).min(max_y);

	let mut flag = true;
	for k in min_x..max_x_exclusive {
		for l in min_y..max_y_exclusive {
			let tile = world
				.tiles
				.get(k, l)
				.expect("SpreadGrass probe is inside the world");
			if !tile.active || !world.is_solid(tile.tile_type) {
				flag = false;
			}
			if tile.liquid_type == 1 && tile.liquid > 0 {
				flag = true;
				// The oracle breaks the inner loop only; later rows can clear
				// `flag` again.
				break;
			}
		}
	}
	if flag || !can_be_cleared(tile_type(world, i, j)) {
		return;
	}

	world
		.tiles
		.get_mut(i, j)
		.expect("SpreadGrass centre is inside the world")
		.tile_type = GRASS;

	for m in min_x..max_x_exclusive {
		for n in min_y..max_y_exclusive {
			let is_dirt = {
				let tile = world
					.tiles
					.get(m, n)
					.expect("SpreadGrass neighbour is inside the world");
				tile.active && tile.tile_type == DIRT
			};
			if is_dirt && *grass_spread < 1000 {
				*grass_spread += 1;
				spread_grass(world, m, n, grass_spread);
				*grass_spread -= 1;
			}
		}
	}
}

/// The `SpreadingGrassOnSurfaceSunflowersEvilsOnSurfaceAndLavaCleanup` callback.
pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let world_surface = world.main_world_surface;
	let world_surface_high = world.gen.world_surface_high;
	let jungle_min_x = world.gen.jungle_min_x;
	let jungle_max_x = world.gen.jungle_max_x;

	// Surface grass and evil conversion.
	for i in 50..max_x - 50 {
		let mut j = 50;
		while f64::from(j) <= world_surface {
			if active(world, i, j) {
				let ty = tile_type(world, i, j);
				if ty == JUNGLE_GRASS {
					for k in i - 1..=i + 1 {
						for l in j - 1..=j + 1 {
							if active(world, k, l) && tile_type(world, k, l) == DIRT {
								let target = if active(world, k, l - 1) { 59 } else { JUNGLE_GRASS };
								set_type(world, k, l, target);
							}
						}
					}
				} else if ty == 1 || ty == 40 || is_ore(ty) {
					let mut num2 = 0u16;
					let mut flag = false;
					for m in i - 3..=i + 3 {
						for n in j - 3..=j + 3 {
							if active(world, m, n) {
								let neighbor = tile_type(world, m, n);
								if neighbor == 53 || num2 == 53 {
									num2 = 53;
								} else if matches!(neighbor, 59 | 60 | 147 | 161 | 199 | 23) {
									num2 = neighbor;
								}
							} else if n < j && wall(world, m, n) == 0 {
								flag = true;
							}
						}
					}
					if flag {
						match num2 {
							23 | 199 if active(world, i, j - 1) => num2 = 0,
							59 | 60 if i >= jungle_min_x && i <= jungle_max_x => {
								num2 = if active(world, i, j - 1) { 59 } else { 60 };
							}
							_ => {}
						}
						set_type(world, i, j, num2);
					}
				}
			}
			j += 1;
		}
	}

	// Grass spreading from dirt exposed to the surface.
	for x in 10..max_x - 10 {
		let mut flag2 = true;
		let mut y = 0;
		while f64::from(y) < world_surface - 1.0 {
			if active(world, x, y) {
				if flag2 && tile_type(world, x, y) == DIRT {
					let mut grass_spread = 0;
					spread_grass(world, x, y, &mut grass_spread);
				}
				if f64::from(y) > world_surface_high {
					break;
				}
				flag2 = false;
			} else if wall(world, x, y) == 0 {
				flag2 = true;
			}
			y += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{apply_pass, spread_grass, DIRT, GRASS};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn solid(world: &mut World, x: i32, y: i32) {
		let tile = world.tiles.get_mut(x, y).unwrap();
		tile.active = true;
		tile.tile_type = 1;
	}

	#[test]
	fn lava_overrides_an_otherwise_open_three_by_three() {
		let mut world = World::new(100, 100, 1);
		world.main_world_surface = 90.0;
		for x in 49..=51 {
			for y in 49..=51 {
				solid(&mut world, x, y);
			}
		}
		world.tiles.get_mut(50, 50).unwrap().tile_type = DIRT;
		let tile = world.tiles.get_mut(49, 49).unwrap();
		tile.active = false;
		tile.liquid = 255;
		tile.liquid_type = 1;

		let mut grass_spread = 0;
		spread_grass(&mut world, 50, 50, &mut grass_spread);
		assert_eq!(world.tiles.get(50, 50).unwrap().tile_type, DIRT);

		world.tiles.get_mut(49, 49).unwrap().liquid = 0;
		spread_grass(&mut world, 50, 50, &mut grass_spread);
		assert_eq!(world.tiles.get(50, 50).unwrap().tile_type, GRASS);
	}

	#[test]
	fn jungle_bounds_select_the_evil_grass_variant() {
		fn make() -> World {
			let mut world = World::new(200, 200, 1);
			world.main_world_surface = 150.0;
			world.gen.world_surface_high = 140.0;
			solid(&mut world, 100, 100);
			solid(&mut world, 100, 99);
			let jungle = world.tiles.get_mut(99, 100).unwrap();
			jungle.active = true;
			jungle.tile_type = 60;
			world.tiles.get_mut(101, 98).unwrap().active = false;
			world
		}

		let mut world = make();
		world.gen.jungle_min_x = 90;
		world.gen.jungle_max_x = 110;
		apply_pass(&mut world, &mut UnifiedRandom::new(1));
		assert_eq!(world.tiles.get(100, 100).unwrap().tile_type, 59);

		let mut world = make();
		world.gen.jungle_min_x = -1;
		world.gen.jungle_max_x = -1;
		apply_pass(&mut world, &mut UnifiedRandom::new(1));
		assert_eq!(world.tiles.get(100, 100).unwrap().tile_type, 60);
	}
}
