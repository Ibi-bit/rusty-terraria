//! Pass 12: `RockLayerCaves`.
//!
//! Ports the inline `GenPassNameID.RockLayerCaves` callback. It carves caves
//! between `rockLayerHigh` and the bottom of the world with the negative-type
//! branch of `WorldGen.TileRunner` (-1 clears tiles, -2 also floods them). Only
//! the normal-seed branches are reachable: `Skyblock.denyAllGeneration` and
//! `remixWorldGen` are false.

use super::rocks_in_dirt::tile_runner;
use super::World;
use crate::utilities::UnifiedRandom;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let rock_layer_high = world.gen.rock_layer_high;
	let high_rock_limit = rock_layer_high as i32;

	let count = (f64::from(max_x * max_y) * 0.00013) as i32;
	for _ in 0..count {
		// `GenVars.rockLayerHigh <= Main.maxTilesY` gates the whole body,
		// including every RNG draw.
		if rock_layer_high > f64::from(max_y) {
			continue;
		}

		let cave_type = if rng.next_below(10) == 0 { -2 } else { -1 };
		// Unlike `DirtLayerCaves`, strength and steps are drawn before the
		// start point.
		let strength = rng.next_range(6, 20);
		let steps = rng.next_range(50, 300);
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(high_rock_limit, max_y);
		tile_runner(world, rng, x, y, f64::from(strength), steps, cave_type);
	}
}

#[cfg(test)]
mod tests {
	use super::apply_pass;
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn rock_layer_guard_skips_the_body_and_consumes_no_rng() {
		let mut world = World::new(400, 400, 123);
		world.gen.rock_layer_high = 500.0;
		for x in 0..400 {
			for y in 100..400 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 0;
			}
		}
		let mut rng = UnifiedRandom::new(7);
		let before = rng.peek();

		apply_pass(&mut world, &mut rng);

		assert_eq!(rng.peek(), before);
		for x in 0..400 {
			for y in 100..400 {
				assert!(world.tiles.get(x, y).unwrap().active, "({x}, {y})");
			}
		}
	}

	#[test]
	fn pass_carves_a_cave_below_the_rock_layer() {
		let mut world = World::new(400, 400, 123);
		world.gen.rock_layer_high = 100.0;
		for x in 0..400 {
			for y in 100..400 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 0;
			}
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		let cleared = (0..400)
			.flat_map(|x| (100..400).map(move |y| (x, y)))
			.filter(|&(x, y)| !world.tiles.get(x, y).unwrap().active)
			.count();
		assert!(cleared > 0);
	}
}
