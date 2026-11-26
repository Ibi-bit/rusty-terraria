//! Pass 38: `Shimmer` (the 39th oracle pass).
//!
//! Ports `GenPassNameID.Shimmer`, `WorldGen.ShimmerMakeBiome`,
//! `ShimmerMakeBiomeOpening`, the gem-tree branch of
//! `TryGrowingTreeByType`/`GrowTreeWithSettings`, and the `PlaceTight`
//! stalactite helper it calls. Frames are ignored (TRTL v1 has none), but every
//! RNG draw is preserved.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const STONE: u16 = 1;
const MOSSY: [u16; 11] = [182, 180, 179, 381, 183, 181, 534, 536, 539, 625, 627];
const GEM_GROUND: [u16; 15] = [
	1, 25, 117, 203, 182, 180, 179, 381, 183, 181, 534, 536, 539, 625, 627,
];
const GEM_WALLS: [i32; 22] = [
	2, 54, 55, 56, 57, 58, 59, 61, 185, 196, 197, 198, 199, 208, 209, 210, 211, 212, 213, 214, 215,
	0,
];
const PLANT_WALLS: [i32; 28] = [
	0, 150, 138, 145, 107, 152, 140, 139, 141, 106, 245, 315, 317, 63, 64, 65, 66, 67, 68, 69, 81,
	70, 264, 268, 265, 74, 80, 0,
];

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;

	let num = 50;
	let num2 = (surface + rock_layer) as i32 / 2 + num;
	let mut num3 = ((max_y - 250) * 2) as f64 + rock_layer;
	let mut num3 = num3 as i32 / 3;
	if num3 > max_y - 330 - 100 - 30 {
		num3 = max_y - 330 - 100 - 30;
	}
	if num3 <= num2 {
		num3 = num2 + 50;
	}
	let mut num4 = rng.next_range(num2, num3);
	let mut num5 = if !world.gen.dungeon_side_right {
		rng.next_range(((max_x as f64) * 0.89) as i32, max_x - 200)
	} else {
		rng.next_range(200, ((max_x as f64) * 0.11) as i32)
	};
	let num6 = surface as i32 + 150;
	let mut num7 = (rock_layer + surface + 200.0) as i32 / 2;
	if num7 <= num6 {
		num7 = num6 + 50;
	}
	let mut num8 = 0;
	while !make_biome(world, rng, num5, num4) {
		num8 += 1;
		if num8 > 20000 {
			num4 = rng.next_range(surface as i32 + 100 + 20, num3);
			num5 = if !world.gen.dungeon_side_right {
				rng.next_range(((max_x as f64) * 0.8) as i32, max_x - 200)
			} else {
				rng.next_range(200, ((max_x as f64) * 0.2) as i32)
			};
		} else {
			num4 = rng.next_range((surface + rock_layer) as i32 / 2 + 20, num3);
			num5 = if !world.gen.dungeon_side_right {
				rng.next_range(((max_x as f64) * 0.89) as i32, max_x - 200)
			} else {
				rng.next_range(200, ((max_x as f64) * 0.11) as i32)
			};
		}
	}
	let _ = num7;
	world.gen.shimmer_x = f64::from(num5);
	world.gen.shimmer_y = f64::from(num4);
}

fn in_world(world: &World, x: i32, y: i32, pad: i32) -> bool {
	world.tiles.in_world(x, y, pad)
}

fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !tile_traits::SOLID_TOP
			.get(tile.tile_type as usize)
			.copied()
			.unwrap_or(false)
}

fn common_sapling(tile_type: u16) -> bool {
	matches!(tile_type, 20 | 590 | 595 | 615)
}

fn empty_tile_check(
	world: &World,
	start_x: i32,
	end_x: i32,
	start_y: i32,
	end_y: i32,
	ignore_id: i32,
) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if start_x < 0 || end_x >= max_x || start_y < 0 || end_y >= max_y {
		return false;
	}
	let flag = ignore_id != -1 && common_sapling(ignore_id as u16);
	for x in start_x..=end_x {
		for y in start_y..=end_y {
			let tile = world.tiles.get(x, y).expect("empty check is in world");
			if !tile.active {
				continue;
			}
			match ignore_id {
				-1 => return false,
				11 if tile.tile_type != 11 => return false,
				11 => continue,
				71 if tile.tile_type != 71 => return false,
				71 => continue,
				_ => {}
			}
			if flag && !common_sapling(tile.tile_type) {
				match tile.tile_type {
					3 | 24 | 32 | 61 | 62 | 69 | 71 | 73 | 74 | 82 | 83 | 84 | 110 | 113 | 184
					| 201 | 233 | 352 | 485 | 529 | 530 | 637 | 655 => continue,
					_ => return false,
				}
			}
		}
	}
	true
}

fn fit_for_tree(tile_type: u16) -> bool {
	matches!(
		tile_type,
		2 | 23 | 60 | 70 | 109 | 147 | 199 | 477 | 492 | 633 | 661 | 662
	)
}

fn make_biome(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) -> bool {
	let num = rng.next_below(2);
	let mut num2 = 0.6;
	let mut num3 = 1.3;
	let mut num4 = 0.3;
	if num == 0 {
		num2 = 0.55;
		num3 = 2.0;
	}
	num2 *= 1.05 - rng.next_double() * 0.1;
	num3 *= 1.05 - rng.next_double() * 0.1;
	num4 *= 1.0 - rng.next_double() * 0.1;
	let num5 = rng.next_range(105, 125);
	let num6 = (f64::from(num5) * num4) as i32;
	let num7 = (f64::from(num5) * num2) as i32;
	let num8 = rng.next_range(9, 13);
	let num9 = x - num5;
	let num10 = x + num5;
	let num11 = y - num5;
	let num12 = y + num5;
	for i in num11..=num12 {
		for j in num9..=num10 {
			if !in_world(world, j, i, 50) {
				return false;
			}
			let tile = world.tiles.get(j, i).expect("biome bounds are in world");
			if tile.tile_type == 203 || tile.tile_type == 25 {
				return false;
			}
		}
	}
	let mut num13 = y;
	if rng.next_below(4) == 0 {
		num13 = y - rng.next_below(2);
	}
	let mut num14 = y - num8;
	if rng.next_below(4) == 0 {
		num14 = y - num8 - rng.next_below(2);
	}
	for k in num11..=num12 {
		for l in num9..=num10 {
			world
				.tiles
				.get_mut(l, k)
				.expect("biome body is in world")
				.liquid = 0;
			if rng.next_below(4) == 0 {
				num13 = y - rng.next_below(2);
			}
			if rng.next_below(4) == 0 {
				num14 = y - num8 + rng.next_below(2);
			}
			let mut num15 = if k <= y {
				let a = (l - x).abs() as f64 * (1.0 + rng.next_double() * 0.02);
				let b = (k - y).abs() as f64 * 1.4 * (1.0 + rng.next_double() * 0.02);
				(a * a + b * b).sqrt() as i32
			} else {
				let a = (l - x).abs() as f64 * (1.0 + rng.next_double() * 0.02);
				let b = (k - y).abs() as f64 * 1.2 * (1.0 + rng.next_double() * 0.02);
				(a * a + b * b).sqrt() as i32
			};
			if num15 < num5 {
				{
					let tile = world.tiles.get_mut(l, k).expect("biome body");
					tile.tile_type = STONE;
				}
				let left = l > num9 + 5 + rng.next_below(2);
				let right = if left {
					l < num10 - 5 - rng.next_below(2)
				} else {
					false
				};
				if left && right {
					world.tiles.get_mut(l, k).expect("biome body").active = true;
				}
				if f64::from(num15) < f64::from(num5) * 0.9 {
					world.tiles.get_mut(l, k).expect("biome body").wall = 0;
				}
			}
			let a = (l - x).abs() as f64 * (1.0 + rng.next_double() * 0.02);
			let b = (k - y).abs() as f64 * num3 * (1.0 + rng.next_double() * 0.02);
			num15 = (a * a + b * b).sqrt() as i32;
			if k > num14 && k < num13 {
				world.tiles.get_mut(l, k).expect("biome body").active = false;
			}
			if k < num13 && num15 < (f64::from(num7) * (1.0 + rng.next_double() * 0.02)) as i32 {
				world.tiles.get_mut(l, k).expect("biome body").active = false;
			}
			let a = (l - x).abs() as f64 * (1.0 + rng.next_double() * 0.02);
			let b = ((k - y).abs() * 2) as f64 * (1.0 + rng.next_double() * 0.02);
			num15 = (a * a + b * b).sqrt() as i32;
			if k < y - 1 || num15 >= (f64::from(num6) * (1.0 + rng.next_double() * 0.025)) as i32 {
				continue;
			}
			if k <= y + 2 || num15 != num6 - 1 || rng.next_below(2) != 0 {
				world.tiles.get_mut(l, k).expect("biome body").active = false;
			}
			if k >= y {
				let tile = world.tiles.get_mut(l, k).expect("biome body");
				tile.liquid = if k == y { 127 } else { 255 };
				tile.liquid_type = 3;
			}
		}
	}
	if num == 0 {
		let num9 = (f64::from(x) - f64::from(num5) * num4) as i32 - rng.next_range(-15, 1) - 5;
		let num10 = (f64::from(x) + f64::from(num5) * num4) as i32 + rng.next_range(0, 16);
		let mut m = num9;
		let mut num16 = 0;
		while m < num10 {
			let mut num17 = y - 3;
			while !world.tiles.get(m, num17).expect("ceiling scan").active {
				num17 -= 1;
			}
			num17 -= 4;
			let mut num18 = rng.next_range(5, 10);
			let mut num19 = rng.next_range(15, 21);
			let mut n = m - num18;
			while num18 > 0 {
				n = m - num18;
				while n < m + num18 {
					let tile = world.tiles.get_mut(n, num17).expect("ceiling row");
					tile.active = true;
					tile.tile_type = STONE;
					n += 1;
				}
				num16 += 1;
				if rng.next_below(3) < num16 {
					num16 = 0;
					num18 -= 1;
					m += rng.next_range(-1, 2);
				}
				if num19 <= 0 {
					num18 -= 1;
				}
				num19 -= 1;
				num17 += 1;
			}
			n -= rng.next_range(1, 3);
			for dy in 0..3 {
				let tile = world.tiles.get_mut(n, num17 - 2 + dy).expect("tip");
				tile.active = true;
				tile.tile_type = STONE;
			}
			if rng.next_below(2) == 0 {
				let tile = world.tiles.get_mut(n, num17 + 1).expect("tip");
				tile.active = true;
				tile.tile_type = STONE;
				place_tight(world, rng, n, num17 + 2);
			} else {
				place_tight(world, rng, n, num17 + 1);
			}
			m += rng.next_range(9, 14);
		}
	}
	make_biome_opening(world, rng, -1, x - num5, y, num8);
	make_biome_opening(world, rng, 1, x + num5, y, num8);
	let num20 = 70;
	for _ in 0..500 {
		let num22 = rng.next_range(x - num20, x + num20);
		let num23 = rng.next_range(y - 2, y + 3);
		let num24 = rng.next_below(7);
		let tree_tile_type = 583 + num24 as u16;
		if solid_tile(world, num22 - 1, num23) && solid_tile(world, num22 + 1, num23) {
			grow_tree_with_settings(world, rng, num22, num23, tree_tile_type);
		}
	}
	true
}

fn make_biome_opening(
	world: &mut World,
	rng: &mut UnifiedRandom,
	direction: i32,
	x: i32,
	y: i32,
	cave_opening_size: i32,
) {
	let max_x = world.tiles.width;
	let mut num = x;
	let mut y = y;
	let mut cave_opening_size = cave_opening_size - 1;
	let mut flag;
	loop {
		num += direction;
		flag = true;
		for i in (y - cave_opening_size + 1)..(y - 1) {
			if solid_tile(world, num, i) {
				flag = false;
			}
			if solid_tile(world, num + direction, i) {
				flag = false;
			}
			if solid_tile(world, num + direction * 2, i) {
				flag = false;
			}
			world.tiles.get_mut(num, i).expect("opening i").active = false;
		}
		for j in (y - cave_opening_size)..y {
			world
				.tiles
				.get_mut(num - direction, j)
				.expect("opening j")
				.active = false;
		}
		if solid_tile(world, num - direction, y - cave_opening_size - 1) {
			world
				.tiles
				.get_mut(num - direction, y - cave_opening_size - 1)
				.expect("opening wall")
				.wall = 0;
		}
		if solid_tile(world, num - direction, y) {
			world
				.tiles
				.get_mut(num - direction, y)
				.expect("opening wall 2")
				.wall = 0;
		}
		if rng.next_below(2) == 0 {
			y += rng.next_range(-1, 2);
		}
		if flag || num < 50 || num > max_x - 50 || (num - x).abs() > 100 {
			break;
		}
	}
}

fn grow_tree_with_settings(
	world: &mut World,
	rng: &mut UnifiedRandom,
	checked_x: i32,
	checked_y: i32,
	tree_type: u16,
) -> bool {
	let sapling = 590;
	let mut num = checked_y;
	while world
		.tiles
		.get(checked_x, checked_y)
		.expect("tree base")
		.active
		&& world
			.tiles
			.get(checked_x, num)
			.expect("tree sapling")
			.tile_type
			== sapling
	{
		num += 1;
	}
	for dx in -1..=1 {
		if world
			.tiles
			.get(checked_x + dx, num - 1)
			.expect("tree water")
			.liquid
			!= 0
		{
			return false;
		}
	}
	let base = *world.tiles.get(checked_x, num).expect("tree ground");
	if !base.active
		|| !GEM_GROUND.contains(&base.tile_type)
		|| !gem_wall_test(world.tiles.get(checked_x, num - 1).expect("tree wall").wall as i32)
	{
		return false;
	}
	let left = *world.tiles.get(checked_x - 1, num).expect("tree left");
	let right = *world.tiles.get(checked_x + 1, num).expect("tree right");
	if (!left.active || !GEM_GROUND.contains(&left.tile_type))
		&& (!right.active || !GEM_GROUND.contains(&right.tile_type))
	{
		return false;
	}
	let num3 = rng.next_range(7, 13);
	let num4 = num3 + 4;
	if !empty_tile_check(world, checked_x - 2, checked_x + 2, num - num4, num - 1, 20) {
		return false;
	}
	let mut flag2 = false;
	let mut flag3 = false;
	for i in (num - num3)..num {
		{
			let tile = world.tiles.get_mut(checked_x, i).expect("tree trunk");
			tile.active = true;
			tile.tile_type = tree_type;
		}
		let num5 = rng.next_below(3);
		let mut num6 = rng.next_below(10);
		if i == num - 1 || i == num - num3 {
			num6 = 0;
		}
		while ((num6 == 5 || num6 == 7) && flag2) || ((num6 == 6 || num6 == 7) && flag3) {
			num6 = rng.next_below(10);
		}
		flag2 = false;
		flag3 = false;
		if num6 == 5 || num6 == 7 {
			flag2 = true;
		}
		if num6 == 6 || num6 == 7 {
			flag3 = true;
		}
		if num6 == 5 || num6 == 7 {
			{
				let tile = world
					.tiles
					.get_mut(checked_x - 1, i)
					.expect("tree left branch");
				tile.active = true;
				tile.tile_type = tree_type;
			}
			let _num5 = rng.next_below(3);
			rng.next_below(3);
		}
		if num6 == 6 || num6 == 7 {
			{
				let tile = world
					.tiles
					.get_mut(checked_x + 1, i)
					.expect("tree right branch");
				tile.active = true;
				tile.tile_type = tree_type;
			}
			let _num5 = rng.next_below(3);
			rng.next_below(3);
		}
	}
	let mut flag4 = false;
	let mut flag5 = false;
	{
		let t = world
			.tiles
			.get(checked_x - 1, num)
			.expect("tree left ground");
		if t.active && fit_for_tree(t.tile_type) {
			flag4 = true;
		}
	}
	{
		let t = world
			.tiles
			.get(checked_x + 1, num)
			.expect("tree right ground");
		if t.active && fit_for_tree(t.tile_type) {
			flag5 = true;
		}
	}
	if rng.next_below(3) == 0 {
		flag4 = false;
	}
	if rng.next_below(3) == 0 {
		flag5 = false;
	}
	if flag5 {
		let tile = world
			.tiles
			.get_mut(checked_x + 1, num - 1)
			.expect("tree right top");
		tile.active = true;
		tile.tile_type = tree_type;
		rng.next_below(3);
	}
	if flag4 {
		let tile = world
			.tiles
			.get_mut(checked_x - 1, num - 1)
			.expect("tree left top");
		tile.active = true;
		tile.tile_type = tree_type;
		rng.next_below(3);
	}
	rng.next_below(3);
	rng.next_below(13);
	rng.next_below(3);
	true
}

fn place_tight(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let tile = *world.tiles.get(x, y).expect("place tight");
	let any_shimmer = tile.liquid > 0 && tile.liquid_type == 3;
	if !any_shimmer && (!tile.active || tile.tile_type != 231) {
		let prefer_small = rng.next_below(2) == 0;
		let variation = rng.next_below(3);
		place_unchecked_stalactite(world, x, y, prefer_small, variation);
	}
}

fn place_unchecked_stalactite(
	world: &mut World,
	x: i32,
	y: i32,
	prefer_small: bool,
	variation: i32,
) {
	let variation = variation.clamp(0, 2);
	let above = *world.tiles.get(x, y - 1).expect("stalactite above");
	if solid_tile(world, x, y - 1)
		&& !world.tiles.get(x, y).expect("stalactite").active
		&& !world.tiles.get(x, y + 1).expect("stalactite below").active
	{
		let t = above.tile_type;
		if matches!(t, 147 | 161 | 163 | 164 | 200) {
			place_stalactite(world, x, y, !prefer_small);
		}
		if t == 1 || MOSSY.contains(&t) || matches!(t, 117 | 25 | 203) {
			place_stalactite(world, x, y, !prefer_small);
		}
		if t == 225 {
			activate_stalactite(world, x, y);
		}
		if matches!(t, 396 | 397 | 368 | 367) {
			place_stalactite(world, x, y, !prefer_small);
		}
	} else {
		if !solid_tile(world, x, y + 1)
			|| world.tiles.get(x, y).expect("stalactite").active
			|| world.tiles.get(x, y - 1).expect("stalactite above").active
		{
			return;
		}
		let below = *world.tiles.get(x, y + 1).expect("stalactite ground");
		let t = below.tile_type;
		if t == 1 || MOSSY.contains(&t) || matches!(t, 117 | 25 | 203) {
			place_floor_stalactite(world, x, y, !prefer_small);
		}
		if t == 225 {
			activate_stalactite(world, x, y);
		}
		if matches!(t, 396 | 397 | 368 | 367) {
			place_floor_stalactite(world, x, y, !prefer_small);
		}
	}
	let _ = variation;
	// `CheckStalactite` only rewrites frames or kills a speleothem whose
	// supporting tile disappeared; with the ground tests above it leaves the
	// placed tile alone. The hash has no frames, so there is nothing to do.
}

fn activate_stalactite(world: &mut World, x: i32, y: i32) {
	let tile = world.tiles.get_mut(x, y).expect("stalactite");
	tile.tile_type = 165;
	tile.active = true;
}

fn place_stalactite(world: &mut World, x: i32, y: i32, double: bool) {
	activate_stalactite(world, x, y);
	if double {
		activate_stalactite(world, x, y + 1);
	}
}

fn place_floor_stalactite(world: &mut World, x: i32, y: i32, double: bool) {
	activate_stalactite(world, x, y);
	if double {
		activate_stalactite(world, x, y - 1);
	}
}

fn gem_wall_test(wall: i32) -> bool {
	PLANT_WALLS.contains(&wall) || GEM_WALLS.contains(&wall)
}
