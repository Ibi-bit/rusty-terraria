//! Pass 96 (as recorded): `BeeLarvaInBeehives`.
//!
//! Ports the normal-seed `GenPassNameID.BeeLarvaInBeehives` callback. The
//! `GenVars.larvaX/Y` positions are written by the earlier `Beehives` pass;
//! this pass clears each larva stand, rebuilds its hive floor, and places the
//! 3x3 `Larva` (`231`) object with `PlaceTile`.
//!
//! `Skyblock.denyAllGeneration` is false. The pass draws no RNG: `Place3x3` and
//! `Check3x3` only rewrite frame coordinates, and the stand's floor is always
//! solid hive (`225`).

use super::World;
use crate::utilities::UnifiedRandom;

const HIVE: u16 = 225;
const LARVA: u16 = 231;

/// `WorldGen.Place3x3(x, y, 231)`: the `num == -2` branch. `AddBeeLarva` has
/// already cleared rows `y-2..=y` and made row `y+1` solid hive.
fn place3x3_larva(world: &mut World, x: i32, y: i32) {
	for i in x - 1..=x + 1 {
		for j in y - 2..=y {
			let tile = world
				.tiles
				.get_mut(i, j)
				.expect("larva placement stays inside the world");
			tile.active = true;
			tile.tile_type = LARVA;
			world
				.tiles
				.set_frame(i, j, ((i - (x - 1)) * 18) as i16, ((j - (y - 2)) * 18) as i16);
		}
	}
}

/// `WorldGen.PlaceTile(x, y, 231, mute: true)`.
///
/// `PlaceTile` first clears the inactive anchor (`Tile | TilePaint | Slope`),
/// then `Place3x3` writes the 3x3 body; the follow-up `SquareTileFrame` does
/// not change these frames.
fn place_larva(world: &mut World, x: i32, y: i32) {
	if !world
		.tiles
		.get(x, y)
		.expect("larva anchor stays inside the world")
		.active
	{
		let tile = world
			.tiles
			.get_mut(x, y)
			.expect("larva anchor stays inside the world");
		tile.tile_type = 0;
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
	}
	place3x3_larva(world, x, y);
}

/// `WorldGen.AddBeeLarva(x, y)`.
fn add_bee_larva(world: &mut World, x: i32, y: i32) {
	for i in x - 1..=x + 1 {
		for j in y - 2..=y + 1 {
			if j != y + 1 {
				world
					.tiles
					.get_mut(i, j)
					.expect("larva stand stays inside the world")
					.active = false;
				continue;
			}
			let tile = world
				.tiles
				.get_mut(i, j)
				.expect("larva stand stays inside the world");
			tile.active = true;
			tile.tile_type = HIVE;
			world.tiles.set_slope(i, j, 0);
			world.tiles.set_half_brick(i, j, false);
		}
	}
	place_larva(world, x, y);
}

/// The `GenPassNameID.BeeLarvaInBeehives` callback.
pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	for i in 0..world.gen.num_larva {
		let x = world.gen.larva_x[i];
		let y = world.gen.larva_y[i];
		add_bee_larva(world, x, y);
	}
}
