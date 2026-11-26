//! Pass 26: `OresAndShinies` (the 27th pass).
//!
//! Ports the inline `GenPassNameID.OresAndShinies` callback for the normal
//! (non-remix) world: the copper, iron, silver, gold and evil-ore
//! `WorldGen.TileRunner` sweeps.
//!
//! Only the normal-seed branches are reachable: `Skyblock.denyAllGeneration`,
//! `remixWorldGen`, `drunkWorldGen`, `getGoodWorldGen`,
//! `SecretSeed.noSurface` and `SecretSeed.surfaceIsInSpace` are false, and
//! `GenVars.mudWall` is false. Every call uses the default `addTile = false`,
//! zero speeds, `noYChange = false`, `overRide = true` and
//! `ignoreTileType = -1`, so ore only recolours existing tiles and never
//! changes `active` or `liquid`.

use super::World;
use crate::utilities::UnifiedRandom;

const SAND: u16 = 53;

/// `Main.tileFrameImportant && !Main.tileCut` for the tile types that exist
/// after pass 25. Those tiles are skipped before the distance draw.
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

	let low_surface = world.gen.world_surface_low as i32;
	let high_surface = world.gen.world_surface_high as i32;
	let low_rock = world.gen.rock_layer_low as i32;
	let high_rock = world.gen.rock_layer_high as i32;
	let main_rock_layer = world.main_rock_layer as i32;

	let area = f64::from(max_x * max_y);

	// `float num = 12f` and `num2` only drive `progress`, which the tile hash
	// does not see.
	let copper = world.gen.copper;
	scatter(world, rng, area * 6E-05, low_surface, high_surface, 3, 6, 2, 6, copper);
	scatter(world, rng, area * 8E-05, high_surface, high_rock, 3, 7, 3, 7, copper);
	scatter(world, rng, area * 0.0002, low_rock, max_y, 4, 9, 4, 8, copper);

	let iron = world.gen.iron;
	scatter(world, rng, area * 3E-05, low_surface, high_surface, 3, 7, 2, 5, iron);
	scatter(world, rng, area * 8E-05, high_surface, high_rock, 3, 6, 3, 6, iron);
	scatter(world, rng, area * 0.0002, low_rock, max_y, 4, 9, 4, 8, iron);

	let silver = world.gen.silver;
	scatter(world, rng, area * 2.6E-05, high_surface, high_rock, 3, 6, 3, 6, silver);
	scatter(world, rng, area * 0.00015, low_rock, max_y, 4, 9, 4, 8, silver);

	let gold = world.gen.gold;
	scatter(world, rng, area * 0.00012, low_rock, max_y, 4, 8, 4, 8, gold);

	// `!SecretSeed.noSurface && !SecretSeed.surfaceIsInSpace`.
	scatter(world, rng, area * 0.00017, 0, low_surface, 4, 9, 4, 8, silver);
	scatter(world, rng, area * 0.00012, 0, low_surface - 20, 4, 8, 4, 8, gold);

	// `drunkWorldGen` is false, so its extra ore sweeps do not run.
	let evil = if world.gen.crimson { 204 } else { 22 };
	scatter(world, rng, area * 2.25E-05, main_rock_layer, max_y, 3, 6, 4, 8, evil);
}

/// One `for` sweep of `TileRunner` calls, drawing the arguments left to right.
#[allow(clippy::too_many_arguments)]
fn scatter(
	world: &mut World,
	rng: &mut UnifiedRandom,
	count: f64,
	y_low: i32,
	y_high: i32,
	strength_min: i32,
	strength_max: i32,
	steps_min: i32,
	steps_max: i32,
	tile_type: u16,
) {
	let max_x = world.tiles.width;
	let count = count as i32;
	for _ in 0..count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(y_low, y_high);
		let strength = rng.next_range(strength_min, strength_max);
		let steps = rng.next_range(steps_min, steps_max);
		tile_runner(world, rng, x, y, f64::from(strength), steps, tile_type);
	}
}

/// `WorldGen.TileRunner` for the ore calls above.
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	tile_type: u16,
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

	// `num3`'s selection draw: all of its flags are off, so it stays 0.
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

				let (active, old_type) = {
					let tile = world
						.tiles
						.get(k, l)
						.expect("TileRunner loop bounds are inside the world");
					(tile.active, tile.tile_type)
				};

				let mut keep_type = false;
				if active {
					// `Main.tileStone[type]` is false for every type this pass
					// places, so this starts false.
					if !can_be_cleared(old_type) {
						keep_type = true;
					}
					match old_type {
						SAND => {
							if f64::from(l) < world_surface {
								keep_type = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							keep_type = true;
						}
						// `flag4 = !TileID.Sets.Ore[type]` and every placed type
						// is an ore, so this overrides an unclearable keep.
						396 | 397 => {
							keep_type = false;
						}
						// The stone and 367/368 branches only fire for `type == 59`.
						_ => {}
					}
				}

				if !keep_type {
					let tile = world
						.tiles
						.get_mut(k, l)
						.expect("TileRunner loop bounds are inside the world");
					tile.tile_type = tile_type;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `num > 50` is false for the ore strengths, so the extra-step chain
		// never runs.
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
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
	use super::{apply_pass, can_be_cleared, tile_runner, SAND};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn air_gets_the_type_but_stays_inactive() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 6.0, 4, 7);

		let air = world.tiles.get(20, 20).unwrap();
		assert_eq!(air.tile_type, 7);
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

		tile_runner(&mut world, &mut rng, 20, 21, 8.0, 2, 6);

		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, SAND);
		assert_eq!(world.tiles.get(20, 22).unwrap().tile_type, 6);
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

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 2, 9);

		assert_eq!(world.tiles.get(19, 20).unwrap().tile_type, 165);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 404);
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 367);
	}

	#[test]
	fn spike_tiles_are_replaced_by_ore() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		for (x, tile_type) in [(19, 396), (21, 397)] {
			let tile = world.tiles.get_mut(x, 20).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 2, 8);

		assert_eq!(world.tiles.get(19, 20).unwrap().tile_type, 8);
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 8);
	}

	#[test]
	fn crimson_flag_selects_the_evil_ore() {
		let mut crimson_world = World::new(1000, 1000, 123);
		let mut ebon_world = World::new(1000, 1000, 123);
		crimson_world.gen.crimson = true;
		ebon_world.gen.crimson = false;
		for world in [&mut crimson_world, &mut ebon_world] {
			world.gen.world_surface_low = 100.0;
			world.gen.world_surface_high = 300.0;
			world.gen.rock_layer_low = 300.0;
			world.gen.rock_layer_high = 600.0;
			world.main_rock_layer = 400.0;
			for x in 0..1000 {
				for y in 0..1000 {
					let tile = world.tiles.get_mut(x, y).unwrap();
					tile.active = true;
					tile.tile_type = 1;
				}
			}
		}

		apply_pass(&mut crimson_world, &mut UnifiedRandom::new(11));
		apply_pass(&mut ebon_world, &mut UnifiedRandom::new(11));

		let count = |world: &World, tile_type: u16| {
			let mut n = 0;
			for x in 0..1000 {
				for y in 0..1000 {
					if world.tiles.get(x, y).unwrap().tile_type == tile_type {
						n += 1;
					}
				}
			}
			n
		};
		assert!(count(&crimson_world, 204) > 0);
		assert_eq!(count(&crimson_world, 22), 0);
		assert!(count(&ebon_world, 22) > 0);
		assert_eq!(count(&ebon_world, 204), 0);
	}

	#[test]
	fn can_be_cleared_matches_generation_sets() {
		assert!(can_be_cleared(59));
		assert!(can_be_cleared(2));
		assert!(!can_be_cleared(404));
		assert!(!can_be_cleared(367));
	}
}
