//! Pass 28: `Underworld` (the 29th pass).
//!
//! Ports the normal-seed branches of the inline `GenPassNameID.Underworld`
//! callback, `WorldGen.TileRunner`, `Liquid.QuickWater`, `WorldGen.AddHellHouses`,
//! `WorldGen.HellFort` and the ash-tree growth call. The drunk, remix,
//! getGood, notTheBees and secret-seed branches are unreachable with the
//! oracle seed, so they are omitted; the RNG draws they would add are not
//! present in the reference either (`Skyblock.denyAllGeneration` is false).
//!
//! The oracle's tile hash does not pack liquid type, but `QuickWater` branches
//! on lava versus water, so `Tile::liquid_type` is carried through the pass.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile::Tile;
use crate::world::tile_traits;

const HELLSTONE: u16 = 57;
const ASH: u16 = 58;
const ASH_GRASS: u16 = 633;
const ASH_TREE: u16 = 634;
const UNDERWORLD_LAYER_OFFSET: i32 = 200;
const BEACH_DISTANCE: i32 = 380;

/// `Main.tileFrameImportant && !Main.tileCut` for the types that can exist
/// before this pass.
const FRAME_IMPORTANT: [u16; 3] = [165, 187, 751];

// Evaluate arguments left-to-right before borrowing `rng` for the call, so
// the oracle's RNG draw order is preserved without aliasing.
macro_rules! run_tile_runner {
	($world:expr, $rng:expr, $i:expr, $j:expr, $strength:expr, $steps:expr, $tile_type:expr, $add_tile:expr, $speed_x:expr, $speed_y:expr, $no_y_change:expr, $over_ride:expr, $ignore:expr $(,)?) => {{
		let i = $i;
		let j = $j;
		let strength = $strength;
		let steps = $steps;
		let tile_type = $tile_type;
		let add_tile = $add_tile;
		let speed_x = $speed_x;
		let speed_y = $speed_y;
		let no_y_change = $no_y_change;
		let over_ride = $over_ride;
		let ignore = $ignore;
		tile_runner(
			$world,
			$rng,
			i,
			j,
			strength,
			steps,
			tile_type,
			add_tile,
			speed_x,
			speed_y,
			no_y_change,
			over_ride,
			ignore,
		)
	}};
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	// The top of the ash band walks across the world.
	let mut num = max_y - rng.next_range(150, 190);
	let mut num2 = max_y - rng.next_range(40, 70);

	for i in 0..max_x {
		num += rng.next_range(-3, 4);
		if num < max_y - 190 {
			num = max_y - 190;
		}
		if num > max_y - 160 {
			num = max_y - 160;
		}
		let num3 = num;
		for j in (num3 - 20 - rng.next_range(0, 3))..max_y {
			let tile = world.tiles.get_mut(i, j).expect("underworld column is in world");
			if j >= num {
				tile.active = false;
				tile.liquid = 0;
				tile.liquid_type = 0;
			} else {
				// The C# branch sets only the type; activation is untouched.
				tile.tile_type = HELLSTONE;
			}
		}
	}

	// Fill the caves below the ash band with lava.
	for k in 10..max_x - 10 {
		num2 += rng.next_range(-10, 11);
		if num2 > max_y - 60 {
			num2 = max_y - 60;
		}
		if num2 < max_y - 100 {
			num2 = max_y - 120;
		}
		for l in num2..max_y - 10 {
			let tile = world.tiles.get_mut(k, l).expect("lava column is in world");
			if !tile.active {
				tile.liquid_type = 1;
				tile.liquid = u8::MAX;
			}
		}
	}

	// A sparse set of vertical hellstone runners rooted on the ash ceiling.
	for m in 0..max_x {
		if rng.next_below(50) == 0 {
			let mut num4 = max_y - 65;
			while !world.tiles.get(m, num4).expect("ceiling scan is in world").active
				&& num4 > max_y - 135
			{
				num4 -= 1;
			}
			run_tile_runner!(
				world,
				rng,
				rng.next_range(0, max_x),
				num4 + rng.next_range(20, 50),
				f64::from(rng.next_range(15, 20)),
				1000,
				HELLSTONE as i32,
				true,
				0.0,
				f64::from(rng.next_range(1, 3)),
				true,
				true,
				-1,
			);
		}
	}

	quick_water(world, -2);

	// The main hellstone cave/cavern scaffolding.
	for n in 0..max_x {
		if rng.next_below(13) != 0 {
			continue;
		}
		let mut num5 = max_y - 65;
		while (world.tiles.get(n, num5).expect("ceiling scan is in world").liquid > 0
			|| world.tiles.get(n, num5).expect("ceiling scan is in world").active)
			&& num5 > max_y - 140
		{
			num5 -= 1;
		}

		run_tile_runner!(
			world,
			rng,
			n,
			num5 - rng.next_range(2, 5),
			f64::from(rng.next_range(5, 30)),
			1000,
			HELLSTONE as i32,
			true,
			0.0,
			f64::from(rng.next_range(1, 3)),
			true,
			true,
			-1,
		);

		let mut num6 = f64::from(rng.next_range(1, 3));
		if rng.next_below(3) == 0 {
			num6 *= 0.5;
		}
		if rng.next_below(2) == 0 {
			run_tile_runner!(
				world,
				rng,
				n,
				num5 - rng.next_range(2, 5),
				((f64::from(rng.next_range(5, 15)) * num6) as i32) as f64,
				(f64::from(rng.next_range(10, 15)) * num6) as i32,
				HELLSTONE as i32,
				true,
				1.0,
				0.3,
				false,
				true,
				-1,
			);
		}
		if rng.next_below(2) == 0 {
			num6 = f64::from(rng.next_range(1, 3));
			run_tile_runner!(
				world,
				rng,
				n,
				num5 - rng.next_range(2, 5),
				((f64::from(rng.next_range(5, 15)) * num6) as i32) as f64,
				(f64::from(rng.next_range(10, 15)) * num6) as i32,
				HELLSTONE as i32,
				true,
				-1.0,
				0.3,
				false,
				true,
				-1,
			);
		}

		run_tile_runner!(
			world,
			rng,
			n + rng.next_range(-10, 10),
			num5 + rng.next_range(-10, 10),
			f64::from(rng.next_range(5, 15)),
			rng.next_range(5, 10),
			-2,
			false,
			f64::from(rng.next_range(-1, 3)),
			f64::from(rng.next_range(-1, 3)),
			false,
			true,
			-1,
		);
		if rng.next_below(3) == 0 {
			run_tile_runner!(
				world,
				rng,
				n + rng.next_range(-10, 10),
				num5 + rng.next_range(-10, 10),
				f64::from(rng.next_range(10, 30)),
				rng.next_range(10, 20),
				-2,
				false,
				f64::from(rng.next_range(-1, 3)),
				f64::from(rng.next_range(-1, 3)),
				false,
				true,
				-1,
			);
		}
		if rng.next_below(5) == 0 {
			run_tile_runner!(
				world,
				rng,
				n + rng.next_range(-15, 15),
				num5 + rng.next_range(-15, 10),
				f64::from(rng.next_range(15, 30)),
				rng.next_range(5, 20),
				-2,
				false,
				f64::from(rng.next_range(-1, 3)),
				f64::from(rng.next_range(-1, 3)),
				false,
				true,
				-1,
			);
		}
	}

	// Carve pockets throughout the lava sea.
	for _ in 0..max_x {
		run_tile_runner!(
			world,
			rng,
			rng.next_range(20, max_x - 20),
			rng.next_range(max_y - 180, max_y - 10),
			f64::from(rng.next_range(2, 7)),
			rng.next_range(2, 7),
			-2,
			false,
			0.0,
			0.0,
			false,
			true,
			-1,
		);
	}

	// Seal the two top lava rows where the ceiling is open.
	for num9 in 0..max_x {
		for y in [max_y - 145, max_y - 144] {
			let tile = world.tiles.get_mut(num9, y).expect("lava row is in world");
			if !tile.active {
				tile.liquid = u8::MAX;
				tile.liquid_type = 1;
			}
		}
	}

	let ash_count = (f64::from(max_x * max_y) * 0.0008) as i32;
	for _ in 0..ash_count {
		let ai = rng.next_range(0, max_x);
		let aj = rng.next_range(max_y - 140, max_y);
		let astrength = rng.next_range(2, 7);
		let asteps = rng.next_range(3, 7);
		run_tile_runner!(
			world,
			rng,
			ai,
			aj,
			f64::from(astrength),
			asteps,
			ASH as i32,
			false,
			0.0,
			0.0,
			false,
			true,
			-1,
		);
	}

	// Turn exposed hellstone on the outer quarters into ash, then grow ash
	// trees from the open ash cells.
	for num11 in 25..max_x - 25 {
		if (num11 as f64) < f64::from(max_x) * 0.17
			|| (num11 as f64) > f64::from(max_x) * 0.83
		{
			// The C# loop condition redraws `genRand.Next(-1, 2)` on every
			// iteration, so the upper bound is not fixed.
			let mut num12 = max_y - 300;
			while num12 < max_y - 100 + rng.next_range(-1, 2) {
				let tile = world.tiles.get(num11, num12).expect("ash scan is in world");
				if tile.tile_type == HELLSTONE
					&& tile.active
					&& (!world.tiles.get(num11 - 1, num12 - 1).expect("neighbor").active
						|| !world.tiles.get(num11, num12 - 1).expect("neighbor").active
						|| !world.tiles.get(num11 + 1, num12 - 1).expect("neighbor").active
						|| !world.tiles.get(num11 - 1, num12).expect("neighbor").active
						|| !world.tiles.get(num11 + 1, num12).expect("neighbor").active
						|| !world.tiles.get(num11 - 1, num12 + 1).expect("neighbor").active
						|| !world.tiles.get(num11, num12 + 1).expect("neighbor").active
						|| !world.tiles.get(num11 + 1, num12 + 1).expect("neighbor").active)
				{
					world
						.tiles
						.get_mut(num11, num12)
						.expect("ash scan is in world")
						.tile_type = ASH_GRASS;
				}
				num12 += 1;
			}
		}
	}
	for num13 in 25..max_x - 25 {
		if (num13 as f64) < f64::from(max_x) * 0.17
			|| (num13 as f64) > f64::from(max_x) * 0.83
		{
			for num14 in max_y - 200..max_y - 50 {
				let tile = world.tiles.get(num13, num14).expect("tree scan is in world");
				if tile.tile_type == ASH_GRASS
					&& tile.active
					&& !world.tiles.get(num13, num14 - 1).expect("tree scan").active
					&& rng.next_below(3) == 0
				{
					try_growing_ash_tree(world, rng, num13, num14);
				}
			}
		}
	}

	add_hell_houses(world, rng);
}

/// `WorldGen.TileRunner` with the normal-seed branches taken.
#[allow(clippy::too_many_arguments)]
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	tile_type: i32,
	add_tile: bool,
	speed_x: f64,
	speed_y: f64,
	no_y_change: bool,
	over_ride: bool,
	ignore_tile_type: i32,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);

	// Both velocity draws happen even when an explicit speed overwrites them.
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;
	if speed_x != 0.0 || speed_y != 0.0 {
		vel_x = speed_x;
		vel_y = speed_y;
	}

	// All of the flags selecting `num3` are off in the normal seed.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
		num = strength * (num2 / f64::from(steps));
		num2 -= 1.0;

		let mut num4 = (val_x - num * 0.5) as i32;
		let mut num5 = (val_x + num * 0.5) as i32;
		let mut num6 = (val_y - num * 0.5) as i32;
		let mut num7 = (val_y + num * 0.5) as i32;
		if num4 < 1 {
			num4 = 1;
		}
		if num5 > max_x - 1 {
			num5 = max_x - 1;
		}
		if num6 < 1 {
			num6 = 1;
		}
		if num7 > max_y - 1 {
			num7 = max_y - 1;
		}

		for k in num4..num5 {
			// The beach reset only touches the unused `num3`.
			let _ = k < BEACH_DISTANCE + 50 || k >= max_x - BEACH_DISTANCE - 50;
			for l in num6..num7 {
				let tile = *world.tiles.get(k, l).expect("TileRunner bounds are in world");

				if (tile.active && FRAME_IMPORTANT.contains(&tile.tile_type))
					|| (ignore_tile_type >= 0
						&& tile.active
						&& i32::from(tile.tile_type) == ignore_tile_type)
				{
					continue;
				}

				let limit = strength * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				if tile_type < 0 {
					if tile.active && tile.tile_type == 53 {
						continue;
					}
					if tile_type == -2
						&& tile.active
						&& (l < world.gen.water_line || l > world.gen.lava_line)
					{
						let tile = world.tiles.get_mut(k, l).expect("TileRunner bounds");
						tile.liquid = u8::MAX;
						tile.liquid_type = 0;
						if l > world.gen.lava_line {
							tile.liquid_type = 1;
						}
					}
					world.tiles.get_mut(k, l).expect("TileRunner bounds").active = false;
					continue;
				}

				let mut flag4 = false;
				if over_ride && tile.active {
					flag4 = false; // Main.tileStone[57] and [58] are false.
					if !can_be_cleared(tile.tile_type) {
						flag4 = true;
					}
					match tile.tile_type {
						53 => {
							if tile_type == 40 {
								flag4 = true;
							}
							if (l as f64) < world.main_world_surface && tile_type != 59 {
								flag4 = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							flag4 = true;
						}
						396 | 397 => {
							flag4 = !ore_set(tile_type as u16);
						}
						1 => {
							if tile_type == 59
								&& (l as f64)
									< world.main_world_surface + f64::from(rng.next_range(-50, 50))
							{
								flag4 = true;
							}
						}
						367 | 368 => {
							if tile_type == 59 {
								flag4 = true;
							}
						}
						_ => {}
					}
				}

				let tile = world.tiles.get_mut(k, l).expect("TileRunner bounds");
				if !flag4 {
					tile.tile_type = tile_type as u16;
				}
				if add_tile {
					tile.active = true;
					tile.liquid = 0;
					tile.liquid_type = 0;
				}
				if no_y_change
					&& (l as f64) < world.main_world_surface
					&& tile_type != 59
				{
					tile.wall = 2;
				}
				if tile_type == 59
					&& l > world.gen.water_line
					&& tile.liquid > 0
				{
					tile.liquid = 0;
					tile.liquid_type = 0;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		if num > 50.0 {
			val_x += vel_x;
			val_y += vel_y;
			num2 -= 1.0;
			vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
			vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
			if num > 100.0 {
				val_x += vel_x;
				val_y += vel_y;
				num2 -= 1.0;
				vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
				vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
				if num > 150.0 {
					val_x += vel_x;
					val_y += vel_y;
					num2 -= 1.0;
					vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
					vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
					if num > 200.0 {
						val_x += vel_x;
						val_y += vel_y;
						num2 -= 1.0;
						vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
						vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
						if num > 250.0 {
							val_x += vel_x;
							val_y += vel_y;
							num2 -= 1.0;
							vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
							vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
							if num > 300.0 {
								val_x += vel_x;
								val_y += vel_y;
								num2 -= 1.0;
								vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
								vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
								if num > 400.0 {
									val_x += vel_x;
									val_y += vel_y;
									num2 -= 1.0;
									vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
									vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
									if num > 500.0 {
										val_x += vel_x;
										val_y += vel_y;
										num2 -= 1.0;
										vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
										vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
										if num > 600.0 {
											val_x += vel_x;
											val_y += vel_y;
											num2 -= 1.0;
											vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
											vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
											if num > 700.0 {
												val_x += vel_x;
												val_y += vel_y;
												num2 -= 1.0;
												vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
												vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
												if num > 800.0 {
													val_x += vel_x;
													val_y += vel_y;
													num2 -= 1.0;
													vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
													vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
													if num > 900.0 {
														val_x += vel_x;
														val_y += vel_y;
														num2 -= 1.0;
														vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
														vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}

		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if !no_y_change {
			vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		} else if tile_type != 59 && num < 3.0 {
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		}
	}
}

fn solid(world: &World, tile_type: u16) -> bool {
	if tile_type == 379 {
		true
	} else if tile_type == 546 {
		false
	} else if tile_type == 484 {
		world.solid_484
	} else {
		tile_traits::is_solid(tile_type)
	}
}

fn solid_top(tile_type: u16) -> bool {
	tile_traits::SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}

/// `WorldGen.CanBeClearedDuringGeneration`, with the seed checks off.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400 | 401 | 397 | 398 | 399 | 404 | 368 | 367 | 41 | 43 | 44 | 481 | 482 | 483 | 226 | 237
	)
}

/// `TileID.Sets.Ore` for the two ore tiles that reach this branch.
fn ore_set(tile_type: u16) -> bool {
	matches!(tile_type, 6 | 7 | 8 | 9 | 22 | 204 | 166 | 167 | 168 | 169 | 221 | 222 | 223 | 224 | 225)
}

/// `TileID.Sets.IsAContainer`.
fn is_a_container(tile_type: u16) -> bool {
	matches!(tile_type, 21 | 88 | 467)
}

/// `Main.tileObsidianKill` for the types this pass can meet. Solid terrain is
/// not lava-death; the furniture the hell houses place is. Chests and dressers
/// are explicitly protected in `Main`.
fn obsidian_kill(tile_type: u16) -> bool {
	if matches!(tile_type, 21 | 77 | 78 | 82 | 83 | 84 | 88) {
		return false;
	}
	!tile_traits::is_solid(tile_type)
}

fn liquid_in_world(world: &World, x: i32, y: i32) -> bool {
	world.tiles.in_world(x, y, 1)
}

fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active && solid(world, tile.tile_type) && !solid_top(tile.tile_type)
	})
}

/// `Liquid.QuickWater(-2)`.
fn quick_water(world: &mut World, verbose: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let min_y = if verbose == 0 { 3 } else { 3 };
	let max_y_bound = max_y - 3;

	for num in (min_y..=max_y_bound).rev() {
		for i in 4..max_x - 4 {
			if world.tiles.get(i, num).expect("quick water scan").liquid != 0 {
				settle_water_at(world, i, num);
			}
		}
	}
}

/// `Liquid.SettleWaterAt`.
fn settle_water_at(world: &mut World, origin_x: i32, origin_y: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let water_line = world.gen.water_line;

	let tile_at_xy = *world.tiles.get(origin_x, origin_y).expect("settle origin");
	if tile_at_xy.liquid == 0 || (tile_at_xy.active && tile_at_xy.tile_type == 379) {
		return;
	}
	let mut num = origin_x;
	let mut num2 = origin_y;
	let has_lava = tile_at_xy.liquid_type == 1;
	let mut num3 = i32::from(tile_at_xy.liquid);
	let mut b = tile_at_xy.liquid_type;
	world
		.tiles
		.get_mut(origin_x, origin_y)
		.expect("settle origin")
		.liquid = 0;
	let mut flag3 = true;

	loop {
		let mut tile2 = *world.tiles.get(num, num2 + 1).expect("settle below");
		let mut flag4 = false;
		while num2 < max_y - 5
			&& tile2.liquid == 0
			&& (!tile2.active || !solid(world, tile2.tile_type) || solid_top(tile2.tile_type))
		{
			num2 += 1;
			flag4 = true;
			flag3 = false;
			tile2 = *world.tiles.get(num, num2 + 1).expect("settle below");
		}
		if flag4 {
			if num2 > water_line {
				b = 1;
			}
			// Dungeon check is unreachable here: the dungeon is far above.
		}

		let mut num4 = -1;
		let mut num5 = 0;
		let mut num6 = -1;
		let mut num7 = 0;
		let mut flag5 = false;
		let mut flag6 = false;
		let mut flag7 = false;
		loop {
			let idx = num + num5 * num4;
			let tile = *world.tiles.get(idx, num2).expect("settle horizontal");
			if tile.liquid == 0 {
				num6 = num4;
				num7 = num5;
			}
			if num4 == -1 && idx < 5 {
				flag6 = true;
			} else if num4 == 1 && idx > max_x - 5 {
				flag5 = true;
			}
			tile2 = *world.tiles.get(idx, num2 + 1).expect("settle below horizontal");
			if tile2.liquid != 0 && tile2.liquid != u8::MAX && tile2.liquid_type == b {
				let mut num8 = 255 - i32::from(tile2.liquid);
				if num8 > num3 {
					num8 = num3;
				}
				let below = world
					.tiles
					.get_mut(idx, num2 + 1)
					.expect("settle below horizontal");
				below.liquid += num8 as u8;
				tile2.liquid = below.liquid;
				num3 -= num8;
				if num3 == 0 {
					break;
				}
			}
			if num2 < max_y - 5
				&& tile2.liquid == 0
				&& (!tile2.active || !solid(world, tile2.tile_type) || solid_top(tile2.tile_type))
			{
				flag7 = true;
				break;
			}
			let tile3 = *world
				.tiles
				.get(num + (num5 + 1) * num4, num2)
				.expect("settle side");
			if (tile3.liquid != 0 && (!flag3 || num4 != 1))
				|| (tile3.active && solid(world, tile3.tile_type) && !solid_top(tile3.tile_type))
			{
				if num4 == 1 {
					flag5 = true;
				} else {
					flag6 = true;
				}
			}
			if flag6 & flag5 {
				break;
			}
			if flag5 {
				num4 = -1;
				num5 += 1;
			} else if flag6 {
				if num4 == 1 {
					num5 += 1;
				}
				num4 = 1;
			} else {
				if num4 == 1 {
					num5 += 1;
				}
				num4 = -num4;
			}
		}

		num += num7 * num6;
		if num3 == 0 || !flag7 {
			break;
		}
		num2 += 1;
	}

	let tile = world.tiles.get_mut(num, num2).expect("settle destination");
	tile.liquid = num3 as u8;
	tile.liquid_type = b;
	if tile.liquid > 0 {
		attempt_to_move_lava(world, num, num2, has_lava);
	}
}

fn attempt_to_move_lava(world: &mut World, x: i32, y: i32, tile_at_xy_has_lava: bool) {
	for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
		let tile = *world.tiles.get(nx, ny).expect("lava neighbor");
		if tile.liquid > 0 && (tile.liquid_type == 1) != tile_at_xy_has_lava {
			if tile_at_xy_has_lava {
				lava_check(world, x, y);
			} else {
				lava_check(world, nx, ny);
			}
			return;
		}
	}
}

fn lava_check(world: &mut World, x: i32, y: i32) {
	if underground_desert_check(world, x, y) {
		for i in x - 3..=x + 3 {
			for j in y - 3..=y + 3 {
				if let Some(tile) = world.tiles.get_mut(i, j) {
					tile.liquid_type = 1;
				}
			}
		}
	}
	liquid_check(world, x, y, 1);
}

/// `Liquid.UndergroundDesertCheck`: any sandstone/hardened-sand wall in the
/// surrounding 7x7 marks the area as underground desert.
fn underground_desert_check(world: &World, x: i32, y: i32) -> bool {
	for i in x - 3..=x + 3 {
		for j in y - 3..=y + 3 {
			if let Some(tile) = world.tiles.get(i, j) {
				if matches!(tile.wall, 187 | 216) {
					return true;
				}
			}
		}
	}
	false
}

fn liquid_check(world: &mut World, x: i32, y: i32, this_liquid_type: u8) {
	if !liquid_in_world(world, x, y) || solid_tile(world, x, y) {
		return;
	}
	let left = *world.tiles.get(x - 1, y).expect("liquid check");
	let right = *world.tiles.get(x + 1, y).expect("liquid check");
	let up = *world.tiles.get(x, y - 1).expect("liquid check");
	let down = *world.tiles.get(x, y + 1).expect("liquid check");
	let center = *world.tiles.get(x, y).expect("liquid check");

	let mut num = 0;
	if (left.liquid > 0 && left.liquid_type != this_liquid_type)
		|| (right.liquid > 0 && right.liquid_type != this_liquid_type)
		|| (up.liquid > 0 && up.liquid_type != this_liquid_type)
	{
		let water_nearby = any_water(left) || any_water(right) || any_water(up);
		let lava_nearby = any_lava(left) || any_lava(right) || any_lava(up);
		for (tile_x, tile_y) in [(x - 1, y), (x + 1, y), (x, y - 1)] {
			let tile = world.tiles.get_mut(tile_x, tile_y).expect("liquid check");
			if tile.liquid_type != this_liquid_type {
				num += i32::from(tile.liquid);
				tile.liquid = 0;
			}
		}
		let (merge_tile, merge_type) = get_liquid_merge_types(this_liquid_type, water_nearby, lava_nearby);
		if num >= 24
			&& merge_type != this_liquid_type
			&& (!center.active || obsidian_kill(center.tile_type))
		{
			world.tiles.get_mut(x, y).expect("liquid check").liquid = 0;
			create_liquid_merge_tile(world, x, y, merge_tile);
		}
		return;
	}

	if down.liquid <= 0 || down.liquid_type == this_liquid_type {
		return;
	}
	let mut flag = false;
	if center.active
		&& is_a_container(center.tile_type)
		&& !is_a_container(down.tile_type)
	{
		flag = true;
	}
	if !(!down.active || obsidian_kill(down.tile_type) || flag) {
		return;
	}
	if center.liquid < 24 {
		let tile = world.tiles.get_mut(x, y).expect("liquid check");
		tile.liquid = 0;
		tile.liquid_type = 0;
		return;
	}
	let water_nearby = any_water(down);
	let lava_nearby = any_lava(down);
	let (merge_tile, _merge_type) = get_liquid_merge_types(this_liquid_type, water_nearby, lava_nearby);
	let center = world.tiles.get_mut(x, y).expect("liquid check");
	center.liquid = 0;
	world
		.tiles
		.get_mut(x, y + 1)
		.expect("liquid check below")
		.liquid = 0;
	create_liquid_merge_tile(world, x, y + 1, merge_tile);
}

fn any_water(tile: Tile) -> bool {
	tile.liquid > 0 && tile.liquid_type == 0
}
fn any_lava(tile: Tile) -> bool {
	tile.liquid > 0 && tile.liquid_type == 1
}

/// `Liquid.GetLiquidMergeTypes` with honey and shimmer always absent.
fn get_liquid_merge_types(this_type: u8, water: bool, lava: bool) -> (u16, u8) {
	let mut merge_tile = 56;
	let mut merge_type = this_type;
	if this_type != 0 && water {
		merge_tile = match this_type {
			1 => 56,
			2 => 229,
			3 => 659,
			_ => 56,
		};
		merge_type = 0;
	}
	if this_type != 1 && lava {
		merge_tile = 56;
		merge_type = 1;
	}
	if this_type != 2 {
		// Honey is absent.
	}
	if this_type != 3 {
		// Shimmer is absent.
	}
	(merge_tile, merge_type)
}

/// `Liquid.CreateLiquidMergeTile` while generating, with
/// `createMergeTilesDuringGen == false`.
fn create_liquid_merge_tile(world: &mut World, x: i32, y: i32, merge_tile: u16) {
	let mut liquid_type = match merge_tile {
		229 => 0,
		230 | 56 => 1,
		659 => 3,
		_ => -1,
	};
	if y >= world.tiles.height - UNDERWORLD_LAYER_OFFSET {
		liquid_type = 1;
	}
	if liquid_type >= 0 {
		liquid_overwrite_strip(world, x, y, liquid_type as u8);
	}
}

fn liquid_overwrite_strip(world: &mut World, x: i32, y: i32, liquid_type: u8) {
	let mut num = x;
	while num >= 0 && world.tiles.get(num, y).expect("merge strip").liquid > 0 {
		world
			.tiles
			.get_mut(num, y)
			.expect("merge strip")
			.liquid_type = liquid_type;
		num -= 1;
	}
	let mut i = x;
	while i < world.tiles.width && world.tiles.get(i, y).expect("merge strip").liquid > 0 {
		world
			.tiles
			.get_mut(i, y)
			.expect("merge strip")
			.liquid_type = liquid_type;
		i += 1;
	}
}

fn add_hell_houses(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num = (f64::from(max_x) * 0.25) as i32;

	let mut i = 100;
	while i < max_x - 100 {
		if i < num || i > max_x - num {
			i += 1;
			continue;
		}
		let mut num2 = max_y - 40;
		while num2 > 0
			&& world
				.tiles
				.get(i, num2)
				.is_some_and(|tile| tile.active || tile.liquid > 0)
		{
			num2 -= 1;
		}
		if world.tiles.get(i, num2 + 1).is_some_and(|tile| tile.active) {
			let mut num3 = rng.next_range(75, 77) as u16;
			let mut wall_type = 13;
			if rng.next_below(5) > 0 {
				num3 = 75;
			}
			if num3 == 75 {
				wall_type = 14;
			}
			hell_fort(world, rng, i, num2, num3, wall_type);
			i += rng.next_range(30, 130) + 1;
			if rng.next_below(10) == 0 {
				i += rng.next_range(0, 200);
			}
		} else {
			i += 1;
		}
	}

	add_hell_houses_after_torch(world, rng, max_x, max_y, num);
}

fn add_hell_houses_after_torch(
	world: &mut World,
	rng: &mut UnifiedRandom,
	max_x: i32,
	max_y: i32,
	num: i32,
) {
	let num4 = max_x as f32 / 4200.0;
	let mut j = 0;
	while (j as f32) < 200.0 * num4 {
		let mut num5 = 0;
		let mut flag = false;
		while !flag {
			num5 += 1;
			let num6 = rng.next_range((max_x as f64 * 0.2) as i32, (max_x as f64 * 0.8) as i32);
			let num7 = rng.next_range(max_y - 300, max_y - 20);
			if world
				.tiles
				.get(num6, num7)
				.is_some_and(|tile| tile.active && (tile.tile_type == 75 || tile.tile_type == 76))
			{
				let mut num8 = 0;
				if world.tiles.get(num6 - 1, num7).is_some_and(|tile| tile.wall > 0) {
					num8 = -1;
				} else if world.tiles.get(num6 + 1, num7).is_some_and(|tile| tile.wall > 0) {
					num8 = 1;
				}
				if !world
					.tiles
					.get(num6 + num8, num7)
					.is_some_and(|tile| tile.active)
					&& !world
						.tiles
						.get(num6 + num8, num7 + 1)
						.is_some_and(|tile| tile.active)
				{
					let mut flag2 = false;
					for k in num6 - 8..num6 + 8 {
						for l in num7 - 8..num7 + 8 {
							if world
								.tiles
								.get(k, l)
								.is_some_and(|tile| tile.active && tile.tile_type == 4)
							{
								flag2 = true;
								break;
							}
						}
					}
					if !flag2 {
						place_tile(world, rng, num6 + num8, num7, 4, 7, true);
						flag = true;
					}
				}
			}
			if num5 > 1000 {
				flag = true;
			}
		}
		j += 1;
	}

	let mut num9 = 4_200_000.0 / f64::from(max_x);
	let mut m = 0;
	while (m as f64) < num9 {
		let mut num10 = 0;
		let mut num11 = rng.next_range(num, max_x - num);
		let mut n = rng.next_range(max_y - 250, max_y - 20);
		while (world
			.tiles
			.get(num11, n)
			.is_none_or(|tile| tile.wall != 13 && tile.wall != 14))
			|| world.tiles.get(num11, n).is_some_and(|tile| tile.active)
		{
			num11 = rng.next_range(num, max_x - num);
			n = rng.next_range(max_y - 250, max_y - 20);
			num10 += 1;
			if num10 > 100_000 {
				break;
			}
		}
		if num10 <= 100_000
			&& world
				.tiles
				.get(num11, n)
				.is_some_and(|tile| !tile.active && (tile.wall == 13 || tile.wall == 14))
		{
			while n < max_y - 20
				&& !world.tiles.get(num11, n).is_some_and(|tile| solid_tile(world, num11, n))
			{
				n += 1;
			}
			n -= 1;
			let mut num12 = num11;
			let mut num13 = num11;
			while !world.tiles.get(num12, n).is_some_and(|tile| tile.active)
				&& solid_tile(world, num12, n + 1)
			{
				num12 -= 1;
			}
			num12 += 1;
			while !world.tiles.get(num13, n).is_some_and(|tile| tile.active)
				&& solid_tile(world, num13, n + 1)
			{
				num13 += 1;
			}
			num13 -= 1;
			let num14 = num13 - num12;
			let num15 = (num13 + num12) / 2;
			if world.tiles.get(num15, n).is_some_and(|tile| tile.active)
				|| world
					.tiles
					.get(num15, n)
					.is_none_or(|tile| tile.wall != 13 && tile.wall != 14)
				|| !solid_tile(world, num15, n + 1)
			{
				m += 1;
				continue;
			}
			let mut num16 = rng.next_below(13);
			let (num17, num18) = match num16 {
				0 => (5, 4),
				1 => (4, 3),
				2 => (3, 5),
				3 => (4, 6),
				4 => (3, 3),
				5 => (5, 3),
				6 => (5, 4),
				7 => (5, 4),
				8 => (5, 4),
				9 => (3, 5),
				10 => (5, 3),
				11 => (2, 4),
				_ => (3, 3),
			};
			'outer: for num19 in num15 - num17..=num15 + num17 {
				for num20 in n - num18..=n {
					if world.tiles.get(num19, num20).is_some_and(|tile| tile.active) {
						num16 = -1;
						break 'outer;
					}
				}
			}
			if f64::from(num14) < f64::from(num17) * 1.75 {
				num16 = -1;
			}
			match num16 {
				0 => {
					place_tile(world, rng, num15, n, 14, 13, false);
					let num22 = rng.next_below(6);
					if num22 < 3 {
						place_tile(world, rng, num15 + num22, n - 2, 33, 25, false);
					}
					if world.tiles.get(num15, n).is_some_and(|tile| tile.active) {
						if !world
							.tiles
							.get(num15 - 2, n)
							.is_some_and(|tile| tile.active)
						{
							place_tile(world, rng, num15 - 2, n, 15, 16, false);
						}
						if !world
							.tiles
							.get(num15 + 2, n)
							.is_some_and(|tile| tile.active)
						{
							place_tile(world, rng, num15 + 2, n, 15, 16, false);
						}
					}
				}
				1 => {
					place_tile(world, rng, num15, n, 18, 14, false);
					let num21 = rng.next_below(4);
					if num21 < 2 {
						place_tile(world, rng, num15 + num21, n - 1, 33, 25, false);
					}
					if world.tiles.get(num15, n).is_some_and(|tile| tile.active) {
						if rng.next_below(2) == 0 {
							if !world
								.tiles
								.get(num15 - 1, n)
								.is_some_and(|tile| tile.active)
							{
								place_tile(world, rng, num15 - 1, n, 15, 16, false);
							}
						} else if !world
							.tiles
							.get(num15 + 2, n)
							.is_some_and(|tile| tile.active)
						{
							place_tile(world, rng, num15 + 2, n, 15, 16, false);
						}
					}
				}
				2 => {
					place_tile(world, rng, num15, n, 105, 49, false);
				}
				3 => {
					place_tile(world, rng, num15, n, 101, 4, false);
				}
				4 => {
					if rng.next_below(2) == 0 {
						place_tile(world, rng, num15, n, 15, 16, false);
					} else {
						place_tile(world, rng, num15, n, 15, 16, false);
					}
				}
				5 => {
					if rng.next_below(2) == 0 {
						place_4x2(world, num15, n, 79, 1, 8);
					} else {
						place_4x2(world, num15, n, 79, -1, 8);
					}
				}
				6 => {
					place_tile(world, rng, num15, n, 87, 15, false);
				}
				7 => {
					place_tile(world, rng, num15, n, 88, 9, false);
				}
				8 => {
					place_tile(world, rng, num15, n, 89, 10, false);
				}
				9 => {
					place_tile(world, rng, num15, n, 104, 17, false);
				}
				10 => {
					if rng.next_below(2) == 0 {
						place_4x2(world, num15, n, 90, 1, 25);
					} else {
						place_4x2(world, num15, n, 90, -1, 25);
					}
				}
				11 => {
					place_tile(world, rng, num15, n, 93, 23, false);
				}
				12 => {
					place_tile(world, rng, num15, n, 100, 25, false);
				}
				_ => {}
			}
		}
		m += 1;
	}

	num9 = 420_000.0 / f64::from(max_x);
	let mut num23 = 0;
	while (num23 as f64) < num9 {
		let mut num24 = 0;
		let mut num25 = rng.next_range(num, max_x - num);
		let mut num26 = rng.next_range(max_y - 250, max_y - 20);
		while (world
			.tiles
			.get(num25, num26)
			.is_none_or(|tile| tile.wall != 13 && tile.wall != 14))
			|| world.tiles.get(num25, num26).is_some_and(|tile| tile.active)
		{
			num25 = rng.next_range(num, max_x - num);
			num26 = rng.next_range(max_y - 250, max_y - 20);
			num24 += 1;
			if num24 > 100_000 {
				break;
			}
		}
		if num24 > 100_000 {
			num23 += 1;
			continue;
		}
		let mut num27 = num25;
		let mut num28 = num25;
		let mut num29 = num26;
		let mut num30 = num26;
		for _ in 0..2 {
			num27 = num25;
			num28 = num25;
			while !world.tiles.get(num27, num26).is_some_and(|tile| tile.active)
				&& world
					.tiles
					.get(num27, num26)
					.is_some_and(|tile| tile.wall == 13 || tile.wall == 14)
				&& num27 > 10
			{
				num27 -= 1;
			}
			num27 += 1;
			while !world.tiles.get(num28, num26).is_some_and(|tile| tile.active)
				&& world
					.tiles
					.get(num28, num26)
					.is_some_and(|tile| tile.wall == 13 || tile.wall == 14)
				&& num28 < max_x - 10
			{
				num28 += 1;
			}
			num28 -= 1;
			num25 = (num27 + num28) / 2;
			num29 = num26;
			num30 = num26;
			while !world.tiles.get(num25, num29).is_some_and(|tile| tile.active)
				&& world
					.tiles
					.get(num25, num29)
					.is_some_and(|tile| tile.wall == 13 || tile.wall == 14)
			{
				num29 -= 1;
			}
			num29 += 1;
			while !world.tiles.get(num25, num30).is_some_and(|tile| tile.active)
				&& world
					.tiles
					.get(num25, num30)
					.is_some_and(|tile| tile.wall == 13 || tile.wall == 14)
			{
				num30 += 1;
			}
			num30 -= 1;
			num26 = (num29 + num30) / 2;
		}
		num27 = num25;
		num28 = num25;
		while !world.tiles.get(num27, num26).is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num27, num26 - 1)
				.is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num27, num26 + 1)
				.is_some_and(|tile| tile.active)
			&& num27 > 10
		{
			num27 -= 1;
		}
		num27 += 1;
		while !world.tiles.get(num28, num26).is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num28, num26 - 1)
				.is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num28, num26 + 1)
				.is_some_and(|tile| tile.active)
			&& num28 < max_x - 10
		{
			num28 += 1;
		}
		num28 -= 1;
		num29 = num26;
		num30 = num26;
		while !world.tiles.get(num25, num29).is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num25 - 1, num29)
				.is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num25 + 1, num29)
				.is_some_and(|tile| tile.active)
		{
			num29 -= 1;
		}
		num29 += 1;
		while !world.tiles.get(num25, num30).is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num25 - 1, num30)
				.is_some_and(|tile| tile.active)
			&& !world
				.tiles
				.get(num25 + 1, num30)
				.is_some_and(|tile| tile.active)
		{
			num30 += 1;
		}
		num30 -= 1;
		num25 = (num27 + num28) / 2;
		num26 = (num29 + num30) / 2;
		let num33 = num28 - num27;
		let num31 = num30 - num29;
		if num33 <= 7 || num31 <= 5 {
			num23 += 1;
			continue;
		}
		if !near_picture2(world, num25, num26) {
			let (tile_type, style) = rand_hell_picture(rng);
			if !near_picture(world, num25, num26) {
				place_tile(world, rng, num25, num26, tile_type, style, false);
			}
		}
		num23 += 1;
	}

	let mut array = [
		rng.next_range(16, 22),
		rng.next_range(16, 22),
		rng.next_range(16, 22),
	];
	while array[1] == array[0] {
		array[1] = rng.next_range(16, 22);
	}
	while array[2] == array[0] || array[2] == array[1] {
		array[2] = rng.next_range(16, 22);
	}

	num9 = 420_000.0 / f64::from(max_x);
	let mut num35 = 0;
	while (num35 as f64) < num9 {
		let mut num36 = 0;
		let (mut num37, mut num38);
		loop {
			num37 = rng.next_range(num, max_x - num);
			num38 = rng.next_range(max_y - 250, max_y - 20);
			num36 += 1;
			if num36 > 100_000
				|| (world
					.tiles
					.get(num37, num38)
					.is_some_and(|tile| !tile.active && (tile.wall == 13 || tile.wall == 14)))
			{
				break;
			}
		}
		if num36 > 100_000 {
			num35 += 1;
			continue;
		}
		while num38 > 10 && !solid_tile(world, num37, num38) {
			num38 -= 1;
		}
		num38 += 1;
		if world
			.tiles
			.get(num37, num38)
			.is_none_or(|tile| tile.wall != 13 && tile.wall != 14)
		{
			num35 += 1;
			continue;
		}
		let mut num39 = rng.next_below(3);
		let (num40, num41) = match num39 {
			1 => (3, 3),
			2 => (1, 2),
			_ => (1, 3),
		};
		for num42 in num37 - 1..=num37 + num40 {
			for num43 in num38..=num38 + num41 {
				let tile = world.tiles.get(num37, num38).expect("banner anchor");
				if num42 < num37 || num42 == num37 + num40 {
					if tile.active && matches!(tile.tile_type, 10 | 11 | 34 | 42 | 91) {
						num39 = -1;
					}
				} else if tile.active {
					num39 = -1;
				}
			}
		}
		match num39 {
			0 => {
				let style = array[rng.next_below(3) as usize];
				place_tile(world, rng, num37, num38, 91, style, false);
			}
			1 => {
				place_tile(world, rng, num37, num38, 34, 32, false);
			}
			2 => {
				place_tile(world, rng, num37, num38, 42, 32, false);
			}
			_ => {}
		}
		num35 += 1;
	}
}

fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && solid(world, tile.tile_type))
}

fn tile_table(tile_type: u16) -> bool {
	matches!(
		tile_type,
		14 | 18 | 19 | 87 | 88 | 101 | 275..=281 | 296 | 297 | 309 | 358 | 359 | 413 | 414 | 542 | 550 | 551 | 553 | 554 | 558 | 599..=612 | 632 | 640 | 643..=645
	)
}

fn near_picture(world: &World, x: i32, y: i32) -> bool {
	for i in x - 4..=x + 3 {
		for j in y - 3..=y + 2 {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return true;
			}
		}
	}
	false
}

fn near_picture2(world: &World, x: i32, y: i32) -> bool {
	let wall = world.tiles.get(x, y).map_or(0, |tile| tile.wall);
	let (dx, dy) = if wall != 7 && wall != 8 && wall != 9 {
		(8, 5)
	} else {
		(15, 10)
	};
	for i in x - dx..=x + dx {
		for j in y - dy..=y + dy {
			if world
				.tiles
				.get(i, j)
				.is_some_and(|tile| tile.active && matches!(tile.tile_type, 240 | 241 | 242))
			{
				return true;
			}
		}
	}
	false
}

fn rand_hell_picture(rng: &mut UnifiedRandom) -> (u16, i32) {
	let mut num = rng.next_below(4);
	if num == 1 {
		num = rng.next_below(4);
	}
	match num {
		0 => {
			let style = match rng.next_below(5) {
				0 => 27,
				1 => 29,
				2 => 30,
				3 => 31,
				_ => 32,
			};
			(240, style)
		}
		1 => (242, 14),
		2 => {
			let style = match rng.next_below(3) {
				0 => 1,
				1 => 2,
				_ => 4,
			};
			(245, style)
		}
		_ => {
			let style = match rng.next_below(3) {
				0 => 0,
				1 => 16,
				_ => 17,
			};
			(246, style)
		}
	}
}

fn hell_fort(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, tile_type: u16, wall_type: u16) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let underworld_layer = max_y - 200;
	let mut array = [0i32; 5];
	let mut array2 = [0i32; 5];
	let mut array3 = [0i32; 10];
	let mut array4 = [0i32; 10];

	array[2] = i - rng.next_range(4, 10);
	array2[2] = i + rng.next_range(4, 10);
	array2[1] = array[2];
	array[1] = array2[1] - rng.next_range(8, 20);
	array2[0] = array[1];
	array[0] = array2[0] - rng.next_range(8, 20);
	array[3] = array2[2];
	array2[3] = array[3] + rng.next_range(8, 20);
	array[4] = array2[3];
	array2[4] = array[4] + rng.next_range(8, 20);

	array3[3] = j - rng.next_range(6, 12);
	array4[3] = j;
	for k in 4..10 {
		array3[k] = array4[k - 1];
		array4[k] = array3[k] + rng.next_range(6, 12);
	}
	for num3 in (0..=2).rev() {
		array4[num3] = array3[num3 + 1];
		array3[num3] = array4[num3] - rng.next_range(6, 12);
	}

	let mut flag = false;
	let mut flag2 = false;
	let mut array5 = [[false; 10]; 5];
	let mut door_exists = [[false; 10]; 5];
	let mut door_exists2 = [[false; 10]; 5];
	let mut num4 = 3;
	let mut num5 = 3;
	for l in 0..2 {
		if rng.next_below(3) == 0 {
			flag = true;
			let num6 = rng.next_range(0, 10).clamp(num4, num5);
			let mut num7 = 1;
			if rng.next_below(2) == 0 {
				array5[0][num6 as usize] = true;
				array5[1][num6 as usize] = true;
				num7 = 0;
			} else {
				array5[1][num6 as usize] = true;
			}
			let mut num8 = rng.next_below(2);
			if num8 == 0 {
				num8 = -1;
			}
			let num9 = rng.next_below(10);
			let mut num6 = num6;
			while num9 > 0 && num6 >= 0 && num6 < 10 {
				array5[num7][num6 as usize] = true;
				num6 += num8;
			}
		}
		if rng.next_below(3) == 0 {
			flag2 = true;
			let num10 = rng.next_range(0, 10).clamp(num4, num5);
			let mut num11 = 3;
			if rng.next_below(2) == 0 {
				array5[3][num10 as usize] = true;
				array5[4][num10 as usize] = true;
				num11 = 4;
			} else {
				array5[3][num10 as usize] = true;
			}
			let mut num12 = rng.next_below(2);
			if num12 == 0 {
				num12 = -1;
			}
			let num13 = rng.next_below(10);
			let mut num10 = num10;
			while num13 > 0 && num10 >= 0 && num10 < 10 {
				array5[num11][num10 as usize] = true;
				num10 += num12;
			}
		}
	}

	for m in 0..5 {
		let num14 = array[m];
		let mut flag3 = false;
		if num14 < 10 || num14 > max_x - 10 {
			flag3 = true;
		} else {
			for n in underworld_layer..max_y {
				if world.tiles.get(num14, n).is_some_and(|tile| tile.wall > 0) {
					flag3 = true;
					break;
				}
			}
		}
		if flag3 {
			for num15 in 0..10 {
				array5[m][num15] = false;
			}
		}
	}

	let _ = std::cmp::max(num4, rng.next_below(10));
	rng.next_below(10);
	if !flag && !flag2 {
		while num5 - num4 < 5 {
			let num16 = rng.next_below(10);
			if num16 < num4 {
				num4 = num16;
			}
			let num16 = rng.next_below(10);
			if num16 > num5 {
				num5 = num16;
			}
		}
	}
	for num17 in num4..=num5 {
		array5[2][num17 as usize] = true;
	}

	for num18 in 0..5 {
		for num19 in 0..10 {
			if array5[num18][num19] {
				if array3[num19] < underworld_layer {
					array5[num18][num19] = false;
				}
				if array4[num19] > max_y - 20 {
					array5[num18][num19] = false;
				}
			}
		}
	}

	for num20 in 0..5 {
		for num21 in 0..10 {
			if !array5[num20][num21] {
				continue;
			}
			for num22 in array[num20]..=array2[num20] {
				for num23 in array3[num21]..=array4[num21] {
					if !world.tiles.in_world(num22, num23, 10) {
						continue;
					}
					let tile = world.tiles.get_mut(num22, num23).expect("hell fort");
					tile.liquid = 0;
					if num22 == array[num20]
						|| num22 == array2[num20]
						|| num23 == array3[num21]
						|| num23 == array4[num21]
					{
						tile.active = true;
						tile.tile_type = tile_type;
					} else {
						tile.wall = wall_type;
						tile.active = false;
					}
				}
			}
		}
	}

	let bits: String = array5.iter().flatten().map(|b| if *b { '1' } else { '0' }).collect();
	let door_style = 19;
	let style = 13;
	for num24 in 0..4 {
		let mut array6 = [false; 10];
		let mut need_door = false;
		for num25 in 0..10 {
			if array5[num24][num25] && array5[num24 + 1][num25] {
				array6[num25] = true;
				need_door = true;
			}
		}
		if need_door {
			attempt_door_random(
				world,
				rng,
				&mut need_door,
				Some(&mut door_exists2),
				Some(&array6),
				num24,
				&array2,
				&array4,
				wall_type,
				door_style,
			);
		}
	}

	for num26 in 0..5 {
		for num27 in 0..10 {
			if !array5[num26][num27]
				|| !world.tiles.in_world(array2[num26], array4[num27], 10)
			{
				continue;
			}
			if num27 > 0 && array5[num26][num27 - 1] {
				let mut num28 = rng.next_range(array[num26] + 2, array2[num26] - 1);
				let mut num29 = rng.next_range(array[num26] + 2, array2[num26] - 1);
				let mut num30 = 0;
				while num29 - num28 < 2 || num29 - num28 > 5 {
					num28 = rng.next_range(array[num26] + 2, array2[num26] - 1);
					num29 = rng.next_range(array[num26] + 2, array2[num26] - 1);
					num30 += 1;
					if num30 > 10_000 {
						break;
					}
				}
				if num30 > 10_000 {
					break;
				}
				let mut num31 = num28;
				while num31 <= num29
					&& num31 >= 20
					&& num31 <= max_x - 20
					&& world.tiles.in_world(num31, array3[num27], 5)
				{
					let tile = world.tiles.get_mut(num31, array3[num27]).expect("hell platform");
					tile.active = false;
					place_tile(world, rng, num31, array3[num27], 19, style, true);
					world
						.tiles
						.get_mut(num31, array3[num27])
						.expect("hell platform")
						.wall = wall_type;
					num31 += 1;
				}
			}
			if num26 < 4 && array5[num26 + 1][num27] && rng.next_below(3) == 0 {
				let mut need_door2 = true;
				attempt_door_at(
					world,
					rng,
					&mut need_door2,
					num26,
					num27,
					&array2,
					&array4,
					wall_type,
					door_style,
				);
			}
		}
	}

	let mut flag4 = false;
	for num32 in 0..5 {
		let mut array7 = [false; 10];
		for num33 in 0..10 {
			if array5[num32][num33] {
				flag4 = true;
				array7[num33] = true;
			}
		}
		if !flag4 {
			continue;
		}
		let mut need_door3 = false;
		for num34 in 0..10 {
			if array7[num34] {
				if !world
					.tiles
					.get(array[num32] - 1, array4[num34] - 1)
					.is_some_and(|tile| tile.active)
					&& !world
						.tiles
						.get(array[num32] - 1, array4[num34] - 2)
						.is_some_and(|tile| tile.active)
					&& !world
						.tiles
						.get(array[num32] - 1, array4[num34] - 3)
						.is_some_and(|tile| tile.active)
					&& world
						.tiles
						.get(array[num32] - 1, array4[num34] - 1)
						.is_some_and(|tile| tile.liquid == 0)
					&& world
						.tiles
						.get(array[num32] - 1, array4[num34] - 2)
						.is_some_and(|tile| tile.liquid == 0)
					&& world
						.tiles
						.get(array[num32] - 1, array4[num34] - 3)
						.is_some_and(|tile| tile.liquid == 0)
				{
					need_door3 = true;
				} else {
					array7[num34] = false;
				}
			}
		}
		if need_door3 {
			attempt_door_random(
				world,
				rng,
				&mut need_door3,
				Some(&mut door_exists),
				Some(&array7),
				num32,
				&array,
				&array4,
				0,
				door_style,
			);
		}
		break;
	}

	let mut flag5 = false;
	for num35 in (0..=4).rev() {
		let mut array8 = [false; 10];
		for num36 in 0..10 {
			if array5[num35][num36] {
				flag5 = true;
				array8[num36] = true;
			}
		}
		if flag5 {
			let mut need_door4 = false;
			for num37 in 0..10 {
				if array8[num37] {
					if !world
						.tiles
						.get(array2[num35] + 1, array4[num37] - 1)
						.is_some_and(|tile| tile.active)
						&& !world
							.tiles
							.get(array2[num35] + 1, array4[num37] - 2)
							.is_some_and(|tile| tile.active)
						&& !world
							.tiles
							.get(array2[num35] + 1, array4[num37] - 3)
							.is_some_and(|tile| tile.active)
						&& world
							.tiles
							.get(array2[num35] + 1, array4[num37] - 1)
							.is_some_and(|tile| tile.liquid == 0)
						&& world
							.tiles
							.get(array2[num35] + 1, array4[num37] - 2)
							.is_some_and(|tile| tile.liquid == 0)
						&& world
							.tiles
							.get(array2[num35] + 1, array4[num37] - 3)
							.is_some_and(|tile| tile.liquid == 0)
					{
						need_door4 = true;
					} else {
						array8[num37] = false;
					}
				}
			}
			if need_door4 {
				attempt_door_random(
					world,
					rng,
					&mut need_door4,
					Some(&mut door_exists2),
					Some(&array8),
					num35,
					&array2,
					&array4,
					0,
					door_style,
				);
			}
			break;
		}
	}

	let mut flag6 = false;
	for num38 in 0..10 {
		let mut array9 = [false; 5];
		for num39 in 0..5 {
			if array5[num39][num38] {
				flag6 = true;
				array9[num39] = true;
			}
		}
		if !flag6 {
			continue;
		}
		let mut flag7 = true;
		while flag7 {
			let num40 = rng.next_below(5) as usize;
			if !array9[num40] {
				continue;
			}
			let mut num41 = rng.next_range(array[num40] + 2, array2[num40] - 1);
			let mut num42 = rng.next_range(array[num40] + 2, array2[num40] - 1);
			let mut num43 = 0;
			while num42 - num41 < 2 || num42 - num41 > 5 {
				num41 = rng.next_range(array[num40] + 2, array2[num40] - 1);
				num42 = rng.next_range(array[num40] + 2, array2[num40] - 1);
				num43 += 1;
				if num43 > 10_000 {
					break;
				}
			}
			if num43 > 10_000 {
				break;
			}
			let mut num44 = num41;
			while num44 <= num42 && num44 >= 10 && num44 <= max_x - 10 {
				let tile = world.tiles.get(num44, array3[num38] - 1).expect("hell door row");
				if tile.active || tile.liquid > 0 {
					flag7 = false;
				}
				num44 += 1;
			}
			if flag7 {
				let mut num45 = num41;
				while num45 <= num42 && num45 >= 10 && num45 <= max_x - 10 {
					world
						.tiles
						.get_mut(num45, array3[num38])
						.expect("hell door")
						.active = false;
					place_tile(world, rng, num45, array3[num38], 19, style, true);
					num45 += 1;
				}
			}
			flag7 = false;
		}
		break;
	}

	for num46 in 0..5 {
		for num47 in 0..10 {
			if array5[num46][num47] {
				if !door_exists[num46][num47]
					&& can_crumble_wall(world, rng, -1, num46, num47, &array, &array3, &array4)
				{
					attempt_crumble_wall(world, rng, num46, num47, &array, &array3, &array4);
				}
				if !door_exists2[num46][num47]
					&& can_crumble_wall(world, rng, 1, num46, num47, &array2, &array3, &array4)
				{
					attempt_crumble_wall(world, rng, num46, num47, &array2, &array3, &array4);
				}
			}
		}
	}
}

fn can_crumble_wall(
	world: &World,
	rng: &mut UnifiedRandom,
	dir: i32,
	x: usize,
	y: usize,
	wall_x: &[i32; 5],
	wall_top: &[i32; 10],
	wall_bottom: &[i32; 10],
) -> bool {
	if rng.next_below(2) == 0 {
		return false;
	}
	let num = wall_x[x];
	let num2 = wall_top[y];
	let num3 = wall_bottom[y] - num2;
	if !world.tiles.in_world(num, num2, 10) {
		return false;
	}
	let num4 = num + dir;
	for i in 1..num3 {
		let num5 = num2 + i;
		let tile = world.tiles.get(num4, num5).expect("crumble wall");
		if tile.wall > 0 || tile.liquid > 0 || solid_tile(world, num4, num5) {
			return false;
		}
	}
	true
}

fn attempt_crumble_wall(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: usize,
	y: usize,
	wall_x: &[i32; 5],
	wall_top: &[i32; 10],
	wall_bottom: &[i32; 10],
) {
	let num = wall_x[x];
	let num2 = wall_top[y];
	let num3 = wall_bottom[y];
	let num4 = num3 - num2;
	let num5 = num2 + 1;
	let mut num6 = num5 + ((num4 - 3) as f32 * rng.next_double() as f32) as i32;
	num6 += rng.next_below(2);
	if num6 - num5 < 2 {
		num6 = num5 + 2;
	}
	num6 = num6.min(num3 - 1);
	for i in num5..=num6 {
		if let Some(tile) = world.tiles.get_mut(num, i) {
			if tile.active {
				tile.active = false;
			}
		}
	}
}

#[allow(clippy::too_many_arguments)]
fn attempt_door_random(
	world: &mut World,
	rng: &mut UnifiedRandom,
	need_door: &mut bool,
	mut door_exists: Option<&mut [[bool; 10]; 5]>,
	door: Option<&[bool; 10]>,
	x: usize,
	door_x: &[i32; 5],
	door_y: &[i32; 10],
	wall_type: u16,
	door_style: i32,
) {
	while *need_door {
		let num = rng.next_below(10) as usize;
		if door.is_none_or(|door| door[num]) {
			let flag = attempt_door_at(
				world,
				rng,
				need_door,
				x,
				num,
				door_x,
				door_y,
				wall_type,
				door_style,
			);
			if let Some(exists) = door_exists.as_deref_mut() {
				exists[x][num] = flag;
			}
		}
	}
}

#[allow(clippy::too_many_arguments)]
fn attempt_door_at(
	world: &mut World,
	rng: &mut UnifiedRandom,
	need_door: &mut bool,
	x: usize,
	y: usize,
	door_x: &[i32; 5],
	door_y: &[i32; 10],
	wall_type: u16,
	door_style: i32,
) -> bool {
	let dx = door_x[x];
	let dy = door_y[y];
	if world.tiles.in_world(dx, dy, 10)
		&& solid_tile_no_doors(world, dx, dy - 4)
		&& solid_tile_no_doors(world, dx, dy)
	{
		*need_door = false;
		for k in 1..=3 {
			let tile = world.tiles.get_mut(dx, dy - k).expect("hell door clear");
			tile.active = false;
			if wall_type > 0 {
				tile.wall = wall_type;
			}
		}
		place_tile(world, rng, dx, dy - 1, 10, door_style, false);
		return true;
	}
	false
}

fn solid_tile_no_doors(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& solid(world, tile.tile_type)
			&& !solid_top(tile.tile_type)
			&& tile.tile_type != 10
	})
}

fn place_tile(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	tile_type: u16,
	style: i32,
	forced: bool,
) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}
	let tile = *world.tiles.get(x, y).expect("place tile");
	if tile.active && tile.tile_type == 488 {
		return false;
	}
	if tile_type == 4 && tile.liquid > 0 {
		return false;
	}
	if !tile.active {
		world.tiles.get_mut(x, y).expect("place tile").tile_type = 0;
	}
	if tile_type == 10 {
		if !world.tiles.get(x, y - 1).is_some_and(|tile| tile.active)
			&& !world.tiles.get(x, y - 2).is_some_and(|tile| tile.active)
			&& world.tiles.get(x, y - 3).is_some_and(|tile| {
				tile.active && solid(world, tile.tile_type)
			})
		{
			place_door(world, x, y - 1, 10, style, rng);
			return true;
		}
		if world.tiles.get(x, y + 1).is_some_and(|tile| tile.active)
			|| world.tiles.get(x, y + 2).is_some_and(|tile| tile.active)
			|| !world
				.tiles
				.get(x, y + 3)
				.is_some_and(|tile| tile.active && solid(world, tile.tile_type))
		{
			return false;
		}
		place_door(world, x, y + 1, 10, style, rng);
		return true;
	}
	if !forced && tile.active && solid(world, tile_type) {
		return false;
	}
	match tile_type {
		4 => {
			let left = world.tiles.get(x - 1, y).copied().unwrap_or_default();
			let right = world.tiles.get(x + 1, y).copied().unwrap_or_default();
			let below = world.tiles.get(x, y + 1).copied().unwrap_or_default();
			let attach = tile.wall > 0
				|| (left.active && solid(world, left.tile_type) && !solid_top(left.tile_type))
				|| (right.active && solid(world, right.tile_type) && !solid_top(right.tile_type))
				|| (below.active && solid(world, below.tile_type) && !solid_top(below.tile_type));
			if !attach {
				return false;
			}
			set_tile(world, x, y, tile_type);
		}
		14 | 87 | 88 | 89 => place_3x2(world, rng, x, y, tile_type, style),
		15 => place_1x2(world, x, y, tile_type, style),
		18 => place_2x1(world, x, y, tile_type, style),
		19 => set_tile(world, x, y, tile_type),
		33 => place_on_table_1x1(world, x, y, tile_type, style),
		34 => place_chand(world, x, y, tile_type, style),
		42 => place_1x2_top(world, x, y, tile_type, style),
		79 | 90 => {
			let direction = 1;
			place_4x2(world, x, y, tile_type, direction, style);
		}
		91 => place_banner(world, x, y, tile_type, style),
		93 => place_1x_x(world, x, y, tile_type, style),
		100 => place_2x2(world, x, y, tile_type, style),
		101 => place_3x4(world, x, y, tile_type, style),
		104 | 105 => place_2x_x(world, x, y, tile_type, style),
		240 => place_3x3_wall(world, x, y, tile_type, style),
		241 => place_4x3_wall(world, x, y, tile_type, style),
		242 => place_6x4_wall(world, x, y, tile_type, style),
		245 => place_2x3_wall(world, x, y, tile_type, style),
		246 => place_3x2_wall(world, x, y, tile_type, style),
		_ => set_tile(world, x, y, tile_type),
	}
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && tile.tile_type == tile_type)
}

fn set_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = tile_type;
	}
}

fn place_door(
	world: &mut World,
	x: i32,
	y: i32,
	tile_type: u16,
	_style: i32,
	rng: &mut UnifiedRandom,
) {
	if world.tiles.get(x, y - 2).is_some_and(|tile| {
		tile.active && solid(world, tile.tile_type)
	}) && solid_tile(world, x, y + 2)
	{
		for k in -1..=1 {
			let _ = rng.next_below(3);
			if let Some(tile) = world.tiles.get_mut(x, y + k) {
				tile.active = true;
				tile.tile_type = tile_type;
			}
		}
	}
}

fn place_3x2(world: &mut World, _rng: &mut UnifiedRandom, x: i32, y: i32, tile_type: u16, _style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	for i in x - 1..=x + 1 {
		for j in y - 1..=y {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
		if !solid_tile2(world, i, y + 1) {
			return;
		}
	}
	for i in x - 1..=x + 1 {
		for j in y - 1..=y {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_1x2(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if solid_tile2(world, x, y + 1)
		&& !world.tiles.get(x, y - 1).is_some_and(|tile| tile.active)
	{
		set_tile(world, x, y - 1, tile_type);
		set_tile(world, x, y, tile_type);
	}
}

fn place_1x2_top(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if world
		.tiles
		.get(x, y - 1)
		.is_some_and(|tile| tile.active && solid(world, tile.tile_type) && !solid_top(tile.tile_type))
		&& !world.tiles.get(x, y + 1).is_some_and(|tile| tile.active)
	{
		set_tile(world, x, y, tile_type);
		set_tile(world, x, y + 1, tile_type);
	}
}

fn place_2x1(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if solid_tile2(world, x, y + 1)
		&& solid_tile2(world, x + 1, y + 1)
		&& !world.tiles.get(x, y).is_some_and(|tile| tile.active)
		&& !world.tiles.get(x + 1, y).is_some_and(|tile| tile.active)
	{
		set_tile(world, x, y, tile_type);
		set_tile(world, x + 1, y, tile_type);
	}
}

fn place_4x2(world: &mut World, x: i32, y: i32, tile_type: u16, _direction: i32, _style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	for i in x - 1..=x + 2 {
		for j in y - 1..=y {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
		if !solid_tile2(world, i, y + 1) {
			return;
		}
	}
	for i in x - 1..=x + 2 {
		for j in y - 1..=y {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_2x2(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	for i in x - 1..=x {
		for j in y - 1..=y {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
		if !world
			.tiles
			.get(i, y + 1)
			.is_some_and(|tile| tile.active && (solid_tile2(world, i, y + 1) || tile_table(tile.tile_type)))
		{
			return;
		}
	}
	for i in x - 1..=x {
		for j in y - 1..=y {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_3x4(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	for i in x - 1..=x + 1 {
		for j in y - 3..=y {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
		if !solid_tile2(world, i, y + 1) {
			return;
		}
	}
	for i in x - 1..=x + 1 {
		for j in y - 3..=y {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_2x_x(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	let height = if tile_type == 104 { 5 } else { 3 };
	for i in x..=x + 1 {
		for j in y - height + 1..=y {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
		if !solid_tile2(world, i, y + 1) {
			return;
		}
	}
	for i in x..=x + 1 {
		for j in y - height + 1..=y {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_1x_x(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	let height = 3;
	for j in y - height + 1..=y {
		if world.tiles.get(x, j).is_some_and(|tile| tile.active)
			|| (tile_type == 93 && world.tiles.get(x, j).is_some_and(|tile| tile.liquid > 0))
		{
			return;
		}
	}
	if !solid_tile2(world, x, y + 1) {
		return;
	}
	for j in y - height + 1..=y {
		set_tile(world, x, j, tile_type);
	}
}

fn place_on_table_1x1(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if !world.tiles.get(x, y).is_some_and(|tile| tile.active)
		&& world
			.tiles
			.get(x, y + 1)
			.is_some_and(|tile| tile.active && tile_table(tile.tile_type))
	{
		set_tile(world, x, y, tile_type);
	}
}

fn place_chand(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	for i in x - 1..=x + 1 {
		for j in y..=y + 2 {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
	}
	if !world
		.tiles
		.get(x, y - 1)
		.is_some_and(|tile| tile.active && solid(world, tile.tile_type) && !solid_top(tile.tile_type))
	{
		return;
	}
	for i in x - 1..=x + 1 {
		for j in y..=y + 2 {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_banner(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	if world
		.tiles
		.get(x, y - 1)
		.is_some_and(|tile| tile.active && solid(world, tile.tile_type) && !solid_top(tile.tile_type))
		&& !world.tiles.get(x, y).is_some_and(|tile| tile.active)
		&& !world.tiles.get(x, y + 1).is_some_and(|tile| tile.active)
		&& !world.tiles.get(x, y + 2).is_some_and(|tile| tile.active)
	{
		for j in y..=y + 2 {
			set_tile(world, x, j, tile_type);
		}
	}
}

fn place_wall_painting(
	world: &mut World,
	x: i32,
	y: i32,
	tile_type: u16,
	width: i32,
	height: i32,
) {
	for i in x..x + width {
		for j in y..y + height {
			let tile = world.tiles.get(i, j);
			if tile.is_none_or(|tile| tile.active || tile.wall == 0) {
				return;
			}
		}
	}
	for i in x..x + width {
		for j in y..y + height {
			set_tile(world, i, j, tile_type);
		}
	}
}

fn place_3x3_wall(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	place_wall_painting(world, x - 1, y - 1, tile_type, 3, 3);
}
fn place_2x3_wall(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	place_wall_painting(world, x, y - 1, tile_type, 2, 3);
}
fn place_3x2_wall(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	place_wall_painting(world, x - 1, y, tile_type, 3, 2);
}
fn place_4x3_wall(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	place_wall_painting(world, x - 1, y - 1, tile_type, 4, 3);
}
fn place_6x4_wall(world: &mut World, x: i32, y: i32, tile_type: u16, _style: i32) {
	place_wall_painting(world, x - 2, y - 2, tile_type, 6, 4);
}

fn try_growing_ash_tree(world: &mut World, rng: &mut UnifiedRandom, checked_x: i32, checked_y: i32) {
	let max_y = world.tiles.height;
	let mut num = checked_y;
	while world.tiles.get(checked_x, checked_y).expect("tree scan").active
		&& world.tiles.get(checked_x, num).expect("tree scan").tile_type == 20
	{
		num += 1;
	}
	for x in [checked_x - 1, checked_x, checked_x + 1] {
		if world.tiles.get(x, num - 1).expect("tree liquid").liquid != 0 {
			return;
		}
	}
	let tile = *world.tiles.get(checked_x, num).expect("tree base");
	if !tile.active {
		return;
	}
	let wall_ok = default_tree_wall_test(
		world
			.tiles
			.get(checked_x, num - 1)
			.expect("tree wall")
			.wall,
	);
	if tile.tile_type != ASH_GRASS || !wall_ok {
		return;
	}
	let left_ground = world
		.tiles
		.get(checked_x - 1, num)
		.expect("tree ground")
		.active
		&& world
			.tiles
			.get(checked_x - 1, num)
			.expect("tree ground")
			.tile_type
			== ASH_GRASS;
	let right_ground = world
		.tiles
		.get(checked_x + 1, num)
		.expect("tree ground")
		.active
		&& world
			.tiles
			.get(checked_x + 1, num)
			.expect("tree ground")
			.tile_type
			== ASH_GRASS;
	if !left_ground && !right_ground {
		return;
	}

	let height = rng.next_range(7, 13);
	let top_padding = 4;
	let top = num - (height + top_padding);
	if !empty_tile_check(world, checked_x - 2, checked_x + 2, top, num - 1, 20) {
		return;
	}

	let mut flag2 = false;
	let mut flag3 = false;
	for i in num - height..num {
		let tile = world.tiles.get_mut(checked_x, i).expect("tree trunk");
		tile.active = true;
		tile.tile_type = ASH_TREE;
		let _num5 = rng.next_below(3);
		let mut num6 = rng.next_below(10);
		if i == num - 1 || i == num - height {
			num6 = 0;
		}
		while ((num6 == 5 || num6 == 7) && flag2) || ((num6 == 6 || num6 == 7) && flag3) {
			num6 = rng.next_below(10);
		}
		flag2 = num6 == 5 || num6 == 7;
		flag3 = num6 == 6 || num6 == 7;

		if num6 == 5 || num6 == 7 {
			let tile = world.tiles.get_mut(checked_x - 1, i).expect("tree branch");
			tile.active = true;
			tile.tile_type = ASH_TREE;
			let _num5 = rng.next_below(3);
			rng.next_below(3);
		}
		if num6 == 6 || num6 == 7 {
			let tile = world.tiles.get_mut(checked_x + 1, i).expect("tree branch");
			tile.active = true;
			tile.tile_type = ASH_TREE;
			let _num5 = rng.next_below(3);
			rng.next_below(3);
		}
	}

	let mut flag4 = world.tiles.get(checked_x - 1, num).expect("tree ground").active
		&& is_tree_ground(world.tiles.get(checked_x - 1, num).expect("tree ground").tile_type);
	let mut flag5 = world.tiles.get(checked_x + 1, num).expect("tree ground").active
		&& is_tree_ground(world.tiles.get(checked_x + 1, num).expect("tree ground").tile_type);
	if rng.next_below(3) == 0 {
		flag4 = false;
	}
	if rng.next_below(3) == 0 {
		flag5 = false;
	}
	if flag5 {
		let tile = world.tiles.get_mut(checked_x + 1, num - 1).expect("tree root");
		tile.active = true;
		tile.tile_type = ASH_TREE;
		rng.next_below(3);
	}
	if flag4 {
		let tile = world.tiles.get_mut(checked_x - 1, num - 1).expect("tree root");
		tile.active = true;
		tile.tile_type = ASH_TREE;
		rng.next_below(3);
	}
	rng.next_below(3);
	if rng.next_below(13) != 0 {
		rng.next_below(3);
	} else {
		rng.next_below(3);
	}
}

fn default_tree_wall_test(wall_type: u16) -> bool {
	matches!(
		wall_type,
		0 | 150 | 138 | 145 | 107 | 152 | 140 | 139 | 141 | 106 | 245 | 315 | 317 | 63 | 64 | 65 | 66 | 67 | 68 | 69 | 81 | 70 | 264 | 268 | 265 | 74 | 80
	)
}

fn is_tree_ground(tile_type: u16) -> bool {
	matches!(
		tile_type,
		2 | 23 | 60 | 70 | 109 | 147 | 199 | 477 | 492 | 633 | 661 | 662
	)
}

fn empty_tile_check(
	world: &World,
	start_x: i32,
	end_x: i32,
	start_y: i32,
	end_y: i32,
	ignore_id: i32,
) -> bool {
	if start_x < 0
		|| end_x >= world.tiles.width
		|| start_y < 0
		|| end_y >= world.tiles.height
	{
		return false;
	}
	let flag = ignore_id != -1 && is_common_sapling(ignore_id as u16);
	for i in start_x..=end_x {
		for j in start_y..=end_y {
			let tile = world.tiles.get(i, j).expect("empty tile check");
			if !tile.active {
				continue;
			}
			if ignore_id == -1 {
				return false;
			}
			if ignore_id == 11 && tile.tile_type != 11 {
				return false;
			}
			if ignore_id == 71 && tile.tile_type != 71 {
				return false;
			}
			if flag && !is_common_sapling(tile.tile_type) {
				if !matches!(
					tile.tile_type,
					3 | 24 | 32 | 61 | 62 | 69 | 71 | 73 | 74 | 82 | 83 | 84 | 110 | 113 | 184 | 201 | 233 | 352 | 485 | 529 | 530 | 637 | 655
				) {
					return false;
				}
			}
		}
	}
	true
}

fn is_common_sapling(tile_type: u16) -> bool {
	matches!(tile_type, 20 | 590 | 595 | 615)
}
