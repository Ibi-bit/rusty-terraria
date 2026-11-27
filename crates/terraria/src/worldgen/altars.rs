//! Pass 48: `DemonAndCrimsonAltars`.
//!
//! Only the normal-seed branch is reachable: no remix, drunk, anniversary or
//! dual-dungeon world. `WorldGen.crimson` selects the altar style (frames are
//! not part of the tile hash), so placement only writes `active`/`type`.

use super::World;
use crate::utilities::UnifiedRandom;

const DEMON_ALTAR: u16 = 26;
const BEACH_DISTANCE: i32 = 380;
const SHIMMER_SAFETY_DISTANCE: f64 = 150.0;
const MAX_ATTEMPTS: i32 = 10_000;

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `WorldGen.SolidTile2(i, j)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& world.tiles.slope(x, y) == 0
			&& !world.tiles.half_brick(x, y)
			&& !world.tiles.in_active(x, y)
	})
}

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
	let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
	if f64::from(y) > ocean_level {
		return false;
	}
	x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE
}

/// `WorldGen.IsTileNearby` for the altar type (`num == 1`).
fn is_tile_nearby(world: &World, x: i32, y: i32, tile_type: u16, distance: i32) -> bool {
	for i in x - distance..=x + distance {
		for j in y - distance..=y + distance {
			if world.tiles.in_world(i, j, 0)
				&& world
					.tiles
					.get(i, j)
					.is_some_and(|tile| tile.active && tile.tile_type == tile_type)
			{
				return true;
			}
		}
	}
	false
}

/// `WorldGen.Place3x2` for the altar. Style only selects frames, which the tile
/// hash ignores.
fn place_3x2(world: &mut World, x: i32, y: i32, tile_type: u16) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if x < 5 || x > max_x - 5 || y < 5 || y > max_y - 5 {
		return;
	}
	let mut flag2 = true;
	for i in x - 1..x + 2 {
		for j in y - 1..y + 1 {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				flag2 = false;
			}
		}
		if world
			.tiles
			.get(i, y + 1)
			.is_some_and(|tile| is_boulder(tile.tile_type))
		{
			flag2 = false;
		}
		if !solid_tile2(world, i, y + 1) {
			flag2 = false;
		}
	}
	if flag2 {
		for i in x - 1..x + 2 {
			for j in y - 1..y + 1 {
				let tile = world.tiles.get_mut(i, j).expect("altar in world");
				tile.active = true;
				tile.tile_type = tile_type;
			}
		}
	}
}

/// `Vector2D.Distance`.
fn distance(x: i32, y: i32, other_x: f64, other_y: f64) -> f64 {
	let dx = f64::from(x) - other_x;
	let dy = f64::from(y) - other_y;
	(dx * dx + dy * dy).sqrt()
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	world.solid_484 = false;

	let num = (f64::from(max_x * max_y) * 3.3e-06) as i32;

	let min_y = ((world.main_world_surface * 2.0 + world.main_rock_layer) as i32) / 3;
	let max_y_range = ((world.main_rock_layer + f64::from((max_y - 350) * 2)) as i32) / 3;

	for _ in 0..num {
		let mut attempt = 0;
		while attempt < MAX_ATTEMPTS {
			let mut x = rng.next_range(281, max_x - 3 - 280);
			while f64::from(x) > f64::from(max_x) * 0.45 && f64::from(x) < f64::from(max_x) * 0.55
			{
				x = rng.next_range(281, max_x - 3 - 280);
			}
			let mut y = rng.next_range(min_y, max_y_range);

			while ocean_depths(world, x, y)
				|| distance(x, y, world.gen.shimmer_x, world.gen.shimmer_y)
					< SHIMMER_SAFETY_DISTANCE
			{
				x = rng.next_range(281, max_x - 3 - 280);
				while f64::from(x) > f64::from(max_x) * 0.45
					&& f64::from(x) < f64::from(max_x) * 0.55
				{
					x = rng.next_range(281, max_x - 3 - 280);
				}
				y = rng.next_range(min_y, max_y_range);
			}

			if !is_tile_nearby(world, x, y, DEMON_ALTAR, 3) {
				place_3x2(world, x, y, DEMON_ALTAR);
			}
			if world
				.tiles
				.get(x, y)
				.is_some_and(|tile| tile.tile_type == DEMON_ALTAR)
			{
				break;
			}
			attempt += 1;
		}
	}
}
