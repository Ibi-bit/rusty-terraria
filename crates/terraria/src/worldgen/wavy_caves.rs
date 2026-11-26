//! Pass 14: `WavyCaves`.
//!
//! The inline `GenPassNameID.WavyCaves` callback is gated on
//! `dontStarveWorldGen`, which is false for normal numeric seeds. The pass and
//! its `WavyCaverer` helper are therefore unreachable here.

use super::World;
use crate::utilities::UnifiedRandom;

pub fn apply_pass(_world: &mut World, _rng: &mut UnifiedRandom) {}

#[cfg(test)]
mod tests {
	use super::apply_pass;
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn normal_seeds_do_not_consume_rng_or_change_tiles() {
		let mut world = World::new(40, 40, 1);
		let tile = world.tiles.get_mut(10, 10).unwrap();
		tile.active = true;
		tile.tile_type = 1;
		let before = world.tiles.tile_hash();
		let mut rng = UnifiedRandom::new(7);
		let peek = rng.peek();

		apply_pass(&mut world, &mut rng);

		assert_eq!(rng.peek(), peek);
		assert_eq!(world.tiles.tile_hash(), before);
	}
}
