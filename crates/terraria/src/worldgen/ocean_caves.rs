//! Pass 37: `OceanCaves` (the 38th executed pass).
//!
//! Ports the normal-seed branch of the inline `GenPassNameID.OceanCaves`
//! callback and `WorldGen.oceanCave`. `SecretSeed.dualDungeons` and
//! `DungeonUtils.InAnyPotentialDungeonBounds` are off, so `flag2` never flips;
//! `remixWorldGen`, `drunkWorldGen`, `tenthAnniversaryWorldGen`,
//! `Skyblock.denyAllGeneration`, `SecretSeed.roundLandmasses` and
//! `SecretSeed.noSurface` are off.
//!
//! `Vector2D.Length` is `sqrt(x*x + y*y)` on doubles, matching the XNA shim.
//! Liquid type is carried even though the tile hash does not pack it.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `GenVars.maxOceanCaveTreasure`.
const MAX_OCEAN_CAVE_TREASURE: usize = 2;

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

/// `Main.tileDungeon`.
fn tile_dungeon(tile_type: u16) -> bool {
	matches!(tile_type, 41 | 43 | 44 | 677 | 678 | 679)
}

/// `WorldGen.badOceanCaveTiles`.
fn bad_ocean_cave_tiles(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.wall == 83
		|| tile.wall == 3
		|| wall_dungeon(tile.wall)
		|| tile.tile_type == 203
		|| tile.tile_type == 25
		|| tile_dungeon(tile.tile_type)
		|| tile.tile_type == 26
		|| tile.tile_type == 31
}

/// `WorldGen.SolidTile`: active, solid, not solid-on-top, not sloped.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& world.tiles.slope(x, y) == 0
}

/// `Utils.Clamp<T>`: the maximum edge is checked first.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
	if value > max {
		max
	} else if value < min {
		min
	} else {
		value
	}
}

/// Whether the ocean cave on side `i` (0 left, 1 right) may run for a dungeon
/// on the given side.
fn side_allowed(i: i32, dungeon_side_right: bool) -> bool {
	// DungeonSide is Left (0) or Right (1): `side < Right` is left, `side >
	// Left` is right.
	if i == 0 {
		!dungeon_side_right
	} else {
		dungeon_side_right
	}
}

/// The `GenPassNameID.OceanCaves` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let max_value = 3;
	for i in 0..2 {
		if !side_allowed(i, world.gen.dungeon_side_right) {
			continue;
		}
		if rng.next_below(max_value) != 0 {
			continue;
		}
		let mut num = rng.next_range(55, 95);
		if i == 1 {
			num = rng.next_range(max_x - 95, max_x - 55);
		}
		let mut j = 0;
		while j < max_y && world.tiles.get(num, j).is_some_and(|tile| !tile.active) {
			j += 1;
		}
		ocean_cave(world, rng, num, j);
	}
}

/// `WorldGen.oceanCave`.
fn ocean_cave(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	if world.gen.num_ocean_cave_treasure >= MAX_OCEAN_CAVE_TREASURE {
		world.gen.num_ocean_cave_treasure = 0;
	}

	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;

	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut val2_x;
	if i < max_x / 2 {
		val2_x = 0.25 + rng.next_double() * 0.25;
	} else {
		val2_x = -0.35 - rng.next_double() * 0.5;
	}
	let mut val2_y = 0.4 + rng.next_double() * 0.25;

	const NUM: u16 = 264;
	const NUM2: u16 = 53;
	const NUM3: u16 = 397;

	let mut num4 = f64::from(rng.next_range(17, 25));
	let mut num5 = f64::from(rng.next_range(600, 800));
	let num6 = 4.0;
	let mut flag = true;

	while num4 > num6 && num5 > 0.0 {
		let mut flag3 = true;
		let mut flag4 = true;
		let mut flag5 = true;

		// `flag2` is the dual-dungeon flag and never becomes true.
		if val_x > f64::from(BEACH_DISTANCE - 50)
			&& val_x < f64::from(max_x - BEACH_DISTANCE + 50)
		{
			num4 *= 0.96;
			num5 *= 0.96;
		}
		if num4 < num6 + 2.0 || num5 < 20.0 {
			flag5 = false;
		}
		if flag {
			num4 -= 0.01 + rng.next_double() * 0.01;
			num5 -= 0.5;
		} else {
			num4 -= 0.02 + rng.next_double() * 0.02;
			num5 -= 1.0;
		}
		if flag5 {
			let index = world.gen.num_ocean_cave_treasure;
			world.gen.ocean_cave_treasure[index] = (val_x as i32, val_y as i32);
		}

		let mut num7 = (val_x - num4 * 3.0) as i32;
		let mut num8 = (val_x + num4 * 3.0) as i32;
		let mut num9 = (val_y - num4 * 3.0) as i32;
		let mut num10 = (val_y + num4 * 3.0) as i32;
		if num7 < 1 {
			num7 = 1;
		}
		if num8 > max_x - 1 {
			num8 = max_x - 1;
		}
		if num9 < 1 {
			num9 = 1;
		}
		if num10 > max_y - 1 {
			num10 = max_y - 1;
		}

		for k in num7..num8 {
			for l in num9..num10 {
				if bad_ocean_cave_tiles(world, k, l) {
					continue;
				}
				let dx = (f64::from(k) - val_x).abs();
				let dy = (f64::from(l) - val_y).abs();
				let num11 = (dx * dx + dy * dy).sqrt();

				let tile = *world.tiles.get(k, l).expect("ocean cave tile");
				if flag5 && num11 < num4 * 0.5 + 1.0 {
					let tile = world.tiles.get_mut(k, l).expect("ocean cave tile");
					tile.tile_type = NUM;
					tile.active = false;
				} else if num11 < num4 * 1.5 + 1.0 && tile.tile_type != NUM {
					if f64::from(l) < val_y {
						if (val2_x < 0.0 && f64::from(k) < val_x)
							|| (val2_x > 0.0 && f64::from(k) > val_x)
						{
							if num11 < num4 * 1.1 + 1.0 {
								let tile = world.tiles.get_mut(k, l).expect("ocean cave tile");
								tile.tile_type = NUM3;
								if tile.liquid == u8::MAX {
									tile.wall = 0;
								}
							} else if tile.tile_type != NUM3 {
								let tile = world.tiles.get_mut(k, l).expect("ocean cave tile");
								tile.tile_type = NUM2;
							}
						}
					} else if (val2_x < 0.0 && k < i) || (val2_x > 0.0 && k > i) {
						let tile = world.tiles.get_mut(k, l).expect("ocean cave tile");
						if tile.liquid == u8::MAX {
							tile.wall = 0;
						}
						tile.tile_type = NUM2;
						tile.active = true;

						if k == val_x as i32 && flag3 {
							flag3 = false;
							let mut num12 = 50 + rng.next_range(0, 3);
							let mut num13 = 43 + rng.next_range(0, 3);
							let mut num14 = 20 + rng.next_range(0, 3);
							let mut num15 = k;
							let mut num16 = k + num14;
							if val2_x < 0.0 {
								num15 = k - num14;
								num16 = k;
							}
							if num5 < 100.0 {
								num12 = (f64::from(num12) * (num5 / 100.0)) as i32;
								num13 = (f64::from(num13) * (num5 / 100.0)) as i32;
								num14 = (f64::from(num14) * (num5 / 100.0)) as i32;
							}
							if num4 < num6 + 5.0 {
								let num17 = (num4 - num6) / 5.0;
								num12 = (f64::from(num12) * num17) as i32;
								num13 = (f64::from(num13) * num17) as i32;
								num14 = (f64::from(num14) * num17) as i32;
							}
							for m in num15..=num16 {
								for n in l..l + num12 {
									if bad_ocean_cave_tiles(world, m, n) {
										break;
									}
									if n > l + num13 {
										if solid_tile(world, m, n)
											&& world
												.tiles
												.get(m, n)
												.is_some_and(|tile| tile.tile_type != NUM2)
										{
											break;
										}
										let tile =
											world.tiles.get_mut(m, n).expect("ocean cave tile");
										tile.tile_type = NUM3;
										tile.active = true;
									} else {
										let tile =
											world.tiles.get_mut(m, n).expect("ocean cave tile");
										tile.tile_type = NUM2;
										tile.active = true;
									}
									if rng.next_range(0, 3) == 0 {
										let tile = world
											.tiles
											.get_mut(m - 1, n)
											.expect("ocean cave tile");
										tile.tile_type = NUM2;
										tile.active = true;
									}
									if rng.next_range(0, 3) == 0 {
										let tile = world
											.tiles
											.get_mut(m + 1, n)
											.expect("ocean cave tile");
										tile.tile_type = NUM2;
										tile.active = true;
									}
								}
							}
						}
					}
				}

				if num11 < num4 * 1.3 + 1.0 && l > j - 10 {
					let tile = world.tiles.get_mut(k, l).expect("ocean cave tile");
					tile.liquid = u8::MAX;
					tile.liquid_type = 0;
				}

				if !flag4 || k != val_x as i32 || !(f64::from(l) > val_y) {
					continue;
				}
				flag4 = false;
				let num18 = 100;
				let num19 = 2;
				for num20 in k - num19..=k + num19 {
					for num21 in l..l + num18 {
						if !bad_ocean_cave_tiles(world, num20, num21) {
							if let Some(tile) = world.tiles.get_mut(num20, num21) {
								tile.liquid = u8::MAX;
								tile.liquid_type = 0;
							}
						}
					}
				}
			}
		}

		val_x += val2_x;
		val_y += val2_y;
		val2_x += rng.next_double() * 0.1 - 0.05;
		val2_y += rng.next_double() * 0.1 - 0.05;

		if flag {
			if val_y > (world_surface * 2.0 + rock_layer) / 3.0
				&& val_y > f64::from(j + 30)
			{
				flag = false;
			}
			val2_y = clamp(val2_y, 0.35, 1.0);
		} else {
			if val_x < f64::from(max_x / 2) {
				if val2_x < 0.5 {
					val2_x += 0.02;
				}
			} else if val2_x > -0.5 {
				val2_x -= 0.02;
			}
			if !flag5 {
				if val2_y < 0.0 {
					val2_y *= 0.95;
				}
				val2_y += 0.04;
			} else if val_y < (world_surface * 4.0 + rock_layer) / 5.0 {
				if val2_y < 0.0 {
					val2_y *= 0.97;
				}
				val2_y += 0.02;
			} else if val2_y > -0.1 {
				val2_y *= 0.99;
				val2_y -= 0.01;
			}
			val2_y = clamp(val2_y, -1.0, 1.0);
		}

		if val_x < f64::from(max_x / 2) {
			val2_x = clamp(val2_x, 0.1, 1.0);
		} else {
			val2_x = clamp(val2_x, -1.0, -0.1);
		}
	}

	world.gen.num_ocean_cave_treasure += 1;
}

#[cfg(test)]
mod tests {
	use super::{bad_ocean_cave_tiles, side_allowed, solid_tile, wall_dungeon, tile_dungeon, World};
	use crate::worldgen;

	#[test]
	fn dungeon_sides_pick_the_matching_ocean() {
		// Left dungeon: only the left ocean cave can run.
		assert!(side_allowed(0, false));
		assert!(!side_allowed(1, false));
		// Right dungeon: only the right ocean cave can run.
		assert!(!side_allowed(0, true));
		assert!(side_allowed(1, true));
	}

	#[test]
	fn dungeon_walls_and_tiles_are_rejected() {
		for wall in [7u16, 8, 9, 94, 95, 96, 97, 98, 99] {
			assert!(wall_dungeon(wall));
		}
		assert!(!wall_dungeon(83));
		for tile_type in [41u16, 43, 44, 677, 678, 679] {
			assert!(tile_dungeon(tile_type));
		}
		assert!(!tile_dungeon(53));
	}

	#[test]
	fn bad_ocean_cave_tiles_flags_dungeon_and_evil() {
		let mut world = worldgen::generate_terrain(1_144_809_147, 4200, 1200);
		let tile = world.tiles.get_mut(100, 100).unwrap();
		tile.tile_type = 41;
		tile.active = true;
		assert!(bad_ocean_cave_tiles(&world, 100, 100));

		let tile = world.tiles.get_mut(100, 100).unwrap();
		tile.tile_type = 1;
		tile.wall = 7;
		assert!(bad_ocean_cave_tiles(&world, 100, 100));

		let tile = world.tiles.get_mut(100, 100).unwrap();
		tile.tile_type = 1;
		tile.wall = 0;
		assert!(!bad_ocean_cave_tiles(&world, 100, 100));

		assert!(bad_ocean_cave_tiles(&world, -1, 0));
	}

	#[test]
	fn solid_tile_respects_active_and_solid_top() {
		let mut world = worldgen::generate_terrain(1_144_809_147, 4200, 1200);
		let tile = world.tiles.get_mut(100, 100).unwrap();
		tile.tile_type = 1;
		tile.active = true;
		assert!(solid_tile(&world, 100, 100));

		world.tiles.get_mut(100, 100).unwrap().active = false;
		assert!(!solid_tile(&world, 100, 100));

		let tile = world.tiles.get_mut(100, 100).unwrap();
		tile.active = true;
		tile.tile_type = 19;
		assert!(!solid_tile(&world, 100, 100));
	}
}
