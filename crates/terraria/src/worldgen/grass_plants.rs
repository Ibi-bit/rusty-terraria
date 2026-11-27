//! Pass 86: `GrassPlantsEvilPlantsAndPumpkinsOnSurface`.
//!
//! Ports the inline `GenPassNameID.GrassPlantsEvilPlantsAndPumpkinsOnSurface`
//! callback and the `WorldGen.PlaceTile` slice for the four plant types it
//! places (`3`, `24`, `201`, `637`). Normal generation runs:
//! `Skyblock.denySomeGeneration` is false and the Halloween secret seeds are
//! off, so the pumpkin loop is skipped.
//!
//! `SquareTileFrame` is a no-op for these placements during worldgen:
//! `TileFrameCosmetic` only runs outside `generatingWorld`, and
//! `TileFrameImportant`'s `PlantCheck` leaves a plant alone when it sits on
//! the ground type that admitted it (which `IsFitToPlaceFlowerIn` guarantees).

use super::World;
use crate::placement::is_frame_important;
use crate::utilities::UnifiedRandom;

/// `TileID.Count`.
const TILE_COUNT: u16 = 754;

/// `WallID.Sets.AllowsPlantsToGrow` true indices.
const WALLS_ALLOWING_PLANTS: [u16; 27] = [
	0, 150, 138, 145, 107, 152, 140, 139, 141, 106, 245, 315, 317, 63, 64, 65, 66, 67, 68, 69,
	81, 70, 264, 268, 265, 74, 80,
];

/// `genRand.NextFromList(6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
/// 21, 24, 27, 30, 33, 36, 39, 42)`.
const FLOWER_FRAMES: [i32; 22] = [
	6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 24, 27, 30, 33, 36, 39, 42,
];

/// The wall-branch list for plant types other than `201` and `637`.
const PLANT_FRAMES: [i32; 14] = [6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20];

/// The wall-branch list for crimson plants (`201`).
const CRIMSON_FRAMES: [i32; 16] = [
	6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20, 21, 22,
];

/// The wall-branch list for `637`.
const PLANT_637_FRAMES: [i32; 5] = [6, 7, 8, 9, 10];

const GRASS: u16 = 2;
const CORRUPT_GRASS: u16 = 23;
const CRIMSON_GRASS: u16 = 199;
const PLANT_637: u16 = 637;

fn tile(world: &World, x: i32, y: i32) -> Option<crate::world::Tile> {
	world.tiles.get(x, y).copied()
}

fn active(world: &World, x: i32, y: i32) -> bool {
	tile(world, x, y).is_some_and(|t| t.active)
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|t| t.active && !world.tiles.in_active(x, y))
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	tile(world, x, y).map_or(0, |t| t.tile_type)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	tile(world, x, y).map_or(0, |t| t.wall)
}

fn liquid(world: &World, x: i32, y: i32) -> u8 {
	tile(world, x, y).map_or(0, |t| t.liquid)
}

fn slope(world: &World, x: i32, y: i32) -> u8 {
	world.tiles.slope(x, y)
}

fn allows_plants(wall_type: u16) -> bool {
	WALLS_ALLOWING_PLANTS.contains(&wall_type)
}

/// `WorldGen.IsFitToPlaceFlowerIn(x, y, typeAttemptedToPlace)`.
fn is_fit_to_place_flower_in(world: &World, x: i32, y: i32, kind: u16) -> bool {
	if y < 1 || y > world.tiles.height - 1 {
		return false;
	}
	let Some(below) = tile(world, x, y + 1) else {
		return false;
	};
	if !below.active || slope(world, x, y + 1) != 0 || world.tiles.half_brick(x, y + 1) {
		return false;
	}
	let ground = below.tile_type;
	let wrong_grass = ground != GRASS
		&& ground != 78
		&& ground != 380
		&& ground != 477
		&& ground != 579
		|| kind != 3;
	let wrong_corrupt = ground != CORRUPT_GRASS && ground != 661 || kind != 24;
	let wrong_jungle = ground != 109 && ground != 492 || kind != 110;
	let wrong_crimson = ground != CRIMSON_GRASS && ground != 662 || kind != 201;
	if wrong_grass && wrong_corrupt && wrong_jungle && wrong_crimson {
		if ground == 633 {
			return kind == PLANT_637;
		}
		return false;
	}
	true
}

fn clear_tile(world: &mut World, x: i32, y: i32) {
	let t = world.tiles.get_mut(x, y).expect("plant target is in world");
	t.active = false;
	t.tile_type = 0;
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
}

/// The `WorldGen.PlaceTile` slice reachable from this pass. `mute` only
/// suppresses sound, and `SquareTileFrame` cannot change these plants during
/// worldgen, so placement is the whole effect.
fn place_tile(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, kind: u16) -> bool {
	if active(world, i, j) && tile_type(world, i, j) == 488 {
		return false;
	}
	if kind >= TILE_COUNT || !world.tiles.in_world(i, j, 0) {
		return false;
	}
	// Type 3/24/201/637 are in the liquid-reject list.
	if liquid(world, i, j) > 0 {
		return false;
	}

	let target_active = active(world, i, j);
	if !target_active {
		clear_tile(world, i, j);
	} else if !is_frame_important(tile_type(world, i, j)) {
		world.tiles.set_half_brick(i, j, false);
		world.tiles.set_frame(i, j, 0, 0);
	}

	if is_fit_to_place_flower_in(world, i, j, kind) {
		if kind == 24 && rng.next_below(13) == 0 {
			let t = world.tiles.get_mut(i, j).expect("plant target is in world");
			t.active = true;
			t.tile_type = 32;
		} else if kind == 201 && rng.next_below(13) == 0 {
			let t = world.tiles.get_mut(i, j).expect("plant target is in world");
			t.active = true;
			t.tile_type = 352;
		} else if matches!(tile_type(world, i, j + 1), 78 | 380 | 579) {
			let t = world.tiles.get_mut(i, j).expect("plant target is in world");
			t.active = true;
			t.tile_type = kind;
			let mut frame = rng.next_below(FLOWER_FRAMES.len() as i32);
			let mut num = FLOWER_FRAMES[frame as usize];
			if matches!(num, 21 | 24 | 27 | 30 | 33 | 36 | 39 | 42) {
				num += rng.next_below(3);
			}
			frame = num;
			world.tiles.set_frame(i, j, (frame * 18) as i16, 0);
		} else if allows_plants(wall(world, i, j)) && allows_plants(wall(world, i, j + 1)) {
			if rng.next_below(50) == 0
				|| ((kind == 24 || kind == 201) && rng.next_below(40) == 0)
			{
				let t = world.tiles.get_mut(i, j).expect("plant target is in world");
				t.active = true;
				t.tile_type = kind;
				let frame = if kind == 201 { 270 } else { 144 };
				world.tiles.set_frame(i, j, frame, 0);
			} else if rng.next_below(35) == 0 || (63..=70).contains(&wall(world, i, j)) {
				let t = world.tiles.get_mut(i, j).expect("plant target is in world");
				t.active = true;
				t.tile_type = kind;
				// The oracle always draws the generic list first, then
				// overrides it for `201` and `637`.
				let mut num = PLANT_FRAMES[rng.next_below(PLANT_FRAMES.len() as i32) as usize];
				if kind == 201 {
					num = CRIMSON_FRAMES[rng.next_below(CRIMSON_FRAMES.len() as i32) as usize];
				}
				if kind == PLANT_637 {
					num = PLANT_637_FRAMES
						[rng.next_below(PLANT_637_FRAMES.len() as i32) as usize];
				}
				world.tiles.set_frame(i, j, (num * 18) as i16, 0);
			} else {
				let t = world.tiles.get_mut(i, j).expect("plant target is in world");
				t.active = true;
				t.tile_type = kind;
				let frame = rng.next_below(6) * 18;
				world.tiles.set_frame(i, j, frame as i16, 0);
			}
		}
	}

	active(world, i, j)
}

/// `GenPassNameID.GrassPlantsEvilPlantsAndPumpkinsOnSurface`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	for x in 0..max_x {
		for y in 1..max_y {
			if tile_type(world, x, y) == GRASS && nactive(world, x, y) {
				if !active(world, x, y - 1) {
					place_tile(world, rng, x, y - 1, 3);
				}
			} else if tile_type(world, x, y) == CORRUPT_GRASS && nactive(world, x, y) {
				if !active(world, x, y - 1) {
					place_tile(world, rng, x, y - 1, 24);
				}
			} else if tile_type(world, x, y) == CRIMSON_GRASS && nactive(world, x, y) {
				if !active(world, x, y - 1) {
					place_tile(world, rng, x, y - 1, 201);
				}
			} else if tile_type(world, x, y) == 633
				&& nactive(world, x, y)
				&& !active(world, x, y - 1)
			{
				place_tile(world, rng, x, y - 1, PLANT_637);
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{is_fit_to_place_flower_in, place_tile};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	fn world_with_ground(ground: u16, wall: u16) -> World {
		let mut world = World::new(8, 8, 1);
		let below = world.tiles.get_mut(4, 5).unwrap();
		below.active = true;
		below.tile_type = ground;
		below.wall = wall;
		world.tiles.get_mut(4, 4).unwrap().wall = wall;
		world
	}

	#[test]
	fn grass_admits_a_plant_and_rejects_other_grounds() {
		let world = world_with_ground(2, 0);
		assert!(is_fit_to_place_flower_in(&world, 4, 4, 3));
		assert!(!is_fit_to_place_flower_in(&world, 4, 4, 24));
		assert!(!is_fit_to_place_flower_in(&world, 4, 4, 637));

		let world = world_with_ground(633, 0);
		assert!(is_fit_to_place_flower_in(&world, 4, 4, 637));
		assert!(!is_fit_to_place_flower_in(&world, 4, 4, 3));
	}

	#[test]
	fn a_blocked_wall_leaves_a_cleared_failed_target() {
		// Wall 2 does not allow plants, so the wall branch is skipped.
		let mut world = world_with_ground(2, 2);
		let stale = world.tiles.get_mut(4, 4).unwrap();
		stale.tile_type = 57;
		world.tiles.set_frame(4, 4, -1, -1);

		let mut rng = UnifiedRandom::new(1);
		assert!(!place_tile(&mut world, &mut rng, 4, 4, 3));
		let target = world.tiles.get(4, 4).unwrap();
		assert!(!target.active);
		assert_eq!(target.tile_type, 0);
		assert_eq!(world.tiles.frame_x(4, 4), 0);
	}

	#[test]
	fn grass_placement_sets_a_frame_multiple_of_eighteen() {
		let mut world = world_with_ground(2, 0);
		let mut rng = UnifiedRandom::new(1);
		assert!(place_tile(&mut world, &mut rng, 4, 4, 3));
		let target = world.tiles.get(4, 4).unwrap();
		assert!(target.active);
		assert_eq!(target.tile_type, 3);
		assert_eq!(world.tiles.frame_x(4, 4) % 18, 0);
	}
}
