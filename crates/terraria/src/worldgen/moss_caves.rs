//! Pass 65: `MossAndMossCaves`.
//!
//! Ports the normal-world branch of the `GenPassNameID.MossAndMossCaves`
//! callback: neon moss biomes, the random moss patches, the lava-moss
//! conversion and the final `SpreadGrass` pass over every moss tile.
//! `remixWorldGen`, `tenthAnniversaryWorldGen`, `getGoodWorldGen`,
//! `drunkWorldGen`, `dontStarveWorldGen` and `notTheBees` are off.
//!
//! `Tile.lava()`/`Tile.shimmer()` come from TRTL v2's `liquid_type` byte.

use std::collections::HashSet;

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `WorldGen.shimmerSafetyDistance`.
const SHIMMER_SAFETY_DISTANCE: f64 = 150.0;
/// `WorldGen.maxTileCount`, set before the random moss-patch loop.
const MAX_TILE_COUNT: i32 = 2500;
/// `WorldGen.randMoss`'s neon `ushort[4]`.
const NEON_MOSS: [u16; 4] = [539, 536, 534, 625];

/// Pass-local `WorldGen.mossType`/`neonMossType`/`GenVars.mossWall`/`mossTile`.
#[derive(Clone, Copy, Debug)]
struct MossState {
	moss_type: [i32; 3],
	neon_moss_type: u16,
	moss_wall: u16,
	moss_tile: u16,
}

impl Default for MossState {
	fn default() -> Self {
		Self {
			moss_type: [0; 3],
			neon_moss_type: 0,
			moss_wall: 54,
			moss_tile: 179,
		}
	}
}

#[derive(Clone, Copy, Debug)]
struct Vec2 {
	x: f64,
	y: f64,
}

impl Vec2 {
	fn new(x: f64, y: f64) -> Self {
		Self { x, y }
	}

	fn length(self) -> f64 {
		(self.x * self.x + self.y * self.y).sqrt()
	}
}

/// `WorldGen.tileMoss`.
fn is_moss(tile_type: u16) -> bool {
	matches!(
		tile_type,
		179 | 180 | 181 | 182 | 183 | 381 | 534 | 536 | 539 | 625 | 627
	)
}

/// `Main.tileDungeon`.
fn tile_dungeon(tile_type: u16) -> bool {
	matches!(tile_type, 41 | 43 | 44 | 677 | 678 | 679)
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `TileID.Sets.CanBeClearedDuringGeneration` (only tile 1 is ever queried).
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

/// `Utils.Clamp<T>`: the maximum edge is checked first.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
	if value > max {
		max
	} else if value < min {
		min
	} else {
		value
	}
}

/// `Vector2D.Distance` from the shimmer position.
fn near_shimmer(world: &World, x: i32, y: i32) -> bool {
	let dx = f64::from(x) - world.gen.shimmer_x;
	let dy = f64::from(y) - world.gen.shimmer_y;
	(dx * dx + dy * dy).sqrt() < SHIMMER_SAFETY_DISTANCE
}

/// `WorldGen.randMoss`.
fn rand_moss(rng: &mut UnifiedRandom, state: &mut MossState) {
	state.neon_moss_type = NEON_MOSS[rng.next_below(4) as usize];
	state.moss_type[0] = rng.next_below(5);
	state.moss_type[1] = rng.next_below(5);
	while state.moss_type[1] == state.moss_type[0] {
		state.moss_type[1] = rng.next_below(5);
	}
	state.moss_type[2] = rng.next_below(5);
	while state.moss_type[2] == state.moss_type[0] || state.moss_type[2] == state.moss_type[1] {
		state.moss_type[2] = rng.next_below(5);
	}
}

/// `WorldGen.setMoss`.
fn set_moss(state: &mut MossState, x: i32, max_x: i32) {
	let x = f64::from(x);
	let max_x = f64::from(max_x);
	let num = if x < max_x * 0.334 {
		0
	} else if x < max_x * 0.667 {
		1
	} else {
		2
	};
	state.moss_wall = 54 + state.moss_type[num] as u16;
	state.moss_tile = 179 + state.moss_type[num] as u16;
}

/// `WorldGen.countTiles` scratch and result.
struct CountState {
	counted: HashSet<(i32, i32)>,
	num_tile_count: i32,
	lava_count: i32,
	ice_count: i32,
	shroom_count: i32,
	rock_count: i32,
}

impl CountState {
	fn new() -> Self {
		Self {
			counted: HashSet::new(),
			num_tile_count: 0,
			lava_count: 0,
			ice_count: 0,
			shroom_count: 0,
			rock_count: 0,
		}
	}
}

/// `WorldGen.countTiles(x, y)` with `jungle: false, lavaOk: false`.
fn count_tiles(world: &World, x: i32, y: i32) -> CountState {
	let mut state = CountState::new();
	next_count(world, x, y, &mut state);
	state
}

/// `WorldGen.nextCount`.
fn next_count(world: &World, x: i32, y: i32, state: &mut CountState) {
	if state.num_tile_count >= MAX_TILE_COUNT {
		return;
	}
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if x <= 1 || x >= max_x - 1 || y <= 1 || y >= max_y - 1 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if state.counted.contains(&(x, y)) {
		return;
	}
	let tile = world
		.tiles
		.get(x, y)
		.expect("nextCount is inside the world");
	if tile.wall == 244 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.liquid_type == 3 && tile.liquid > 0 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.wall != 0 {
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.liquid_type == 1 && tile.liquid > 0 {
		state.lava_count += 1;
		state.num_tile_count = MAX_TILE_COUNT;
		return;
	}
	if tile.active {
		if tile.tile_type == 70 {
			state.shroom_count += 1;
		}
		if tile.tile_type == 1 {
			state.rock_count += 1;
		}
		if matches!(tile.tile_type, 147 | 161) {
			state.ice_count += 1;
		}
		if matches!(tile.tile_type, 53 | 396 | 397) {
			// `sandCount` is not read by this pass.
		}
	}
	if !solid_tile(world, x, y) {
		state.counted.insert((x, y));
		state.num_tile_count += 1;
		next_count(world, x - 1, y, state);
		next_count(world, x + 1, y, state);
		next_count(world, x, y - 1, state);
		next_count(world, x, y + 1, state);
	}
}

/// `WorldGen.Spread.Moss`.
fn spread_moss(world: &mut World, state: &MossState, x: i32, y: i32) {
	if !world.tiles.in_world(x, y, 0) {
		return;
	}
	let moss_wall = state.moss_wall;
	let moss_tile = state.moss_tile;
	let mut hash_set: HashSet<(i32, i32)> = HashSet::new();
	let mut list2 = vec![(x, y)];

	while !list2.is_empty() {
		let mut list = std::mem::take(&mut list2);
		list.reverse(); // pop() below yields the C# `list[0]` order.
		while let Some(item) = list.pop() {
			let (item_x, item_y) = item;
			if !world.tiles.in_world(item_x, item_y, 1) {
				continue;
			}
			hash_set.insert(item);
			let solid = solid_tile(world, item_x, item_y);
			let wall = world
				.tiles
				.get(item_x, item_y)
				.expect("moss flood item is inside the world")
				.wall;
			if solid || wall != 0 {
				let tile = world
					.tiles
					.get_mut(item_x, item_y)
					.expect("moss flood item is inside the world");
				if tile.active {
					if tile.wall == 0 {
						tile.wall = moss_wall;
					}
					if tile.tile_type == 1 {
						tile.tile_type = moss_tile;
					}
				}
				continue;
			}
			world
				.tiles
				.get_mut(item_x, item_y)
				.expect("moss flood item is inside the world")
				.wall = moss_wall;
			for neighbor in [
				(item_x - 1, item_y),
				(item_x + 1, item_y),
				(item_x, item_y - 1),
				(item_x, item_y + 1),
			] {
				if !hash_set.contains(&neighbor) {
					list2.push(neighbor);
				}
			}
		}
	}
}

/// `WorldGen.SpreadGrass(i, j, dirt: 1, grass: moss)` with `repeat: true`.
fn spread_grass(
	world: &mut World,
	i: i32,
	j: i32,
	dirt: u16,
	grass: u16,
	repeat: bool,
	grass_spread: &mut i32,
) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	let (active, tile_type) = {
		let tile = world.tiles.get(i, j).expect("SpreadGrass is inside the world");
		(tile.active, tile.tile_type)
	};
	if !active || tile_type != dirt {
		return;
	}
	// `growGrassUnderground` is false, and `dirt != 0`, so this never returns.
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num2 = (i - 1).max(0);
	let num3 = (i + 2).min(max_x);
	let num4 = (j - 1).max(0);
	let num5 = (j + 2).min(max_y);

	let mut flag = true;
	for k in num2..num3 {
		for l in num4..num5 {
			let tile = world
				.tiles
				.get(k, l)
				.expect("SpreadGrass probe is inside the world");
			if !tile.active || !world.is_solid(tile.tile_type) {
				flag = false;
			}
			if tile.liquid_type == 1 && tile.liquid > 0 {
				flag = true;
				break;
			}
		}
	}
	if flag || !can_be_cleared(tile_type) {
		return;
	}

	// `TryConvertingOrKillingTreesAbove...` needs a tree tile directly above,
	// which the earlier passes have not placed in the moss regions.
	world
		.tiles
		.get_mut(i, j)
		.expect("SpreadGrass is inside the world")
		.tile_type = grass;

	for m in num2..num3 {
		for n in num4..num5 {
			let is_dirt = {
				let tile = world
					.tiles
					.get(m, n)
					.expect("SpreadGrass neighbour is inside the world");
				tile.active && tile.tile_type == dirt
			};
			if is_dirt && repeat && *grass_spread < 1000 {
				*grass_spread += 1;
				spread_grass(world, m, n, dirt, grass, repeat, grass_spread);
				*grass_spread -= 1;
			}
		}
	}
}

/// `WorldGen.neonMossBiome`.
fn neon_moss_biome(
	world: &mut World,
	rng: &mut UnifiedRandom,
	state: &MossState,
	i: i32,
	j: i32,
	max_y_limit: i32,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let rock_layer = world.main_rock_layer;

	let mut pos = Vec2::new(f64::from(i), f64::from(j));
	let mut vel = Vec2::new(rng.next_double() * 4.0 - 2.0, rng.next_double() * 4.0 - 2.0);
	if vel.x == 0.0 {
		vel.x = 1.0;
	}
	while vel.length() < 4.0 {
		vel.x *= 1.5;
		vel.y *= 1.5;
	}
	let mut num = f64::from(rng.next_range(60, 80));
	let mut num2 = f64::from(rng.next_range(30, 40));
	let num3 = f64::from(max_x) / 4200.0;
	num *= num3;
	num2 *= num3;

	while num2 > 0.0 {
		num *= 0.98;
		num2 -= 1.0;
		let mut num4 = (pos.x - num) as i32;
		let mut num5 = (pos.x + num) as i32;
		let mut num6 = (pos.y - num) as i32;
		let mut num7 = (pos.y + num) as i32;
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
		if f64::from(num6) < rock_layer {
			num6 = rock_layer as i32;
			if vel.y < 5.0 {
				vel.y = 5.0;
			}
		}
		if num7 > max_y_limit {
			num7 = max_y_limit;
			if vel.y > -5.0 {
				vel.y = -5.0;
			}
		}
		let num8 = num * (1.0 + rng.next_double() * 0.4 - 0.2);
		for k in num4..num5 {
			for l in num6..num7 {
				let dx = (f64::from(k) - pos.x).abs();
				let dy = (f64::from(l) - pos.y).abs();
				if (dx * dx + dy * dy).sqrt() < num8 * 0.8 && tile_type(world, k, l) == 1 {
					let open = !active_at(world, k - 1, l)
						|| !active_at(world, k + 1, l)
						|| !active_at(world, k, l - 1)
						|| !active_at(world, k, l + 1);
					if open {
						let mut grass_spread = 0;
						spread_grass(
							world,
							k - 1,
							l,
							1,
							state.neon_moss_type,
							true,
							&mut grass_spread,
						);
					}
				}
			}
		}
		pos.x += vel.x;
		pos.y += vel.y;
		vel.x += rng.next_double() * 4.0 - 2.0;
		vel.y += rng.next_double() * 4.0 - 2.0;
		vel.y = clamp(vel.y, -10.0, 10.0);
		vel.x = clamp(vel.x, -10.0, 10.0);
	}
}

/// `WorldGen.TileType`.
fn tile_type(world: &World, x: i32, y: i32) -> i32 {
	match world.tiles.get(x, y) {
		Some(tile) if tile.active => i32::from(tile.tile_type),
		_ => -1,
	}
}

fn active_at(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

/// Replays the `MossAndMossCaves` pass on `world`.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let lava_line = world.gen.lava_line;
	let water_line = world.gen.water_line;
	let rock_layer = world.main_rock_layer as i32;
	let midpoint = ((world.main_world_surface + world.main_rock_layer) as i32) / 2;

	let mut state = MossState::default();
	rand_moss(rng, &mut state);

	let num = max_x / 2100;
	let mut num2 = 0;
	let mut num3 = 0;
	while num3 < num {
		let mut num4 = rng.next_range(100, max_x - 100);
		while f64::from(num4) > f64::from(max_x) * 0.38
			&& f64::from(num4) < f64::from(max_x) * 0.62
		{
			num4 = rng.next_range(100, max_x - 100);
		}
		let num5 = rng.next_range(rock_layer + 40, lava_line - 40);
		let mut flag = false;
		let num6 = 50;
		'outer: for i in num4 - num6..=num4 + num6 {
			for j in num5 - num6..=num5 + num6 {
				if let Some(tile) = world.tiles.get(i, j) {
					if tile.active {
						let ty = tile.tile_type;
						if matches!(ty, 70 | 60 | 367 | 368 | 161 | 147 | 396 | 397)
							|| tile_dungeon(ty)
						{
							flag = true;
							break 'outer;
						}
					}
				}
			}
		}
		if flag {
			num2 += 1;
			if num2 > max_x {
				num3 += 1;
			}
		} else {
			num2 = 0;
			num3 += 1;
			neon_moss_biome(world, rng, &state, num4, num5, lava_line);
		}
	}

	let limit = (f64::from(max_x) * 0.01) as i32;
	for _ in 0..limit {
		let mut num7 = 0;
		let mut num8 = rng.next_range(200, max_x - 200);
		let mut num9 = rng.next_range(midpoint, water_line);
		if !near_shimmer(world, num8, num9) {
			let mut counts = count_tiles(world, num8, num9);
			while (counts.num_tile_count >= MAX_TILE_COUNT
				|| counts.num_tile_count < 10
				|| counts.lava_count > 0
				|| counts.ice_count > 0
				|| counts.rock_count == 0
				|| counts.shroom_count > 0)
				&& num7 < 1000
			{
				num7 += 1;
				num8 = rng.next_range(200, max_x - 200);
				num9 = rng.next_range(rock_layer + 30, max_y - 230);
				counts = count_tiles(world, num8, num9);
			}
			if num7 < 1000 {
				set_moss(&mut state, num8, max_x);
				spread_moss(world, &state, num8, num9);
			}
		}
	}

	for _l in 0..max_x {
		let num11 = rng.next_range(50, max_x - 50);
		let num12 = rng.next_range(midpoint, lava_line);
		if !near_shimmer(world, num11, num12) {
			let is_stone = world
				.tiles
				.get(num11, num12)
				.is_some_and(|tile| tile.active && tile.tile_type == 1);
			if is_stone {
				set_moss(&mut state, num11, max_x);
				world
					.tiles
					.get_mut(num11, num12)
					.expect("moss target is inside the world")
					.tile_type = state.moss_tile;
			}
		}
	}

	let mut num13 = f64::from(max_x) * 0.05;
	while num13 > 0.0 {
		let num14 = rng.next_range(50, max_x - 50);
		let num15 = rng.next_range(midpoint, lava_line);
		let exposed = exposed_stone(world, num14, num15);
		if !near_shimmer(world, num14, num15) && exposed {
			set_moss(&mut state, num14, max_x);
			world
				.tiles
				.get_mut(num14, num15)
				.expect("moss target is inside the world")
				.tile_type = state.moss_tile;
			num13 -= 1.0;
		}
	}

	let mut num13 = f64::from(max_x) * 0.065;
	while num13 > 0.0 {
		let num16 = rng.next_range(50, max_x - 50);
		let num17 = rng.next_range(water_line, max_y - 200);
		let exposed = exposed_stone(world, num16, num17);
		if exposed {
			let num18 = 25;
			let mut num19 = 0;
			for m in num16 - num18..num16 + num18 {
				for n in num17 - num18..num17 + num18 {
					if let Some(tile) = world.tiles.get(m, n) {
						if tile.liquid > 0 && tile.liquid_type == 1 {
							num19 += 1;
						}
					}
				}
			}
			if num19 > 20 {
				world
					.tiles
					.get_mut(num16, num17)
					.expect("lava moss target is inside the world")
					.tile_type = 381;
				num13 -= 1.0;
			} else {
				num13 -= 0.002;
			}
		}
		num13 -= 0.001;
	}

	for x in 0..max_x {
		for y in 0..max_y {
			let grass_type = match world.tiles.get(x, y) {
				Some(tile) if tile.active && is_moss(tile.tile_type) => tile.tile_type,
				_ => continue,
			};
			for dir in 0..4 {
				let (nx, ny) = match dir {
					0 => (x - 1, y),
					1 => (x + 1, y),
					2 => (x, y - 1),
					_ => (x, y + 1),
				};
				let mut grass_spread = 0;
				spread_grass(world, nx, ny, 1, grass_type, true, &mut grass_spread);
			}
		}
	}
}

/// `tile.active() && tile.type == 1 && one of the four neighbours is air`.
fn exposed_stone(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	tile.active
		&& tile.tile_type == 1
		&& (!active_at(world, x - 1, y)
			|| !active_at(world, x + 1, y)
			|| !active_at(world, x, y - 1)
			|| !active_at(world, x, y + 1))
}
