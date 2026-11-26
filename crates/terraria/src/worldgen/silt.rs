//! Pass 25: `Silt` (the 26th pass).
//!
//! Ports the inline `GenPassNameID.Silt` callback and the `WorldGen.TileRunner`
//! calls it makes: silt (`123`), `addTile = false`, zero speeds,
//! `noYChange = false`, `overRide = true`, `ignoreTileType = -1`.
//!
//! Only the normal-seed branches are reachable: `Skyblock.denyAllGeneration`
//! and `remixWorldGen` are false. Unlike `DirtToMud`, sand is not ignored by
//! `TileRunner`; sand above `Main.worldSurface` is kept by the `flag4` switch
//! after the distance draw.

use super::World;
use crate::utilities::UnifiedRandom;

const SILT: u16 = 123;
const SAND: u16 = 53;

/// `Main.tileFrameImportant && !Main.tileCut` for the tile types that exist
/// after pass 25. Those tiles are skipped before the distance draw. The other
/// frame-important types present (`484`, `485`) are also `tileCut`, so they are
/// not skipped.
const FRAME_IMPORTANT: [u16; 3] = [165, 187, 751];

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

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let high_rock = world.gen.rock_layer_high as i32;

	// C# casts the int product to `float` before multiplying.
	let count = ((max_x * max_y) as f32 * 0.0001) as i32;
	for _ in 0..count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(high_rock, max_y);
		let tile = world
			.tiles
			.get(x, y)
			.expect("Silt start point is inside the world");
		if tile.wall != 187 && tile.wall != 216 {
			let strength = rng.next_range(5, 12);
			let steps = rng.next_range(15, 50);
			tile_runner(world, rng, x, y, f64::from(strength), steps);
		}
	}

	let count = ((max_x * max_y) as f32 * 0.0005) as i32;
	for _ in 0..count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(high_rock, max_y);
		let tile = world
			.tiles
			.get(x, y)
			.expect("Silt start point is inside the world");
		if tile.wall != 187 && tile.wall != 216 {
			let strength = rng.next_range(2, 5);
			let steps = rng.next_range(2, 5);
			tile_runner(world, rng, x, y, f64::from(strength), steps);
		}
	}
}

/// `WorldGen.TileRunner` for the silt call above.
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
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
		// The `type == 59` stop above the world and the rock-layer Y clamp are
		// only for `DirtToMud`; silt (`123`) does not take them.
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

				// Frame-important, non-cut tiles are skipped before the
				// distance draw, so they consume no RNG.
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

				let mut keep_type = false;
				if active {
					// `Main.tileStone[123]` is false, so this adds nothing.
					if !can_be_cleared(tile_type) {
						keep_type = true;
					}
					match tile_type {
						// `DirtToMud` (`type == 59`) keeps sand only inside the
						// underground desert; silt keeps it above the surface.
						SAND => {
							if f64::from(l) < world_surface {
								keep_type = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							keep_type = true;
						}
						// `TileID.Sets.Ore[123]` is false.
						396 | 397 => {
							keep_type = true;
						}
						// The stone and sandstone/fossil cases only fire for
						// `type == 59`.
						_ => {}
					}
				}

				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");
				if !keep_type {
					tile.tile_type = SILT;
				}
				// `addTile` is false, so the active flag stays as it was.
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `num > 50` is false for silt, so the extra-step chain never runs.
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
	use super::{apply_pass, can_be_cleared, tile_runner, SAND, SILT};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn air_gets_the_type_but_stays_inactive() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 6.0, 4);

		let air = world.tiles.get(20, 20).unwrap();
		assert_eq!(air.tile_type, SILT);
		assert!(!air.active);
	}

	#[test]
	fn sand_above_the_surface_is_kept_and_below_is_replaced() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 21.0;
		for y in [20, 22] {
			let tile = world.tiles.get_mut(20, y).unwrap();
			tile.active = true;
			tile.tile_type = SAND;
		}
		let mut rng = UnifiedRandom::new(3);

		tile_runner(&mut world, &mut rng, 20, 21, 8.0, 2);

		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, SAND);
		assert_eq!(world.tiles.get(20, 22).unwrap().tile_type, SILT);
	}

	#[test]
	fn frame_important_and_unclearable_tiles_survive() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		for (x, tile_type) in [(19, 165), (20, 404), (21, 367)] {
			let tile = world.tiles.get_mut(x, 20).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 2);

		assert_eq!(world.tiles.get(19, 20).unwrap().tile_type, 165);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 404);
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 367);
	}

	#[test]
	fn wall_187_and_216_skip_the_runner() {
		let mut world = World::new(200, 200, 123);
		world.gen.rock_layer_high = 100.0;
		for x in 0..200 {
			for y in 0..200 {
				world.tiles.get_mut(x, y).unwrap().wall = if x % 2 == 0 { 187 } else { 216 };
			}
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		for x in 0..200 {
			for y in 0..200 {
				assert_ne!(world.tiles.get(x, y).unwrap().tile_type, SILT);
			}
		}
	}

	#[test]
	fn can_be_cleared_matches_generation_sets() {
		assert!(can_be_cleared(59));
		assert!(can_be_cleared(2));
		assert!(!can_be_cleared(404));
		assert!(!can_be_cleared(367));
	}
}
