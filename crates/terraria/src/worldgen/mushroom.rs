//! Pass 20: `GlowingMushroomPatches` (the 21st pass).
//!
//! Ports the inline `GenPassNameID.GlowingMushroomPatches` callback, its
//! `WorldGen.ShroomPatch` helper, and the `WorldGen.SpreadGrass` mud-to-mushroom
//! conversion plus the trailing grass cleanup. Only the normal-seed branches
//! are reachable: `SecretSeed.surfaceIsDesert`, `remixWorldGen`,
//! `SecretSeed.errorWorld`, `notTheBees`, `getGoodWorldGen`,
//! `SecretSeed.dualDungeons` and the other secret-seed variations are off.
//!
//! `TileFrame` never reaches its cosmetic framing during world generation, so
//! `SquareTileFrame` has no RNG draws for the ordinary tiles touched here. No
//! frame-important tile is reachable outside the underground desert, which the
//! biome search avoids.

use super::World;
use crate::utilities::UnifiedRandom;

const MUD: u16 = 59;
const MUSHROOM_GRASS: u16 = 70;
/// `GenVars.maxMushroomBiomes`.
const MAX_MUSHROOM_BIOMES: i32 = 50;

/// `TileID.Sets.CanBeClearedDuringGeneration`.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400
			| 401
			| 397
			| 398
			| 399
			| 404
			| 368
			| 367
			| 41
			| 43
			| 44
			| 481
			| 482
			| 483
			| 226
			| 237
	)
}

/// `TileID.Sets.Ore`, used by the `396`/`397` TileRunner branch.
fn ore(tile_type: i32) -> bool {
	matches!(
		tile_type,
		6 | 7
			| 8
			| 9
			| 22
			| 37
			| 58
			| 107
			| 108
			| 111
			| 166
			| 167
			| 168
			| 169
			| 204
			| 211
			| 221
			| 222
			| 223
	)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn underground_desert_contains(world: &World, x: i32, y: i32) -> bool {
	let gen = &world.gen;
	x >= gen.underground_desert_x
		&& x < gen.underground_desert_x + gen.underground_desert_width
		&& y >= gen.underground_desert_y
		&& y < gen.underground_desert_y + gen.underground_desert_height
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	// `num` mushroom biomes (capped at `maxMushroomBiomes`), each with retries.
	let mut num = f64::from(max_x) / 700.0;
	if num > f64::from(MAX_MUSHROOM_BIOMES) {
		num = f64::from(MAX_MUSHROOM_BIOMES);
	}
	let mut k = 0;
	while f64::from(k) < num {
		let mut attempts = 0;
		let mut flag = true;
		while flag {
			let mut num3 = rng.next_range(
				(f64::from(max_x) * 0.2) as i32,
				(f64::from(max_x) * 0.8) as i32,
			);
			if attempts > max_x / 4 {
				num3 = rng.next_range(
					(f64::from(max_x) * 0.025) as i32,
					(f64::from(max_x) * 0.975) as i32,
				);
			}
			// `SecretSeed.errorWorld` is off, and `remixWorldGen` is false.
			let num4 = rng.next_range(world.main_rock_layer as i32 + 50, max_y - 300);

			flag = false;
			let num5 = 100;
			if !flag {
				'rows: for l in (num3 - num5..num3 + num5).step_by(3) {
					for m in (num4 - num5..num4 + num5).step_by(3) {
						if world.tiles.in_world(l, m, 0) {
							let tile = world.tiles.get(l, m).unwrap();
							if tile.active
								&& matches!(tile.tile_type, 147 | 161 | 162 | 60 | 368 | 367)
							{
								flag = true;
								break 'rows;
							}
							if underground_desert_contains(world, l, m) {
								flag = true;
								break 'rows;
							}
						} else {
							flag = true;
						}
					}
				}
			}
			if !flag {
				for n in 0..world.gen.num_mushroom_biomes {
					let (px, py) = world.gen.mushroom_biomes_position[n as usize];
					let dx = f64::from(px) - f64::from(num3);
					let dy = f64::from(py) - f64::from(num4);
					if (dx * dx + dy * dy).sqrt() < 500.0 {
						flag = true;
					}
				}
			}
			if !flag && world.gen.num_mushroom_biomes < MAX_MUSHROOM_BIOMES {
				shroom_patch(world, rng, num3, num4);
				for _ in 0..5 {
					let i2 = num3 + rng.next_range(-40, 41);
					let j2 = num4 + rng.next_range(-40, 41);
					shroom_patch(world, rng, i2, j2);
				}
				let index = world.gen.num_mushroom_biomes as usize;
				world.gen.mushroom_biomes_position[index] = (num3, num4);
				world.gen.num_mushroom_biomes += 1;
			}
			attempts += 1;
			if attempts > max_x / 2 {
				break;
			}
		}
		k += 1;
	}

	// `SecretSeed.errorWorld` is off: convert exposed mud to mushroom grass.
	let surface = world.main_world_surface as i32;
	for x in 0..max_x {
		for y in surface..max_y {
			if world.tiles.in_world(x, y, 50) && active(world, x, y) {
				spread_grass_moss(world, x, y);
			}
		}
	}

	// Fill one-tile gaps and lone mushroom-grass tiles.
	for x in 0..max_x {
		for y in surface..max_y {
			if active(world, x, y) && tile_type(world, x, y) == MUSHROOM_GRASS {
				for nx in x - 1..=x + 1 {
					for ny in y - 1..=y + 1 {
						if active(world, nx, ny) {
							if !active(world, nx - 1, ny) && !active(world, nx + 1, ny) {
								kill_tile(world, nx, ny);
							} else if !active(world, nx, ny - 1) && !active(world, nx, ny + 1) {
								kill_tile(world, nx, ny);
							}
						} else if active(world, nx - 1, ny) && active(world, nx + 1, ny) {
							place_tile(world, nx, ny, MUD);
							if tile_type(world, nx - 1, y) == MUSHROOM_GRASS {
								set_type(world, nx - 1, y, MUD);
							}
							if tile_type(world, nx + 1, y) == MUSHROOM_GRASS {
								set_type(world, nx + 1, y, MUD);
							}
						} else if active(world, nx, ny - 1) && active(world, nx, ny + 1) {
							place_tile(world, nx, ny, MUD);
							if tile_type(world, nx, y - 1) == MUSHROOM_GRASS {
								set_type(world, nx, y - 1, MUD);
							}
							if tile_type(world, nx, y + 1) == MUSHROOM_GRASS {
								set_type(world, nx, y + 1, MUD);
							}
						}
					}
				}
				if rng.next_below(4) == 0 {
					let nx = x + rng.next_range(-20, 21);
					let ny = y + rng.next_range(-20, 21);
					if world.tiles.in_world(nx, ny, 0) && tile_type(world, nx, ny) == MUD {
						set_type(world, nx, ny, MUSHROOM_GRASS);
					}
				}
			}
		}
	}
}

/// `WorldGen.ShroomPatch(i, j)`.
fn shroom_patch(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut num = f64::from(rng.next_range(80, 100));
	let mut num2 = f64::from(rng.next_range(20, 26));
	let world_scale = f64::from(max_x) / 4200.0;
	num *= world_scale;
	num2 *= world_scale;
	let num4 = num2 - 1.0;

	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j) - num2 * 0.3;
	let mut vel_x = f64::from(rng.next_range(-100, 101)) * 0.005;
	let mut vel_y = f64::from(rng.next_range(-200, -100)) * 0.005;
	let lava_line = world.gen.lava_line;

	while num > 0.0 && num2 > 0.0 {
		num -= f64::from(rng.next_range(0, 3));
		num2 -= 1.0;
		let mut min_x = (val_x - num * 0.5) as i32;
		let mut max_x1 = (val_x + num * 0.5) as i32;
		let mut min_y = (val_y - num * 0.5) as i32;
		let mut max_y1 = (val_y + num * 0.5) as i32;
		if min_x < 0 {
			min_x = 0;
		}
		if max_x1 > max_x {
			max_x1 = max_x;
		}
		if min_y < 0 {
			min_y = 0;
		}
		if max_y1 > max_y {
			max_y1 = max_y;
		}
		let num5 = num * f64::from(rng.next_range(80, 120)) * 0.01;
		for k in min_x..max_x1 {
			for l in min_y..max_y1 {
				let dx = (f64::from(k) - val_x).abs();
				let dy = ((f64::from(l) - val_y) * 2.3).abs();
				let distance = (dx * dx + dy * dy).sqrt();
				// `Tile.lava()` is the liquid-type bit, which `Tile` does not
				// store; `TileRunner` only fills lava below `lavaLine`.
				if distance < num5 * 0.8 && l > lava_line {
					world.tiles.get_mut(k, l).unwrap().liquid = 0;
					world.tiles.get_mut(k, l).unwrap().liquid_type = 0;
				}
				if distance < num5 * 0.2 && f64::from(l) < val_y {
					let tile = world.tiles.get_mut(k, l).unwrap();
					tile.active = false;
					if tile.wall > 0 {
						tile.wall = 80;
					}
				} else if distance < num5 * 0.4 * (0.95 + rng.next_double() * 0.1) {
					let tile = world.tiles.get_mut(k, l).unwrap();
					tile.tile_type = MUD;
					if num2 == num4 && f64::from(l) > val_y {
						tile.active = true;
					}
					if tile.wall > 0 {
						tile.wall = 80;
					}
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		val_x += vel_x;
		vel_x += f64::from(rng.next_range(-100, 110)) * 0.005;
		vel_y -= f64::from(rng.next_range(0, 110)) * 0.005;
		if vel_x > -0.5 && vel_x < 0.5 {
			vel_x = if vel_x < 0.0 { -0.5 } else { 0.5 };
		}
		if vel_x > 0.5 {
			vel_x = 0.5;
		}
		if vel_x < -0.5 {
			vel_x = -0.5;
		}
		if vel_y > 0.5 {
			vel_y = 0.5;
		}
		if vel_y < -0.5 {
			vel_y = -0.5;
		}

		for _ in 0..2 {
			let mut num13 = val_x as i32 + rng.next_range(-20, 20);
			let mut num14 = val_y as i32 + rng.next_range(0, 20);
			while !active(world, num13, num14) && tile_type(world, num13, num14) != MUD {
				num13 = val_x as i32 + rng.next_range(-20, 20);
				num14 = val_y as i32 + rng.next_range(0, 20);
			}
			let strength = rng.next_range(10, 20);
			let steps = rng.next_range(10, 20);
			tile_runner(
				world,
				rng,
				num13,
				num14,
				f64::from(strength),
				steps,
				i32::from(MUD),
			);
		}
	}
}

/// `WorldGen.SpreadGrass(i, j, dirt: 59, grass: 70)` during generation with
/// `repeat: false`. The `grassSpread` recursion is therefore never entered.
fn spread_grass_moss(world: &mut World, i: i32, j: i32) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	{
		let tile = world.tiles.get(i, j).unwrap();
		if !tile.active || tile.tile_type != MUD {
			return;
		}
	}

	let lava_line = world.gen.lava_line;
	let mut flag = true;
	for k in i - 1..=i + 1 {
		for l in j - 1..=j + 1 {
			let tile = world.tiles.get(k, l).unwrap();
			if !tile.active || !world.is_solid(tile.tile_type) {
				flag = false;
			}
			// Lava bit inferred from depth, matching `TileRunner`.
			if tile.liquid > 0 && l > lava_line {
				flag = true;
				break;
			}
		}
	}
	if flag || !can_be_cleared(MUD) {
		return;
	}
	world.tiles.get_mut(i, j).unwrap().tile_type = MUSHROOM_GRASS;
}

/// `WorldGen.KillTile` for the ordinary generated tiles this pass touches.
///
/// `isGeneratingOrLoadingWorld` suppresses item drops, `generatingWorld`
/// suppresses the cosmetic frame pass, and none of the special tile types
/// (chests, tree trunks, fossil, hellstone, ...) are reachable here.
fn kill_tile(world: &mut World, x: i32, y: i32) {
	let Some(tile) = world.tiles.get_mut(x, y) else {
		return;
	};
	if !tile.active {
		return;
	}
	tile.active = false;
	tile.tile_type = 0;
}

/// `WorldGen.PlaceTile(i, j, 59)`: replacing air with mud keeps any liquid.
fn place_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
	let Some(tile) = world.tiles.get_mut(x, y) else {
		return;
	};
	if tile.active {
		return;
	}
	tile.active = true;
	tile.tile_type = tile_type;
}

fn set_type(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.tile_type = tile_type;
	}
}

/// `WorldGen.TileRunner` for `ShroomPatch`: `addTile` is false, `overRide` is
/// true, `mudWall` is false, `noYChange` is true and `speedY` is 2.0.
#[allow(clippy::too_many_arguments)]
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	tile_type: i32,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let water_line = world.gen.water_line;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	// The default draws happen even though the speed override replaces them.
	rng.next_range(-10, 11);
	rng.next_range(-10, 11);
	let mut vel_x = 0.0;
	let vel_y = 2.0;

	// `num3`'s selection draw: the flags that change it are all off.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
		if val_y < 0.0 && num2 > 0.0 && tile_type == i32::from(MUD) {
			num2 = 0.0;
		}
		num = strength * (num2 / f64::from(steps));
		num2 -= 1.0;

		let mut min_x = (val_x - num * 0.5) as i32;
		let mut max_x1 = (val_x + num * 0.5) as i32;
		let mut min_y = (val_y - num * 0.5) as i32;
		let mut max_y1 = (val_y + num * 0.5) as i32;
		if min_x < 1 {
			min_x = 1;
		}
		if max_x1 > max_x - 1 {
			max_x1 = max_x - 1;
		}
		if min_y < 1 {
			min_y = 1;
		}
		if max_y1 > max_y - 1 {
			max_y1 = max_y - 1;
		}

		for k in min_x..max_x1 {
			for l in min_y..max_y1 {
				// The frame-important / ignore-tile tests are false in this
				// region, so C# always reaches the distance draw.
				let limit = strength * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				let in_desert = underground_desert_contains(world, k, l);
				let tile = world.tiles.get_mut(k, l).unwrap();
				let mut keep_type = false;
				if tile.active {
					if !can_be_cleared(tile.tile_type) {
						keep_type = true;
					}
					match tile.tile_type {
						53 => {
							if tile_type == i32::from(MUD) && in_desert {
								keep_type = true;
							}
							if f64::from(l) < world_surface && tile_type != i32::from(MUD) {
								keep_type = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							keep_type = true;
						}
						396 | 397 => {
							keep_type = !ore(tile_type);
						}
						1 => {
							if tile_type == i32::from(MUD)
								&& f64::from(l)
									< world_surface + f64::from(rng.next_range(-50, 50))
							{
								keep_type = true;
							}
						}
						367 | 368 => {
							if tile_type == i32::from(MUD) {
								keep_type = true;
							}
						}
						_ => {}
					}
				}

				if !keep_type {
					tile.tile_type = tile_type as u16;
				}
				if tile_type == i32::from(MUD) && l > water_line && tile.liquid > 0 {
					tile.liquid = 0;
					tile.liquid_type = 0;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `noYChange` is true, so the horizontal drift is the only update.
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{
		can_be_cleared, kill_tile, ore, place_tile, spread_grass_moss,
		underground_desert_contains,
	};
	use crate::worldgen::World;

	fn set(world: &mut World, x: i32, y: i32, tile_type: u16) {
		let tile = world.tiles.get_mut(x, y).unwrap();
		tile.active = true;
		tile.tile_type = tile_type;
	}

	#[test]
	fn desert_bounds_are_half_open() {
		let mut world = World::new(40, 40, 1);
		world.gen.underground_desert_x = 5;
		world.gen.underground_desert_y = 6;
		world.gen.underground_desert_width = 10;
		world.gen.underground_desert_height = 8;

		assert!(!underground_desert_contains(&world, 4, 6));
		assert!(underground_desert_contains(&world, 5, 6));
		assert!(underground_desert_contains(&world, 14, 13));
		assert!(!underground_desert_contains(&world, 15, 13));
		assert!(!underground_desert_contains(&world, 5, 14));
	}

	#[test]
	fn exposed_mud_becomes_mushroom_grass_but_enclosed_stays() {
		let mut world = World::new(40, 40, 1);
		for dx in -1..=1 {
			for dy in -1..=1 {
				set(
					&mut world,
					20 + dx,
					20 + dy,
					if dx == 0 && dy == 0 { 59 } else { 1 },
				);
			}
		}
		spread_grass_moss(&mut world, 20, 20);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 59);

		set(&mut world, 24, 20, 59);
		spread_grass_moss(&mut world, 24, 20);
		assert_eq!(world.tiles.get(24, 20).unwrap().tile_type, 70);
	}

	#[test]
	fn lava_below_the_lava_line_blocks_conversion() {
		let mut world = World::new(40, 40, 1);
		world.gen.lava_line = 10;
		set(&mut world, 20, 20, 59);
		let lava = world.tiles.get_mut(21, 20).unwrap();
		lava.active = false;
		lava.liquid = 255;

		spread_grass_moss(&mut world, 20, 20);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 59);
	}

	#[test]
	fn rolling_cactus_is_not_solid_after_the_desert_pass() {
		let mut world = World::new(40, 40, 1);
		world.solid_484 = false;
		set(&mut world, 20, 20, 59);
		set(&mut world, 21, 20, 484);
		set(&mut world, 19, 20, 1);

		spread_grass_moss(&mut world, 20, 20);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 70);
	}

	#[test]
	fn kill_tile_clears_active_tiles_and_keeps_metadata() {
		let mut world = World::new(20, 20, 1);
		let tile = world.tiles.get_mut(5, 5).unwrap();
		tile.active = true;
		tile.tile_type = 59;
		tile.wall = 15;
		tile.liquid = 3;

		kill_tile(&mut world, 5, 5);
		kill_tile(&mut world, 6, 5);

		let tile = world.tiles.get(5, 5).unwrap();
		assert!(!tile.active);
		assert_eq!(tile.tile_type, 0);
		assert_eq!(tile.wall, 15);
		assert_eq!(tile.liquid, 3);
	}

	#[test]
	fn place_tile_fills_air_only_and_leaves_liquid() {
		let mut world = World::new(20, 20, 1);
		let air = world.tiles.get_mut(5, 5).unwrap();
		air.liquid = 7;
		place_tile(&mut world, 5, 5, 59);
		let tile = world.tiles.get(5, 5).unwrap();
		assert!(tile.active);
		assert_eq!(tile.tile_type, 59);
		assert_eq!(tile.liquid, 7);

		set(&mut world, 6, 5, 1);
		place_tile(&mut world, 6, 5, 59);
		assert_eq!(world.tiles.get(6, 5).unwrap().tile_type, 1);
	}

	#[test]
	fn clearable_and_ore_sets_match_the_oracle() {
		assert!(can_be_cleared(1));
		assert!(!can_be_cleared(404));
		assert!(!can_be_cleared(368));
		assert!(ore(6));
		assert!(!ore(59));
	}
}
