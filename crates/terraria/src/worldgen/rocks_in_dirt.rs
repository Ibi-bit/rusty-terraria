//! Pass 7: `RocksInDirt`.
//!
//! Ports the inline `GenPassNameID.RocksInDirt` callback and the `WorldGen.TileRunner`
//! path it uses. Only the normal-seed branches are reachable:
//! `Skyblock.denyAllGeneration` is false; `drunkWorldGen`, `remixWorldGen` and
//! `getGoodWorldGen` are false, so `TileRunner` never scales `strength`/`steps`.

use super::World;
use crate::utilities::UnifiedRandom;

pub(super) const STONE: u16 = 1;
const SAND: u16 = 53;
const CLAY: u16 = 40;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let low_surface = world.gen.world_surface_low as i32;
	let high_surface = world.gen.world_surface_high as i32;
	let high_rock = world.gen.rock_layer_high as i32;

	let mut count = f64::from(max_x * max_y) * 0.00015;
	let mut i = 0;
	while f64::from(i) < count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(0, low_surface + 1);
		let strength = rng.next_range(4, 15);
		let steps = rng.next_range(5, 40);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(STONE));
		i += 1;
	}

	count = f64::from(max_x * max_y) * 0.0002;
	let mut j = 0;
	while f64::from(j) < count {
		let x = rng.next_range(0, max_x);
		let mut y = rng.next_range(low_surface, high_surface + 1);
		// If the tile ten above the candidate is air, redraw the depth once.
		if !world
			.tiles
			.get(x, y - 10)
			.expect("rocks-in-dirt surface probe is inside the world")
			.active
		{
			y = rng.next_range(low_surface, high_surface + 1);
		}
		let strength = rng.next_range(4, 10);
		let steps = rng.next_range(5, 30);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(STONE));
		j += 1;
	}

	count = f64::from(max_x * max_y) * 0.0045;
	let mut k = 0;
	while f64::from(k) < count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(high_surface, high_rock + 1);
		let strength = rng.next_range(2, 7);
		let steps = rng.next_range(2, 23);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(STONE));
		k += 1;
	}
}

/// `WorldGen.TileRunner` for the arguments passes 7-10 use: `addTile = false`,
/// zero speeds, `noYChange = false`, `overRide = true` and
/// `ignoreTileType = -1`, with `type` stone (1), dirt (0), clay (40) or the
/// negative hole sentinels -1/-2.
///
/// shortcut: the passes only pass strengths up to 39, so the `num > 50` chain of
/// extra steps is unreachable and omitted. Extend it when a pass passes a
/// larger strength.
pub(super) fn tile_runner(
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
	let lava_line = world.gen.lava_line;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	// The default velocities are drawn even when the speeds override them.
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;

	// `num3`'s selection draw: the flags that change it are all off.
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
				// The frame-important / ignore-tile tests before this draw are
				// false for every tile type passes 0-7 produce (0, 1 and 53),
				// so C# always reaches the distance draw.
				let limit = strength
					* 0.5
					* (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");

				// Negative types carve holes instead of writing a tile type.
				if tile_type < 0 {
					// Sand is never carved.
					if tile.active && tile.tile_type == SAND {
						continue;
					}
					// `-2` floods an active tile above the water line or below
					// the lava line before clearing it. The liquid type bits are
					// not in the tile hash or the `Tile` model.
					if tile_type == -2 && tile.active && (l < water_line || l > lava_line) {
						tile.liquid = u8::MAX;
					}
					tile.active = false;
					continue;
				}

				// `Main.tileStone[0]` and `[1]` are both false and
				// `CanBeClearedDuringGeneration` is true for every tile type,
				// so only the explicit switch cases can keep the old type.
				let mut keep_type = false;
				if tile.active {
					match tile.tile_type {
						SAND => {
							// Sand above `Main.worldSurface` is kept, and the
							// clay pass (`type == 40`) keeps sand at every depth.
							if tile_type == i32::from(CLAY) || f64::from(l) < world_surface {
								keep_type = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							keep_type = true;
						}
						_ => {}
					}
				}

				if !keep_type {
					tile.tile_type = tile_type as u16;
				}
				// `addTile` is false: the type is written but the tile's active
				// flag and liquid stay untouched.
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `!drunkWorldGen` short-circuits its draw, and `num > 50` is false.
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
	use super::{tile_runner, SAND, STONE};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn stone_runner_retypes_dirt_but_leaves_air_inactive() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		let dirt = world.tiles.get_mut(20, 20).unwrap();
		dirt.active = true;
		dirt.tile_type = 0;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 6.0, 8, i32::from(STONE));

		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, STONE);
		// `addTile` is false, so an air tile gets the type but stays air.
		let air = world.tiles.get(20, 19).unwrap();
		assert_eq!(air.tile_type, STONE);
		assert!(!air.active);
	}

	#[test]
	fn sand_above_the_surface_keeps_its_type() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 25.0;
		let sand = world.tiles.get_mut(20, 20).unwrap();
		sand.active = true;
		sand.tile_type = SAND;
		let mut rng = UnifiedRandom::new(3);

		tile_runner(&mut world, &mut rng, 20, 20, 6.0, 1, i32::from(STONE));

		let tile = world.tiles.get(20, 20).unwrap();
		assert_eq!(tile.tile_type, SAND);
		assert!(tile.active);
	}

	#[test]
	fn sand_below_the_surface_is_replaced() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		let sand = world.tiles.get_mut(20, 20).unwrap();
		sand.active = true;
		sand.tile_type = SAND;
		let mut rng = UnifiedRandom::new(3);

		tile_runner(&mut world, &mut rng, 20, 20, 6.0, 1, i32::from(STONE));

		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, STONE);
	}
}
