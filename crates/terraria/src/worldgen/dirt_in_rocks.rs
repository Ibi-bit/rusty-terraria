//! Pass 8: `DirtInRocks`.
//!
//! Ports the inline `GenPassNameID.DirtInRocks` callback. Only the normal-seed
//! branches are reachable: `Skyblock.denyAllGeneration` and `remixWorldGen` are
//! false, so the stone/dirt swap loop after the runner loop is skipped.

use super::rocks_in_dirt::tile_runner;
use super::World;
use crate::utilities::UnifiedRandom;

const DIRT: u16 = 0;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let low_rock = world.gen.rock_layer_low as i32;

	let count = f64::from(max_x * max_y) * 0.005;
	let mut i = 0;
	while f64::from(i) < count {
		let x = rng.next_range(0, max_x);
		let y = rng.next_range(low_rock, max_y);
		let strength = rng.next_range(2, 6);
		let steps = rng.next_range(2, 40);
		tile_runner(world, rng, x, y, f64::from(strength), steps, i32::from(DIRT));
		i += 1;
	}
}

#[cfg(test)]
mod tests {
	use super::{apply_pass, DIRT};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn pass_replaces_stone_below_the_rock_layer_with_dirt() {
		let mut world = World::new(200, 200, 123);
		world.gen.rock_layer_low = 100.0;
		for x in 0..200 {
			for y in 100..200 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 1;
			}
		}
		let mut rng = UnifiedRandom::new(7);

		apply_pass(&mut world, &mut rng);

		let dirt = (0..200)
			.flat_map(|x| (100..200).map(move |y| (x, y)))
			.filter(|&(x, y)| world.tiles.get(x, y).unwrap().tile_type == DIRT)
			.count();
		assert!(dirt > 0);
		// The pass's strongest runner reaches at most two tiles above its
		// starting layer; the top of the world stays untouched.
		for x in 0..200 {
			for y in 0..90 {
				assert!(!world.tiles.get(x, y).unwrap().active);
			}
		}
	}
}
