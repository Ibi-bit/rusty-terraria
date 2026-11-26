//! Pass 30: `Lakes` (the 31st pass).
//!
//! Ports the inline `GenPassNameID.Lakes` callback and `WorldGen.SonOfLakinater`
//! (with the `WorldGen.WillWaterPlacedHereStayPut` and `WorldGen.SpreadGrass`
//! helpers it calls). Only the normal-seed branches are reachable:
//! `Skyblock.denyAllGeneration`, `SecretSeed.noSurface`,
//! `tenthAnniversaryWorldGen`, `drunkWorldGen`, `remixWorldGen`,
//! `getGoodWorldGen`, `dontStarveWorldGen` and `notTheBees` are false.
//!
//! `isGeneratingOrLoadingWorld` is true, so `SquareTileFrame` is skipped; it
//! only writes frame data the tile hash does not contain. `TryConverting...`
//! has no work because the `Trees` pass has not run yet.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `GenVars.maxLakes`.
const MAX_LAKES: i32 = 50;
/// `GenVars.lakesBeachAvoidance` = `beachSandRandomCenter` (320) + 20.
const LAKES_BEACH_AVOIDANCE: i32 = 340;

const SAND: u16 = 53;
const DIRT: u16 = 59;
const GRASS: u16 = 60;
const EBONSTONE: u16 = 25;
const CRIMSTONE: u16 = 203;

fn tile(world: &World, x: i32, y: i32) -> &crate::world::tile::Tile {
	world
		.tiles
		.get(x, y)
		.expect("lake scan stays inside the world")
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	tile(world, x, y).tile_type
}

fn tile_active(world: &World, x: i32, y: i32) -> bool {
	tile(world, x, y).active
}

fn tile_wall(world: &World, x: i32, y: i32) -> u16 {
	tile(world, x, y).wall
}

fn tile_liquid(world: &World, x: i32, y: i32) -> u8 {
	tile(world, x, y).liquid
}

/// `WorldGen.SolidTile(int, int)` with the worldgen frame fields: slopes are
/// zero, no half bricks and no inactive tiles exist in this world.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		// `Main.tile[i, j] == null` returns true in the oracle.
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
}

/// `TileID.Sets.Clouds`.
fn is_cloud(tile_type: u16) -> bool {
	matches!(tile_type, 189 | 196 | 460 | 717 | 718 | 719)
}

/// `WallID.Sets.WallTypeToTerrainTileType`.
fn wall_terrain_tile(wall: u16) -> u16 {
	match wall {
		40 => 147,
		71 => 161,
		15 => 59,
		86 => 225,
		3 => 25,
		83 => 203,
		178 => 367,
		180 => 368,
		_ => 0,
	}
}

/// `WorldGen.WillWaterPlacedHereStayPut`.
fn will_water_stay(world: &World, x: i32, y: i32) -> bool {
	let supported = |tile: &crate::world::tile::Tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
	};
	let below = world
		.tiles
		.get(x, y + 1)
		.is_some_and(|tile| supported(tile) || tile.liquid == u8::MAX);
	let left = world
		.tiles
		.get(x - 1, y)
		.is_some_and(|tile| supported(tile) || tile.liquid == u8::MAX);
	let right = world
		.tiles
		.get(x + 1, y)
		.is_some_and(|tile| supported(tile) || tile.liquid == u8::MAX);
	below && left && right
}

/// `GenVars.UndergroundDesertLocation.Intersects(Rectangle(x, y, w, h))`.
fn underground_desert_intersects(world: &World, x: i32, y: i32, width: i32, height: i32) -> bool {
	let desert = &world.gen;
	let left = desert.underground_desert_x;
	let right = left + desert.underground_desert_width;
	let top = desert.underground_desert_y;
	let bottom = top + desert.underground_desert_height;
	x < right && left < x + width && y < bottom && top < y + height
}

/// `WorldGen.SpreadGrass(i, j, dirt, grass)` for the `59 -> 60` calls made by
/// `SonOfLakinater` during generation.
fn spread_grass(world: &mut World, i: i32, j: i32, dirt: u16, grass: u16, depth: &mut i32) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	{
		let tile = tile(world, i, j);
		if !tile.active || tile.tile_type != dirt {
			return;
		}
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
			let tile = tile(world, k, l);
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
	// `CanBeClearedDuringGeneration(59)` is true, so only `flag` returns here.
	if flag {
		return;
	}

	world
		.tiles
		.get_mut(i, j)
		.expect("SpreadGrass centre is inside the world")
		.tile_type = grass;

	for m in min_x..max_x_exclusive {
		for n in min_y..max_y_exclusive {
			let neighbour = tile(world, m, n);
			if !neighbour.active || neighbour.tile_type != dirt {
				continue;
			}
			if *depth < 1000 {
				*depth += 1;
				spread_grass(world, m, n, dirt, grass, depth);
				*depth -= 1;
			}
		}
	}
}

/// `WorldGen.SonOfLakinater`.
fn son_of_lakinater(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength_multiplier: f64,
) {
	// The normal-seed flags leave `liquidType` at water; the draw still happens.
	rng.next_below(3);

	let mut num = f64::from(rng.next_range(15, 31)) * strength_multiplier;
	let mut num2 = f64::from(rng.next_range(30, 61));
	if rng.next_below(5) == 0 {
		num *= 1.3;
		num2 *= 1.3;
	}
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut num3 = rng.next_double() * 0.002;
	let mut vel_x;
	if rng.next_below(4) != 0 {
		vel_x = f64::from(rng.next_range(-15, 16)) * 0.01;
	} else {
		vel_x = f64::from(rng.next_range(-50, 51)) * 0.01;
		num3 = rng.next_double() * 0.004 + 0.001;
	}
	let mut vel_y = f64::from(rng.next_below(101)) * 0.01;

	let num5 = num2;
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	while num > 3.0 && num2 > 0.0 {
		num -= f64::from(rng.next_below(11)) * 0.1;
		num2 -= 1.0;
		let mut num6 = (val_x - num * 4.0) as i32;
		let mut num7 = (val_x + num * 4.0) as i32;
		let mut num8 = (val_y - num * 3.0) as i32;
		let mut num9 = (val_y + num * 2.0) as i32;
		if num6 < 0 {
			num6 = 0;
		}
		if num7 > max_x {
			num7 = max_x;
		}
		if num8 < 0 {
			num8 = 0;
		}
		if num9 > max_y {
			num9 = max_y;
		}
		let num4 = num;
		for k in num6..num7 {
			for l in num8..num9 {
				let mut value = (f64::from(k) - val_x).abs() * 0.6;
				let mut value2 = (f64::from(l) - val_y).abs() * 1.4;
				let value3 = (f64::from(k) - val_x).abs() * 0.3;
				let value4 = (f64::from(l) - val_y).abs() * 5.0;
				let amount = num2 / num5;
				value = value + (value3 - value) * amount;
				value2 = value2 + (value4 - value2) * amount;
				let num10 = (value * value + value2 * value2).sqrt();
				let num11 = j + 5;

				if num10 < num4 * 0.4 {
					if l >= j {
						if l <= j + 1 {
							if will_water_stay(world, k, l) {
								if let Some(tile) = world.tiles.get_mut(k, l) {
									tile.liquid = u8::MAX;
									tile.liquid_type = 0;
								}
							}
						} else if let Some(tile) = world.tiles.get_mut(k, l) {
							tile.liquid = u8::MAX;
							tile.liquid_type = 0;
						}
					}
					if let Some(tile) = world.tiles.get_mut(k, l) {
						tile.active = false;
					}
					let kind = tile_type(world, k, l);
					if kind == DIRT || kind == GRASS {
						let mut depth = 0;
						spread_grass(world, k - 1, l, DIRT, GRASS, &mut depth);
						spread_grass(world, k + 1, l, DIRT, GRASS, &mut depth);
						spread_grass(world, k, l + 1, DIRT, GRASS, &mut depth);
					}
				} else if l > j + 1 && num10 < num4 && tile_liquid(world, k, l) == 0 {
					if (f64::from(k) - val_x).abs() * 0.8 < num4
						&& !tile_active(world, k, l)
						&& tile_wall(world, k, l) > 0
						&& tile_wall(world, k - 1, l) > 0
						&& tile_wall(world, k + 1, l) > 0
						&& tile_wall(world, k, l + 1) > 0
					{
						let wall = tile_wall(world, k, l);
						if let Some(tile) = world.tiles.get_mut(k, l) {
							tile.tile_type = wall_terrain_tile(wall);
							tile.active = true;
						}
					}
				} else {
					if l >= j
						|| num2 != num5 - 1.0
						|| !(f64::from(l) > world.gen.world_surface_low - 20.0)
						|| !tile_active(world, k, l)
						|| is_cloud(tile_type(world, k, l))
					{
						continue;
					}
					let value = f64::from((k - i).abs()) * 0.7;
					let value2 = f64::from((l - num11).abs()) * 1.35;
					let _num10 = (value * value + value2 * value2).sqrt();
					let num12 = num4 * 0.4;
					let mut num13 = f64::from((k - i).abs()) / f64::from(num7 - i);
					num13 = 1.0 - num13;
					num13 *= 2.3;
					num13 *= num13;
					num13 *= num13;
					if l < num11
						&& value < num12 + f64::from((l - num11).abs()) * 0.5 * num13
					{
						if let Some(tile) = world.tiles.get_mut(k, l) {
							tile.active = false;
						}
						let kind = tile_type(world, k, l);
						if kind == DIRT || kind == GRASS {
							let mut depth = 0;
							spread_grass(world, k - 1, l, DIRT, GRASS, &mut depth);
							spread_grass(world, k + 1, l, DIRT, GRASS, &mut depth);
							spread_grass(world, k, l + 1, DIRT, GRASS, &mut depth);
						}
					}
				}
			}
		}
		val_x += vel_x;
		val_y += vel_y;
		vel_x += f64::from(rng.next_range(-100, 101)) * num3;
		vel_y += f64::from(rng.next_range(-100, 101)) * 0.01;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if vel_y > 1.0 {
			vel_y = 1.0;
		}
		let num14 = 0.5 * (1.0 - num2 / num5);
		if vel_y < num14 {
			vel_y = num14;
		}
	}
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let scale = f64::from(max_x) / 4200.0;
	let attempts = rng.next_range((scale * 3.0) as i32, (scale * 6.0) as i32);

	for i in 0..attempts {
		let mut remaining = max_x / 4;
		if world.gen.num_lakes >= MAX_LAKES - 1 {
			break;
		}
		let _progress = f64::from(i) / f64::from(attempts);
		while remaining > 0 {
			let mut flag = false;
			remaining -= 1;
			let mut x = rng.next_range(LAKES_BEACH_AVOIDANCE, max_x - LAKES_BEACH_AVOIDANCE);
			while f64::from(x) > f64::from(max_x) * 0.45 && f64::from(x) < f64::from(max_x) * 0.55
			{
				x = rng.next_range(LAKES_BEACH_AVOIDANCE, max_x - LAKES_BEACH_AVOIDANCE);
			}
			for j in 0..world.gen.num_lakes {
				if (x - world.gen.lake_x[j as usize]).abs() < 150 {
					flag = true;
					break;
				}
			}
			if !flag {
				for k in 0..world.gen.num_m_caves {
					if (x - world.gen.m_cave_x[k as usize]).abs() < 100 {
						flag = true;
						break;
					}
				}
			}
			if !flag {
				for l in 0..world.gen.num_tunnels {
					if (x - world.gen.tunnel_x[l as usize]).abs() < 100 {
						flag = true;
						break;
					}
				}
			}
			if flag {
				continue;
			}

			let mut y = world.gen.world_surface_low as i32 - 20;
			while !tile_active(world, x, y) {
				y += 1;
				if f64::from(y) >= world.main_world_surface || tile_wall(world, x, y) > 0 {
					flag = true;
					break;
				}
			}
			if tile_type(world, x, y) == SAND {
				flag = true;
			}
			if flag {
				continue;
			}

			let mut radius = 50;
			'scan: for m in x - radius..=x + radius {
				for n in y - radius..=y + radius {
					let kind = tile_type(world, m, n);
					if kind == CRIMSTONE || kind == EBONSTONE {
						flag = true;
						break 'scan;
					}
				}
			}
			if flag {
				continue;
			}

			let old_y = y;
			radius = 20;
			while !solid_tile(world, x - radius, y) || !solid_tile(world, x + radius, y) {
				y += 1;
				if f64::from(y) > world.main_world_surface - 50.0 {
					flag = true;
				}
			}
			if y - old_y > 10 {
				continue;
			}

			radius = 60;
			for scan_x in x - radius..=x + radius {
				let scan_y = y - 20;
				let tile = tile(world, scan_x, scan_y);
				if tile.active || tile.wall > 0 {
					flag = true;
				}
			}
			if flag {
				continue;
			}

			let mut solid = 0;
			for scan_x in x - radius..=x + radius {
				for scan_y in y..=y + radius * 2 {
					if solid_tile(world, scan_x, scan_y) {
						solid += 1;
					}
				}
			}
			let area = (radius * 2 + 1) * (radius * 2 + 1);
			if f64::from(solid) < f64::from(area) * 0.8 {
				continue;
			}
			if underground_desert_intersects(world, x - 8, y - 8, 16, 16) {
				continue;
			}

			son_of_lakinater(world, rng, x, y, 1.0);
			let index = world.gen.num_lakes as usize;
			world.gen.lake_x[index] = x;
			world.gen.num_lakes += 1;
			break;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{
		spread_grass, underground_desert_intersects, wall_terrain_tile, World,
	};
	use crate::world::tile::Tile;

	fn set_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
		let tile: &mut Tile = world.tiles.get_mut(x, y).unwrap();
		tile.active = true;
		tile.tile_type = tile_type;
	}

	#[test]
	fn wall_terrain_table_matches_wall_id() {
		assert_eq!(wall_terrain_tile(40), 147);
		assert_eq!(wall_terrain_tile(3), 25);
		assert_eq!(wall_terrain_tile(83), 203);
		assert_eq!(wall_terrain_tile(180), 368);
		assert_eq!(wall_terrain_tile(1), 0);
	}

	#[test]
	fn desert_intersection_is_strict() {
		let mut world = World::new(200, 200, 1);
		world.gen.underground_desert_x = 50;
		world.gen.underground_desert_y = 50;
		world.gen.underground_desert_width = 10;
		world.gen.underground_desert_height = 10;
		// Touching the right edge is not an intersection.
		assert!(!underground_desert_intersects(&world, 60, 50, 5, 5));
		assert!(underground_desert_intersects(&world, 59, 50, 5, 5));
		assert!(!underground_desert_intersects(&world, 0, 0, 50, 50));
		assert!(underground_desert_intersects(&world, 45, 45, 10, 10));
	}

	#[test]
	fn spread_grass_converts_an_exposed_dirt_patch() {
		let mut world = World::new(60, 60, 1);
		set_tile(&mut world, 20, 20, 59);
		let mut depth = 0;
		spread_grass(&mut world, 20, 20, 59, 60, &mut depth);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 60);
	}

	#[test]
	fn spread_grass_leaves_a_fully_solid_patch() {
		let mut world = World::new(60, 60, 1);
		for x in 19..=21 {
			for y in 19..=21 {
				set_tile(&mut world, x, y, 59);
			}
		}
		let mut depth = 0;
		spread_grass(&mut world, 20, 20, 59, 60, &mut depth);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 59);
	}
}
