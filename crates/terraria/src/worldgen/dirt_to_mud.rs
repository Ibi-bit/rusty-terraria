//! Pass 24: `DirtToMud` (the 25th pass).
//!
//! Ports the inline `GenPassNameID.DirtToMud` callback and the
//! `WorldGen.TileRunner` call it makes: mud (`59`), `addTile = false`, zero
//! speeds, `noYChange = false`, `overRide = true`, `ignoreTileType = 53`
//! (sand).
//!
//! Only the normal-seed branches are reachable: `Skyblock.denyAllGeneration`,
//! `remixWorldGen`, `drunkWorldGen`, `getGoodWorldGen` and `GenVars.mudWall`
//! are false. The recorded hash covers tile type/active/wall/liquid, so
//! `ClearSlope` (which has no RNG) is omitted.

use super::World;
use crate::utilities::UnifiedRandom;

const MUD: u16 = 59;
const SAND: u16 = 53;
const STONE: u16 = 1;

/// `Main.tileFrameImportant && !Main.tileCut` for the tile types that exist
/// after pass 24. Those tiles are skipped before the distance draw. The other
/// frame-important types present after this pass (`484`, `485`) are also
/// `tileCut`, so they are not skipped.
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
	let low_rock = world.gen.rock_layer_low as i32;

	let count = f64::from(max_x * max_y) * 0.001;
	let mut i = 0;
	while f64::from(i) < count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(low_rock, max_y);
		let strength = rng.next_range(2, 6);
		let steps = rng.next_range(2, 40);
		tile_runner(world, rng, x, y, f64::from(strength), steps);
		i += 1;
	}
}

/// `WorldGen.TileRunner` for the mud call above.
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
	let rock_layer = world.main_rock_layer;
	let water_line = world.gen.water_line;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;

	// `num3`'s selection draw: all of its flags are off.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
		// `type == 59` stops once the runner climbs above the world.
		if val_y < 0.0 && num2 > 0.0 {
			num2 = 0.0;
		}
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

				// Frame-important, non-cut tiles and sand are skipped before the
				// distance draw, so they consume no RNG.
				if tile.active && FRAME_IMPORTANT.contains(&tile.tile_type) {
					continue;
				}
				if tile.active && tile.tile_type == SAND {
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
					if !can_be_cleared(tile_type) {
						keep_type = true;
					}
					match tile_type {
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							keep_type = true;
						}
						// `TileID.Sets.Ore[59]` is false.
						396 | 397 => {
							keep_type = true;
						}
						STONE => {
							if f64::from(l) < world_surface + f64::from(rng.next_range(-50, 50)) {
								keep_type = true;
							}
						}
						367 | 368 => {
							keep_type = true;
						}
						_ => {}
					}
				}

				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");
				if !keep_type {
					tile.tile_type = MUD;
				}
				// `addTile` is false, so the active flag stays as it was.
				if l > water_line && tile.liquid > 0 {
					tile.liquid = 0;
					tile.liquid_type = 0;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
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
		// `type == 59 && !noYChange`.
		if vel_y > 0.5 {
			vel_y = 0.5;
		}
		if vel_y < -0.5 {
			vel_y = -0.5;
		}
		if val_y < rock_layer + 100.0 {
			vel_y = 1.0;
		}
		if val_y > f64::from(max_y - 300) {
			vel_y = -1.0;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{can_be_cleared, tile_runner, MUD, SAND};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn hard_tiles_survive_and_soft_tiles_become_mud() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		world.main_rock_layer = 20.0;
		world.gen.water_line = 5;
		for (x, y, tile_type) in [(20, 20, 2), (21, 20, 404), (22, 20, 367)] {
			let tile = world.tiles.get_mut(x, y).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 21, 20, 8.0, 8);

		// Grass and dirt are replaced by mud, sandstone/fossil are kept.
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, MUD);
		assert_eq!(world.tiles.get(21, 20).unwrap().tile_type, 404);
		assert_eq!(world.tiles.get(22, 20).unwrap().tile_type, 367);
	}

	#[test]
	fn active_sand_is_not_retyped() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		world.main_rock_layer = 20.0;
		let tile = world.tiles.get_mut(20, 20).unwrap();
		tile.active = true;
		tile.tile_type = SAND;
		let mut rng = UnifiedRandom::new(3);

		tile_runner(&mut world, &mut rng, 20, 20, 8.0, 1);

		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, SAND);
	}

	#[test]
	fn can_be_cleared_matches_generation_sets() {
		assert!(can_be_cleared(59));
		assert!(can_be_cleared(2));
		assert!(!can_be_cleared(404));
		assert!(!can_be_cleared(367));
	}
}
