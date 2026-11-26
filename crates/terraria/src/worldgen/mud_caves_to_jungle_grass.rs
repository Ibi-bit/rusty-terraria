//! Pass 18: `MudCavesToJungleGrass`.
//!
//! Ports the `WorldGen.SpreadGrass` mud-to-jungle-grass conversion and the
//! `WorldGen.ScanTileColumnAndRemoveClumps` cleanup. `NotTheBees` returns
//! immediately because `notTheBees` is false, `SecretSeed.surfaceIsMushrooms`
//! is off, and no tree tiles exist before the later `Trees` passes, so
//! `TryConvertingOrKillingTreesAboveIfTheyWouldBecomeInvalid` never acts.
//! The pass consumes no RNG.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const MUD: u16 = 59;
const JUNGLE_GRASS: u16 = 60;
const TILE_COUNTER_MAX: i32 = 20;
const GRASS_SPREAD_MAX: i32 = 1000;

pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;

	// `grassSpread` is reset before every top-level `SpreadGrass` call, so each
	// top-level call gets its own recursion budget.
	for x in 0..max_x {
		for y in 0..max_y {
			if !active(world, x, y) {
				continue;
			}
			let mut grass_spread = 0;
			spread_grass(world, x, y, &mut grass_spread);
		}
	}

	for x in 10..max_x - 10 {
		scan_tile_column_and_remove_clumps(world, x);
	}
}

/// `WorldGen.SpreadGrass(i, j, dirt: 59, grass: 60)`.
///
/// Spreading only happens when the 3x3 box is not completely solid and
/// contains no lava. The `grassSpread` counter is a recursion depth limit, not
/// a global mutation budget: the C# code increments it before the recursive
/// call and decrements it afterwards.
fn spread_grass(world: &mut World, i: i32, j: i32, grass_spread: &mut i32) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	{
		let tile = world
			.tiles
			.get(i, j)
			.expect("SpreadGrass centre is inside the world");
		if !tile.active || tile.tile_type != MUD {
			return;
		}
	}

	// `isGeneratingOrLoadingWorld` is true during generation. The only early
	// return left for mud is the solidness/lava check below.
	let lava_line = world.gen.lava_line;
	let mut flag = true;
	for k in i - 1..=i + 1 {
		for l in j - 1..=j + 1 {
			let tile = world
				.tiles
				.get(k, l)
				.expect("SpreadGrass probe is inside the world");
			if !tile.active || !tile_traits::is_solid(tile.tile_type) {
				flag = false;
			}
			// `Tile.lava()` is the liquid-type bit, which `Tile` does not store.
			// `TileRunner` only fills liquid as water above `waterLine` or lava
			// below `lavaLine`, so depth identifies it.
			if tile.liquid > 0 && l > lava_line {
				flag = true;
				// The C# loop breaks the inner loop only; later rows can clear
				// `flag` again.
				break;
			}
		}
	}
	if flag || !can_be_cleared(MUD) {
		return;
	}

	// No tree tiles exist yet, so `TryConvertingOrKillingTreesAbove...` does
	// nothing. `SquareTileFrame` only writes frame data, which is not hashed.
	world
		.tiles
		.get_mut(i, j)
		.expect("SpreadGrass centre is inside the world")
		.tile_type = JUNGLE_GRASS;

	for m in i - 1..=i + 1 {
		for n in j - 1..=j + 1 {
			let is_mud = {
				let tile = world
					.tiles
					.get(m, n)
					.expect("SpreadGrass neighbour is inside the world");
				tile.active && tile.tile_type == MUD
			};
			if is_mud && *grass_spread < GRASS_SPREAD_MAX {
				*grass_spread += 1;
				spread_grass(world, m, n, grass_spread);
				*grass_spread -= 1;
			}
		}
	}
}

/// `WorldGen.ScanTileColumnAndRemoveClumps`.
fn scan_tile_column_and_remove_clumps(world: &mut World, x: i32) {
	let max_y = world.tiles.height;
	let mut num = 0;
	let mut run_y = 0;

	for i in 10..max_y - 10 {
		let qualifies = {
			let tile = world
				.tiles
				.get(x, i)
				.expect("scan column is inside the world");
			tile.active
				&& tile_traits::is_solid(tile.tile_type)
				&& can_be_cleared(tile.tile_type)
		};
		if qualifies {
			if num == 0 {
				run_y = i;
			}
			num += 1;
			continue;
		}
		if num > 0 && num < TILE_COUNTER_MAX {
			let (count, cells) = tile_counter(world, x, run_y);
			if count < TILE_COUNTER_MAX {
				for (kill_x, kill_y) in cells {
					world
						.tiles
						.get_mut(kill_x, kill_y)
						.expect("tileCounter cells are inside the world")
						.active = false;
				}
			}
		}
		num = 0;
	}
}

/// `WorldGen.tileCounter`: the 4-connected clearable-solid component of
/// `(x, y)`, stopped at [`TILE_COUNTER_MAX`].
fn tile_counter(world: &World, x: i32, y: i32) -> (i32, Vec<(i32, i32)>) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut cells = Vec::with_capacity(TILE_COUNTER_MAX as usize);
	let mut stack = vec![(x, y)];

	while let Some((cell_x, cell_y)) = stack.pop() {
		if cells.len() >= TILE_COUNTER_MAX as usize {
			break;
		}
		if cell_x < 5 || cell_x > max_x - 5 || cell_y < 5 || cell_y > max_y - 5 {
			continue;
		}
		let tile = world
			.tiles
			.get(cell_x, cell_y)
			.expect("tileCounter cells are inside the world");
		if !tile.active
			|| !tile_traits::is_solid(tile.tile_type)
			|| !can_be_cleared(tile.tile_type)
		{
			continue;
		}
		if cells.contains(&(cell_x, cell_y)) {
			continue;
		}
		cells.push((cell_x, cell_y));
		stack.push((cell_x - 1, cell_y));
		stack.push((cell_x + 1, cell_y));
		stack.push((cell_x, cell_y - 1));
		stack.push((cell_x, cell_y + 1));
	}

	(cells.len() as i32, cells)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.expect("pass loop is inside the world")
		.active
}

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

#[cfg(test)]
mod tests {
	use super::{
		can_be_cleared, scan_tile_column_and_remove_clumps, spread_grass, tile_counter,
	};
	use crate::worldgen::World;

	fn set(world: &mut World, x: i32, y: i32, tile_type: u16) {
		let tile = world.tiles.get_mut(x, y).unwrap();
		tile.active = true;
		tile.tile_type = tile_type;
	}

	fn clear(world: &mut World, x: i32, y: i32) {
		let tile = world.tiles.get_mut(x, y).unwrap();
		tile.active = false;
		tile.tile_type = 0;
		tile.liquid = 0;
		tile.liquid_type = 0;
	}

	#[test]
	fn exposed_mud_becomes_jungle_grass_but_enclosed_mud_stays() {
		let mut world = World::new(40, 40, 1);
		for dx in -1..=1 {
			for dy in -1..=1 {
				set(
					&mut world,
					20 + dx,
					20 + dy,
					if dx == 0 && dy == 0 { 59 } else { 1 },
				);
			}
		}
		set(&mut world, 25, 20, 59);

		let mut grass_spread = 0;
		spread_grass(&mut world, 20, 20, &mut grass_spread);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 59);

		spread_grass(&mut world, 25, 20, &mut grass_spread);
		assert_eq!(world.tiles.get(25, 20).unwrap().tile_type, 60);
	}

	#[test]
	fn spread_recurses_through_connected_mud() {
		let mut world = World::new(40, 40, 1);
		for y in 20..26 {
			set(&mut world, 20, y, 59);
		}

		let mut grass_spread = 0;
		spread_grass(&mut world, 20, 20, &mut grass_spread);

		for y in 20..26 {
			assert_eq!(world.tiles.get(20, y).unwrap().tile_type, 60, "row {y}");
		}
	}

	#[test]
	fn recursion_stops_at_the_grass_spread_cap() {
		// A straight chain: the top call (depth 0) plus 1000 nested calls
		// convert 1001 tiles; the 1002nd stays mud.
		let mut world = World::new(1200, 40, 1);
		for x in 10..1110 {
			set(&mut world, x, 20, 59);
		}

		let mut grass_spread = 0;
		spread_grass(&mut world, 10, 20, &mut grass_spread);

		assert_eq!(world.tiles.get(1010, 20).unwrap().tile_type, 60);
		assert_eq!(world.tiles.get(1011, 20).unwrap().tile_type, 59);
		let remaining = (10..1110)
			.filter(|x| world.tiles.get(*x, 20).unwrap().tile_type == 59)
			.count();
		assert_eq!(remaining, 99);
	}

	#[test]
	fn lava_in_the_last_scanned_row_blocks_conversion() {
		let mut world = World::new(40, 40, 1);
		world.gen.lava_line = 10;
		set(&mut world, 20, 20, 59);
		let lava = world.tiles.get_mut(21, 20).unwrap();
		lava.active = false;
		lava.liquid = 255;

		let mut grass_spread = 0;
		spread_grass(&mut world, 20, 20, &mut grass_spread);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 59);
	}

	#[test]
	fn lava_in_an_earlier_row_is_cleared_by_a_later_open_row() {
		// The C# loop breaks only the inner loop, so a later row can clear
		// `flag` and allow the conversion even though lava is present.
		let mut world = World::new(40, 40, 1);
		world.gen.lava_line = 10;
		set(&mut world, 20, 20, 59);
		let lava = world.tiles.get_mut(19, 20).unwrap();
		lava.active = false;
		lava.liquid = 255;

		let mut grass_spread = 0;
		spread_grass(&mut world, 20, 20, &mut grass_spread);
		assert_eq!(world.tiles.get(20, 20).unwrap().tile_type, 60);
	}

	#[test]
	fn scan_kills_a_short_clump() {
		let mut world = World::new(60, 60, 1);
		for y in 20..23 {
			set(&mut world, 20, y, 1);
		}

		scan_tile_column_and_remove_clumps(&mut world, 20);

		for y in 20..23 {
			assert!(!world.tiles.get(20, y).unwrap().active, "row {y}");
		}
	}

	#[test]
	fn scan_leaves_a_run_of_twenty() {
		let mut world = World::new(60, 60, 1);
		for y in 20..40 {
			set(&mut world, 20, y, 1);
		}

		scan_tile_column_and_remove_clumps(&mut world, 20);

		for y in 20..40 {
			assert!(world.tiles.get(20, y).unwrap().active, "row {y}");
		}
	}

	#[test]
	fn scan_ignores_tiles_that_cannot_be_cleared() {
		let mut world = World::new(60, 60, 1);
		for y in 20..23 {
			set(&mut world, 20, y, 396);
		}
		assert!(!can_be_cleared(396));

		scan_tile_column_and_remove_clumps(&mut world, 20);

		for y in 20..23 {
			assert!(world.tiles.get(20, y).unwrap().active, "row {y}");
		}
	}

	#[test]
	fn tile_counter_stops_at_twenty() {
		let mut world = World::new(60, 60, 1);
		for y in 20..40 {
			set(&mut world, 20, y, 1);
		}

		let (count, cells) = tile_counter(&world, 20, 20);
		assert_eq!(count, 20);
		assert_eq!(cells.len(), 20);
	}

	#[test]
	fn tile_counter_ignores_out_of_bounds_and_empty_tiles() {
		let mut world = World::new(40, 40, 1);
		set(&mut world, 20, 20, 1);
		clear(&mut world, 21, 20);

		let (count, _) = tile_counter(&world, 4, 20);
		assert_eq!(count, 0);

		let (count, _) = tile_counter(&world, 20, 20);
		assert_eq!(count, 1);
	}
}
