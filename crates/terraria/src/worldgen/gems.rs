//! Pass 35: `Gems` (the 36th executed pass).
//!
//! Ports the normal-seed inline `GenPassNameID.Gems` callback and the
//! `WorldGen.TileRunner` calls it makes: gem types `63`-`68`, `addTile =
//! false`, zero speeds, `noYChange = false`, `overRide = true`.
//!
//! Only the normal-seed branches are reachable: `Skyblock.denyAllGeneration`,
//! `drunkWorldGen`, `remixWorldGen`, `getGoodWorldGen`, `notTheBees` and
//! `GenVars.mudWall` are false. `ClearSlope` has no effect on the tile hash,
//! so it is omitted. The sand slide loop reads
//! `GenVars.UndergroundDesertLocation`, which the caller supplies.

use super::World;
use crate::utilities::UnifiedRandom;

/// `Main.tileFrameImportant && !Main.tileCut` for the tile types present in
/// the recorded world entering this pass. Gems only ever place gem types, so
/// this set stays constant through the pass.
const FRAME_IMPORTANT: [u16; 43] = [
	4, 5, 10, 13, 14, 15, 18, 19, 21, 26, 31, 33, 34, 42, 49, 50, 79, 87, 88, 89, 90, 91, 93, 100,
	101, 103, 104, 105, 135, 136, 137, 165, 187, 240, 241, 242, 245, 246, 354, 355, 467, 634, 751,
];

/// `Main.tileSand`: `53`, `112`, `116`, `234`.
fn tile_sand(tile_type: u16) -> bool {
	matches!(tile_type, 53 | 112 | 116 | 234)
}

/// `Main.tileStone` for the gem types this pass can run.
fn tile_stone(tile_type: u16) -> bool {
	matches!(tile_type, 63 | 64 | 65 | 66 | 67 | 68)
}

/// `TileID.Sets.Ore` for the types `TileRunner` tests.
fn ore(tile_type: u16) -> bool {
	matches!(
		tile_type,
		7 | 166 | 6 | 167 | 9 | 168 | 8 | 169 | 22 | 204 | 37 | 58 | 107 | 221 | 108 | 222 | 111 | 223 | 211
	)
}

/// `TileID.Sets.CanBeClearedDuringGeneration`, with the dual-dungeon check off.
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

/// The `GenPassNameID.Gems` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	// `Main.tileSolid[484] = false;`
	world.solid_484 = false;

	let world_surface = world.main_world_surface as i32;

	for i in 63..=68u16 {
		let num = match i {
			67 => f64::from(max_x) * 0.5,
			66 => f64::from(max_x) * 0.45,
			63 => f64::from(max_x) * 0.3,
			65 => f64::from(max_x) * 0.25,
			64 => f64::from(max_x) * 0.1,
			68 => f64::from(max_x) * 0.05,
			_ => 0.0,
		} * 0.2;

		let mut j = 0i32;
		while f64::from(j) < num {
			// Up to three attempts to start on active stone.
			let mut num2 = 3;
			let (mut num3, mut num4);
			loop {
				num3 = rng.next_range(0, max_x);
				num4 = rng.next_range(world_surface, max_y);
				let tile = world
					.tiles
					.get(num3, num4)
					.expect("gem start point is inside the world");
				if tile.active && tile.tile_type == 1 {
					break;
				}
				num2 -= 1;
				if num2 <= 0 {
					break;
				}
			}
			if num2 != 0 {
				let strength = f64::from(rng.next_range(2, 6));
				let steps = rng.next_range(3, 7);
				tile_runner(world, rng, num3, num4, strength, steps, i);
			}
			j += 1;
		}
	}

	sand_slide(world);
}

/// The sand slide loop after the gem placement.
fn sand_slide(world: &mut World) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let left = world.gen.underground_desert_x;
	let right = world.gen.underground_desert_x + world.gen.underground_desert_width;
	for k in 0..2 {
		let mut step = 1;
		let mut l = 5;
		let mut end = max_x - 5;
		if k == 1 {
			step = -1;
			l = max_x - 5;
			end = 5;
		}
		while l != end {
			if l <= left || l >= right {
				let mut m = 10;
				while m < max_y - 10 {
					let (first_active, first_type) = {
						let tile = world.tiles.get(l, m).expect("sand scan inside world");
						(tile.active, tile.tile_type)
					};
					let (below_active, below_type) = {
						let tile = world.tiles.get(l, m + 1).expect("sand scan inside world");
						(tile.active, tile.tile_type)
					};
					if first_active && below_active && tile_sand(first_type) && tile_sand(below_type) {
						let num8 = l + step;
						let mut n = m + 1;
						let clear = {
							let a = world.tiles.get(num8, m).expect("sand scan inside world");
							let b = world.tiles.get(num8, n).expect("sand scan inside world");
							!a.active && !b.active
						};
						if clear {
							while !world
								.tiles
								.get(num8, n)
								.expect("sand scan stays inside the world")
								.active
								&& world.tiles.in_world(num8, n, 10)
							{
								n += 1;
							}
							n -= 1;
							world
								.tiles
								.get_mut(l, m)
								.expect("sand scan inside world")
								.active = false;
							let tile = world
								.tiles
								.get_mut(num8, n)
								.expect("sand scan inside world");
							tile.active = true;
							tile.tile_type = first_type;
						}
					}
					m += 1;
				}
			}
			l += step;
		}
	}
}

/// `WorldGen.TileRunner` for a gem call above.
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	runner_type: u16,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;

	// `num3`'s selection draw: all of its flags are off.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
		// `type == 59` is false, so the climb-above-world stop does not apply.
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
			for l in num6..num7 {
				let tile = world
					.tiles
					.get(k, l)
					.expect("TileRunner loop bounds are inside the world");

				// Frame-important, non-cut tiles consume no distance draw.
				if tile.active && FRAME_IMPORTANT.contains(&tile.tile_type) {
					continue;
				}

				let limit = strength * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				let (active, tile_type) = {
					let tile = world
						.tiles
						.get(k, l)
						.expect("TileRunner loop bounds are inside the world");
					(tile.active, tile.tile_type)
				};

				let mut flag4 = false;
				if active {
					flag4 = tile_stone(runner_type) && tile_type != 1;
					if !can_be_cleared(tile_type) {
						flag4 = true;
					}
					match tile_type {
						53 => {
							if f64::from(l) < world_surface && runner_type != 59 {
								flag4 = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							flag4 = true;
						}
						396 | 397 => {
							flag4 = !ore(runner_type);
						}
						1 => {
							if runner_type == 59
								&& f64::from(l)
									< world_surface + f64::from(rng.next_range(-50, 50))
							{
								flag4 = true;
							}
						}
						367 | 368 => {
							if runner_type == 59 {
								flag4 = true;
							}
						}
						_ => {}
					}
				}

				if !flag4 {
					let tile = world
						.tiles
						.get_mut(k, l)
						.expect("TileRunner loop bounds are inside the world");
					tile.tile_type = runner_type;
				}
				// `addTile` is false, so the active flag stays as it was.
				// `noYChange` and `type == 59` are false.
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `num > 50` is false for gems, so the extra-step chain never runs.
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		// `noYChange` is false.
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_y > 1.0 {
			vel_y = 1.0;
		}
		if vel_y < -1.0 {
			vel_y = -1.0;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{sand_slide, tile_runner, FRAME_IMPORTANT};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn gem_runner_replaces_only_stone() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		for (x, tile_type) in [(19, 1), (20, 53), (21, 0)] {
			let tile = world.tiles.get_mut(x, 20).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 4, 63);

		assert_eq!(world.tiles.get(19, 20).unwrap().tile_type, 63);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 53);
		// Active non-stone tiles are left untouched.
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 0);
	}

	#[test]
	fn frame_important_tiles_are_skipped() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		for (x, tile_type) in [(19, 165), (20, 187), (21, 751)] {
			let tile = world.tiles.get_mut(x, 20).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		assert!(FRAME_IMPORTANT.contains(&165));
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 2, 63);

		assert_eq!(world.tiles.get(19, 20).unwrap().tile_type, 165);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 187);
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 751);
	}

	#[test]
	fn sand_slide_moves_a_sand_column() {
		let mut world = World::new(40, 40, 123);
		world.gen.underground_desert_x = 100;
		world.gen.underground_desert_width = 10;
		// Two stacked sand tiles at (10, 20) and (10, 21) with clear space to
		// the right slide to column 11.
		for y in 20..22 {
			let tile = world.tiles.get_mut(10, y).unwrap();
			tile.active = true;
			tile.tile_type = 53;
		}

		sand_slide(&mut world);

		assert!(!world.tiles.get(10, 20).unwrap().active);
		// The moved tile falls to the bottom of the in-world margin.
		assert!(!world.tiles.get(11, 20).unwrap().active);
		assert_eq!(world.tiles.get(11, 29).unwrap().tile_type, 53);
		assert!(world.tiles.get(11, 29).unwrap().active);
	}

	#[test]
	fn sand_slide_skips_the_underground_desert() {
		let mut world = World::new(40, 40, 123);
		world.gen.underground_desert_x = 0;
		world.gen.underground_desert_width = 40;
		for y in 20..22 {
			let tile = world.tiles.get_mut(10, y).unwrap();
			tile.active = true;
			tile.tile_type = 53;
		}

		sand_slide(&mut world);

		assert!(world.tiles.get(10, 20).unwrap().active);
	}
}
