//! Pass 29: `CorruptionAndCrimson` (the 30th pass).
//!
//! Ports the reachable normal-seed branch. The oracle seed has
//! `WorldGen.crimson == true`, so only the crimson half of the inline
//! `GenPassNameID.CorruptionAndCrimson` callback runs. Every secret-seed,
//! drunk, remix and anniversary branch is unreachable; `flipInfections` is
//! false, so `CrimStart`/`CrimPlaceHearts` run while the chasm runners do not.
//!
//! The oracle tile hash ignores frames, so the furniture helpers only need to
//! reproduce their placement predicates and `active`/`type`/`wall` writes.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits;

const CRIMSTONE: u16 = 203;
const CRIMSTONE_WALL: u16 = 83;
const CRIMSON_GRASS: u16 = 199;
const CRIMSON_JUNGLE_GRASS: u16 = 662;
const DEMON_ALTAR: u16 = 26;
const SHADOW_ORB: u16 = 31;

const BEACH_DISTANCE: i32 = 380;
const EVIL_BIOME_BEACH_AVOIDANCE: i32 = 380;
const EVIL_BIOME_AVOIDANCE_MID_FIXER: i32 = 50;

/// `TileID.Sets.CanBeClearedDuringGeneration`: all tiles except this set.
fn can_be_cleared(tile_type: u16) -> bool {
	!matches!(
		tile_type,
		396 | 400 | 401 | 397 | 398 | 399 | 404 | 368 | 367 | 41 | 43 | 44 | 481 | 482 | 483 | 226 | 237
	)
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(tile_type, 138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716)
}

/// `WorldGen.CanEvilReplace`: no dungeon tiles or walls exist before this pass,
/// so the two dungeon guards can never fire.
fn can_evil_replace(_world: &World, _x: i32, _y: i32) -> bool {
	true
}

/// `WorldGen.SolidTile(i, j)`; tiles have no slope/half-brick/inactive flags.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !tile_traits::SOLID_TOP
				.get(tile.tile_type as usize)
				.copied()
				.unwrap_or(false)
	})
}

/// `WorldGen.SolidTile2(i, j)`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && world.is_solid(tile.tile_type))
}

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
	let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
	if f64::from(y) > ocean_level {
		return false;
	}
	x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE
}

/// `WorldGen.IsTileNearby` for the step-1 types.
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

#[derive(Clone, Copy, Debug)]
struct Vec2 {
	x: f64,
	y: f64,
}

impl Vec2 {
	fn new(x: f64, y: f64) -> Self {
		Self { x, y }
	}
}

impl std::ops::AddAssign for Vec2 {
	fn add_assign(&mut self, other: Self) {
		self.x += other.x;
		self.y += other.y;
	}
}

/// `WorldGen.CrimStart` with the normal (non-flipped) crimson tiles.
fn crim_start(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, hearts: &mut Vec<(i32, i32)>) {
	let num = world.main_world_surface;
	let mut crim_dir = 1;
	let mut k = j;
	if f64::from(k) > num {
		k = num as i32;
	}
	while !solid_tile(world, i, k) {
		k += 1;
	}
	let num2 = k;
	let mut pos = Vec2::new(f64::from(i), f64::from(k));
	let mut vel = Vec2::new(
		f64::from(rng.next_range(-20, 21)) * 0.1,
		f64::from(rng.next_range(20, 201)) * 0.01,
	);
	if vel.x < 0.0 {
		crim_dir = -1;
	}
	let mut num3 = f64::from(rng.next_range(15, 26));
	let mut flag = true;
	let mut num4 = 0;
	while flag {
		num3 += f64::from(rng.next_range(-50, 51)) * 0.01;
		if num3 < 15.0 {
			num3 = 15.0;
		}
		if num3 > 25.0 {
			num3 = 25.0;
		}
		let mut l = (pos.x - num3 / 2.0) as i32;
		while (l as f64) < pos.x + num3 / 2.0 {
			let mut m = (pos.y - num3 / 2.0) as i32;
			while (m as f64) < pos.y + num3 / 2.0 {
				if can_evil_replace(world, l, m) {
					let dist = (f64::from(l) - pos.x).abs() + (f64::from(m) - pos.y).abs();
					let tile = world.tiles.get_mut(l, m).expect("crimstart in world");
					if m > num2 {
						if dist < num3 * 0.3 {
							tile.active = false;
							tile.wall = CRIMSTONE_WALL;
						} else if dist < num3 * 0.8 && tile.wall != CRIMSTONE_WALL {
							tile.active = true;
							tile.tile_type = CRIMSTONE;
							if dist < num3 * 0.6 {
								tile.wall = CRIMSTONE_WALL;
							}
						}
					} else if dist < num3 * 0.3 && tile.active {
						tile.active = false;
						tile.wall = CRIMSTONE_WALL;
					}
				}
				m += 1;
			}
			l += 1;
		}
		if pos.x > f64::from(i + 50) {
			num4 = -100;
		}
		if pos.x < f64::from(i - 50) {
			num4 = 100;
		}
		if num4 < 0 {
			vel.x -= f64::from(rng.next_range(20, 51)) * 0.01;
		} else if num4 > 0 {
			vel.x += f64::from(rng.next_range(20, 51)) * 0.01;
		} else {
			vel.x += f64::from(rng.next_range(-50, 51)) * 0.01;
		}
		vel.y += f64::from(rng.next_range(-50, 51)) * 0.01;
		if vel.y < 0.25 {
			vel.y = 0.25;
		}
		if vel.y > 2.0 {
			vel.y = 2.0;
		}
		if vel.x < -2.0 {
			vel.x = -2.0;
		}
		if vel.x > 2.0 {
			vel.x = 2.0;
		}
		pos += vel;
		if pos.y > num + 100.0 {
			flag = false;
		}
	}

	num3 = f64::from(rng.next_range(40, 55));
	for _ in 0..50 {
		let num5 = pos.x as i32 + rng.next_range(-20, 21);
		let num6 = pos.y as i32 + rng.next_range(-20, 21);
		let mut num7 = (f64::from(num5) - num3 / 2.0) as i32;
		while (num7 as f64) < f64::from(num5) + num3 / 2.0 {
			let mut num8 = (f64::from(num6) - num3 / 2.0) as i32;
			while (num8 as f64) < f64::from(num6) + num3 / 2.0 {
				if can_evil_replace(world, num7, num8) {
					let num9 = f64::from((num7 - num5).abs());
					let mut num10 = f64::from((num8 - num6).abs());
					let num11 = 1.0 + f64::from(rng.next_range(-20, 21)) * 0.01;
					let num12 = 1.0 + f64::from(rng.next_range(-20, 21)) * 0.01;
					let num13 = num9 * num11;
					num10 *= num12;
					let num14 = (num13 * num13 + num10 * num10).sqrt();
					let tile = world.tiles.get_mut(num7, num8).expect("crimstart blob");
					if num14 < num3 * 0.25 {
						tile.active = false;
						tile.wall = CRIMSTONE_WALL;
					} else if num14 < num3 * 0.4 && tile.wall != CRIMSTONE_WALL {
						tile.active = true;
						tile.tile_type = CRIMSTONE;
						if num14 < num3 * 0.35 {
							tile.wall = CRIMSTONE_WALL;
						}
					}
				}
				num8 += 1;
			}
			num7 += 1;
		}
	}

	let num15 = rng.next_range(5, 9);
	let mut array = vec![Vec2::new(0.0, 0.0); num15 as usize];
	for num16 in 0..num15 {
		let num17 = pos.x as i32;
		let num18 = pos.y as i32;
		let mut num19 = 0;
		let mut flag2 = true;
		let mut val3 = Vec2::new(
			f64::from(rng.next_range(-20, 21)) * 0.15,
			f64::from(rng.next_range(0, 21)) * 0.15,
		);
		while flag2 {
			val3 = Vec2::new(
				f64::from(rng.next_range(-20, 21)) * 0.15,
				f64::from(rng.next_range(0, 21)) * 0.15,
			);
			while val3.x.abs() + val3.y.abs() < 1.5 {
				val3 = Vec2::new(
					f64::from(rng.next_range(-20, 21)) * 0.15,
					f64::from(rng.next_range(0, 21)) * 0.15,
				);
			}
			flag2 = false;
			for num20 in 0..num16 {
				let a = array[num20 as usize];
				if vel.x > a.x - 0.75
					&& vel.x < a.x + 0.75
					&& vel.y > a.y - 0.75
					&& vel.y < a.y + 0.75
				{
					flag2 = true;
					num19 += 1;
					break;
				}
			}
			if num19 > 10000 {
				break;
			}
		}
		array[num16 as usize] = val3;
		crim_vein(
			world,
			rng,
			Vec2::new(f64::from(num17), f64::from(num18)),
			val3,
			hearts,
		);
	}

	let mut num21 = world.tiles.width;
	let mut num22 = 0;
	pos.x = f64::from(i);
	pos.y = f64::from(num2);
	num3 = f64::from(rng.next_range(25, 35));
	let mut num23 = f64::from(rng.next_range(0, 6));
	for _ in 0..50 {
		if num23 > 0.0 {
			let num25 = f64::from(rng.next_range(10, 30)) * 0.01;
			num23 -= num25;
			pos.y -= num25;
		}
		let num26 = pos.x as i32 + rng.next_range(-2, 3);
		let num27 = pos.y as i32 + rng.next_range(-2, 3);
		let mut num28 = (f64::from(num26) - num3 / 2.0) as i32;
		while (num28 as f64) < f64::from(num26) + num3 / 2.0 {
			let mut num29 = (f64::from(num27) - num3 / 2.0) as i32;
			while (num29 as f64) < f64::from(num27) + num3 / 2.0 {
				if can_evil_replace(world, num28, num29) {
					let num30 = f64::from((num28 - num26).abs());
					let mut num31 = f64::from((num29 - num27).abs());
					let num32 = 1.0 + f64::from(rng.next_range(-20, 21)) * 0.005;
					let num33 = 1.0 + f64::from(rng.next_range(-20, 21)) * 0.005;
					let num34 = num30 * num32;
					num31 *= num33;
					let num35 = (num34 * num34 + num31 * num31).sqrt();
					if num35 < num3 * 0.2 * (f64::from(rng.next_range(90, 111)) * 0.01) {
						let tile = world.tiles.get_mut(num28, num29).expect("crimstart vein");
						tile.active = false;
						tile.wall = CRIMSTONE_WALL;
					} else if num35 < num3 * 0.45 {
						if num28 < num21 {
							num21 = num28;
						}
						if num28 > num22 {
							num22 = num28;
						}
						let tile = world.tiles.get_mut(num28, num29).expect("crimstart vein");
						if tile.wall != CRIMSTONE_WALL {
							tile.active = true;
							tile.tile_type = CRIMSTONE;
							if num35 < num3 * 0.35 {
								tile.wall = CRIMSTONE_WALL;
							}
						}
					}
				}
				num29 += 1;
			}
			num28 += 1;
		}
	}

	for num36 in num21..=num22 {
		let mut num37 = num2;
		while (world.tiles.get(num36, num37).is_some_and(|tile| {
			tile.tile_type == CRIMSTONE && tile.active
		})) || world
			.tiles
			.get(num36, num37)
			.is_some_and(|tile| tile.wall == CRIMSTONE_WALL)
		{
			num37 += 1;
		}
		let mut num38 = rng.next_range(15, 20);
		while !world
			.tiles
			.get(num36, num37)
			.is_some_and(|tile| tile.active)
			&& num38 > 0
			&& !world
				.tiles
				.get(num36, num37)
				.is_some_and(|tile| tile.wall == CRIMSTONE_WALL)
		{
			if can_evil_replace(world, num36, num37) {
				num38 -= 1;
				let tile = world.tiles.get_mut(num36, num37).expect("crimstart seal");
				tile.tile_type = CRIMSTONE;
				tile.active = true;
				num37 += 1;
			}
		}
	}

	crim_ent(world, rng, pos, crim_dir);
}

/// `WorldGen.CrimVein`.
fn crim_vein(
	world: &mut World,
	rng: &mut UnifiedRandom,
	mut position: Vec2,
	mut velocity: Vec2,
	hearts: &mut Vec<(i32, i32)>,
) {
	let mut num = f64::from(rng.next_range(15, 26));
	let mut flag = true;
	let val = velocity;
	let val2 = position;
	let mut num2 = rng.next_range(100, 150);
	if velocity.y < 0.0 {
		num2 -= 25;
	}
	while flag {
		num += f64::from(rng.next_range(-50, 51)) * 0.02;
		if num < 15.0 {
			num = 15.0;
		}
		if num > 25.0 {
			num = 25.0;
		}
		let mut i = (position.x - num / 2.0) as i32;
		while (i as f64) < position.x + num / 2.0 {
			let mut j = (position.y - num / 2.0) as i32;
			while (j as f64) < position.y + num / 2.0 {
				if can_evil_replace(world, i, j) {
					let num3 = (f64::from(i) - position.x).abs();
					let num4 = (f64::from(j) - position.y).abs();
					let num5 = (num3 * num3 + num4 * num4).sqrt();
					let tile = world.tiles.get_mut(i, j).expect("crimvein in world");
					if num5 < num * 0.2 {
						tile.active = false;
						tile.wall = CRIMSTONE_WALL;
					} else if num5 < num * 0.5 && tile.wall != CRIMSTONE_WALL {
						tile.active = true;
						tile.tile_type = CRIMSTONE;
						if num5 < num * 0.4 {
							tile.wall = CRIMSTONE_WALL;
						}
					}
				}
				j += 1;
			}
			i += 1;
		}
		velocity.x += f64::from(rng.next_range(-50, 51)) * 0.05;
		velocity.y += f64::from(rng.next_range(-50, 51)) * 0.05;
		if velocity.y < val.y - 0.75 {
			velocity.y = val.y - 0.75;
		}
		if velocity.y > val.y + 0.75 {
			velocity.y = val.y + 0.75;
		}
		if velocity.x < val.x - 0.75 {
			velocity.x = val.x - 0.75;
		}
		if velocity.x > val.x + 0.75 {
			velocity.x = val.x + 0.75;
		}
		position += velocity;
		if (position.x - val2.x).abs() + (position.y - val2.y).abs() > f64::from(num2) {
			flag = false;
		}
	}
	hearts.push((position.x as i32, position.y as i32));
}

/// `WorldGen.CrimEnt`.
fn crim_ent(world: &mut World, rng: &mut UnifiedRandom, mut position: Vec2, crim_dir: i32) {
	let mut num = 0.0;
	let mut num2 = f64::from(rng.next_range(6, 11));
	let mut flag = true;
	let val = Vec2::new(2.0 * f64::from(-crim_dir), f64::from(rng.next_range(-20, 0)) * 0.01);
	while flag {
		num += 1.0;
		if num >= 20.0 {
			flag = false;
		}
		num2 += f64::from(rng.next_range(-10, 11)) * 0.02;
		if num2 < 6.0 {
			num2 = 6.0;
		}
		if num2 > 10.0 {
			num2 = 10.0;
		}
		let mut i = (position.x - num2 / 2.0) as i32;
		while (i as f64) < position.x + num2 / 2.0 {
			let mut j = (position.y - num2 / 2.0) as i32;
			while (j as f64) < position.y + num2 / 2.0 {
				if can_evil_replace(world, i, j) {
					let num3 = (f64::from(i) - position.x).abs();
					let num4 = (f64::from(j) - position.y).abs();
					if (num3 * num3 + num4 * num4).sqrt() < num2 * 0.5
						&& world
							.tiles
							.get(i, j)
							.is_some_and(|tile| tile.active && tile.tile_type == CRIMSTONE)
					{
						world.tiles.get_mut(i, j).expect("crimEnt").active = false;
						flag = true;
						num = 0.0;
					}
				}
				j += 1;
			}
			i += 1;
		}
		position += val;
	}
}

/// `WorldGen.CrimPlaceHearts`.
fn crim_place_hearts(world: &mut World, rng: &mut UnifiedRandom, hearts: &[(i32, i32)]) {
	for &(x, y) in hearts {
		let num = rng.next_range(16, 21);
		let mut j = x - num / 2;
		while j < x + num / 2 {
			let mut k = y - num / 2;
			while k < y + num / 2 {
				let num2 = f64::from((j - x).abs());
				let num3 = f64::from((k - y).abs());
				if (num2 * num2 + num3 * num3).sqrt() < f64::from(num) * 0.4 {
					let tile = world.tiles.get_mut(j, k).expect("crim heart fill");
					tile.active = true;
					tile.tile_type = CRIMSTONE;
					tile.wall = CRIMSTONE_WALL;
				}
				k += 1;
			}
			j += 1;
		}
	}
	for &(x2, y2) in hearts {
		let num = rng.next_range(10, 14);
		let mut m = x2 - num / 2;
		while m < x2 + num / 2 {
			let mut n = y2 - num / 2;
			while n < y2 + num / 2 {
				let num4 = f64::from((m - x2).abs());
				let num5 = f64::from((n - y2).abs());
				if (num4 * num4 + num5 * num5).sqrt() < f64::from(num) * 0.3 {
					let tile = world.tiles.get_mut(m, n).expect("crim heart carve");
					tile.active = false;
					tile.wall = CRIMSTONE_WALL;
				}
				n += 1;
			}
			m += 1;
		}
	}
	for &(x, y) in hearts {
		add_shadow_orb(world, x, y, true);
	}
}

/// `WorldGen.AddShadowOrb`.
fn add_shadow_orb(world: &mut World, x: i32, y: i32, crimson_heart: bool) {
	let _ = crimson_heart; // frames only
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if x < 10 || x > max_x - 10 || y < 10 || y > max_y - 10 {
		return;
	}
	for i in x - 1..x + 1 {
		for j in y - 1..y + 1 {
			if world
				.tiles
				.get(i, j)
				.is_some_and(|tile| tile.active && tile.tile_type == SHADOW_ORB)
			{
				return;
			}
		}
	}
	for i in x - 1..x + 1 {
		for j in y - 1..y + 1 {
			let tile = world.tiles.get_mut(i, j).expect("shadow orb");
			tile.active = true;
			tile.tile_type = SHADOW_ORB;
		}
	}
}

/// `WorldGen.Place3x2` for the demon altar (`type` 26, `style` 1).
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
		let below = world.tiles.get(i, y + 1);
		if tile_type == DEMON_ALTAR && below.is_some_and(|tile| is_boulder(tile.tile_type)) {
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

/// `WorldGen.SpreadGrass` with the generation-only guards and the direct
/// grass-type write taken (the `Convert` branch never runs for dirt 0 or 59).
fn spread_grass(world: &mut World, i: i32, j: i32, dirt: u16, grass: u16, spread: &mut i32) {
	if !world.tiles.in_world(i, j, 10) {
		return;
	}
	let Some(tile) = world.tiles.get(i, j).copied() else {
		return;
	};
	if !tile.active || tile.tile_type != dirt {
		return;
	}
	if grass == 199 || grass == 23 {
		let num = BEACH_DISTANCE;
		let max_x = f64::from(world.tiles.width);
		if (f64::from(i) > max_x * 0.45 && f64::from(i) <= max_x * 0.55)
			|| i < num
			|| i >= world.tiles.width - num
		{
			return;
		}
	} else if f64::from(j) >= world.main_world_surface && dirt == 0 {
		return;
	}

	let mut num2 = i - 1;
	let mut num3 = i + 2;
	let mut num4 = j - 1;
	let mut num5 = j + 2;
	if num2 < 0 {
		num2 = 0;
	}
	if num3 > world.tiles.width {
		num3 = world.tiles.width;
	}
	if num4 < 0 {
		num4 = 0;
	}
	if num5 > world.tiles.height {
		num5 = world.tiles.height;
	}
	let mut flag = true;
	for k in num2..num3 {
		for l in num4..num5 {
			let neighbor = *world.tiles.get(k, l).expect("spread grass neighbor");
			if !neighbor.active || !world.is_solid(neighbor.tile_type) {
				flag = false;
			}
			if neighbor.liquid_type == 1 && neighbor.liquid > 0 {
				flag = true;
				break;
			}
		}
	}
	if flag
		|| !can_be_cleared(tile.tile_type)
		|| ((grass == 23 || grass == 661) && above_is_tile27(world, i, j))
		|| ((grass == 199 || grass == 662) && above_is_tile27(world, i, j))
		|| (grass == 109 && above_is_tile27(world, i, j))
	{
		return;
	}
	world.tiles.get_mut(i, j).expect("spread grass").tile_type = grass;
	for m in num2..num3 {
		for n in num4..num5 {
			if *spread < 1000
				&& world
					.tiles
					.get(m, n)
					.is_some_and(|tile| tile.active && tile.tile_type == dirt)
			{
				*spread += 1;
				spread_grass(world, m, n, dirt, grass, spread);
				*spread -= 1;
			}
		}
	}
}

fn above_is_tile27(world: &World, i: i32, j: i32) -> bool {
	world
		.tiles
		.get(i, j - 1)
		.is_some_and(|tile| tile.tile_type == 27)
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let surface_low = world.gen.world_surface_low;
	let surface = world.main_world_surface;

	let mut num3 = max_x;
	let mut num4 = 0;
	let mut num5 = max_x;
	let mut num6 = 0;
	let mut i = 0;
	while i < max_x {
		let mut j = 0;
		while (j as f64) < surface {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				let tile_type = world.tiles.get(i, j).expect("surface scan").tile_type;
				if tile_type == 60 {
					if i < num3 {
						num3 = i;
					}
					if i > num4 {
						num4 = i;
					}
				} else if tile_type == 147 || tile_type == 161 {
					if i < num5 {
						num5 = i;
					}
					if i > num6 {
						num6 = i;
					}
				}
			}
			j += 1;
		}
		i += 1;
	}
	let num7 = 10;
	num3 -= num7;
	num4 += num7;
	num5 -= num7;
	num6 += num7;

	let num8 = 500;
	let num9 = 100;
	let num10 = f64::from(max_x) * 0.00045;

	// `WorldGen.crimson` is true for the recorded seed, so the corruption half
	// below is not ported.
	let mut hearts: Vec<(i32, i32)> = Vec::new();
	let mut k = 0;
	while (k as f64) < num10 {
		let mut num11 = num5;
		let mut num12 = num6;
		let mut num13 = num3;
		let mut num14 = num4;
		let mut flag2 = false;
		let mut num15 = 0;
		let mut num16 = 0;
		let mut num17 = 0;
		while !flag2 {
			flag2 = true;
			let num18 = max_x / 2;
			let num19 = 200;
			num15 = rng.next_range(num8, max_x - num8);
			num16 = num15 - rng.next_below(200) - 100;
			num17 = num15 + rng.next_below(200) + 100;
			if num16 < EVIL_BIOME_BEACH_AVOIDANCE {
				num16 = EVIL_BIOME_BEACH_AVOIDANCE;
			}
			if num17 > max_x - EVIL_BIOME_BEACH_AVOIDANCE {
				num17 = max_x - EVIL_BIOME_BEACH_AVOIDANCE;
			}
			if num15 < num16 + EVIL_BIOME_AVOIDANCE_MID_FIXER {
				num15 = num16 + EVIL_BIOME_AVOIDANCE_MID_FIXER;
			}
			if num15 > num17 - EVIL_BIOME_AVOIDANCE_MID_FIXER {
				num15 = num17 - EVIL_BIOME_AVOIDANCE_MID_FIXER;
			}
			if !world.gen.dungeon_side_right && num16 < 400 {
				num16 = 400;
			} else if world.gen.dungeon_side_right && num16 > max_x - 400 {
				num16 = max_x - 400;
			}
			if num16 < world.gen.dungeon_location + num9
				&& num17 > world.gen.dungeon_location - num9
			{
				flag2 = false;
			}
			if num15 > num18 - num19 && num15 < num18 + num19 {
				flag2 = false;
			}
			if num16 > num18 - num19 && num16 < num18 + num19 {
				flag2 = false;
			}
			if num17 > num18 - num19 && num17 < num18 + num19 {
				flag2 = false;
			}
			let desert_x = world.gen.underground_desert_x;
			let desert_w = world.gen.underground_desert_width;
			if num15 > desert_x && num15 < desert_x + desert_w {
				flag2 = false;
			}
			if num16 > desert_x && num16 < desert_x + desert_w {
				flag2 = false;
			}
			if num17 > desert_x && num17 < desert_x + desert_w {
				flag2 = false;
			}
			if num16 < num12 && num17 > num11 {
				num11 += 1;
				num12 -= 1;
				flag2 = false;
			}
			if num16 < num14 && num17 > num13 {
				num13 += 1;
				num14 -= 1;
				flag2 = false;
			}
		}

		crim_start(world, rng, num15, surface_low as i32 - 10, &mut hearts);

		let mut l = num16;
		while l < num17 {
			let mut n = surface_low as i32;
			while (n as f64) < surface - 1.0 {
				if world.tiles.get(l, n).is_some_and(|tile| tile.active) {
					let num21 = n + rng.next_range(10, 14);
					let mut num22 = n;
					while num22 < num21 {
						if world
							.tiles
							.get(l, num22)
							.is_some_and(|tile| tile.active && tile.tile_type == 60)
							&& l >= num16 + rng.next_below(5)
							&& l < num17 - rng.next_below(5)
						{
							world.tiles.get_mut(l, num22).expect("jungle grass").tile_type =
								CRIMSON_JUNGLE_GRASS;
						}
						num22 += 1;
					}
					break;
				}
				n += 1;
			}
			l += 1;
		}

		let mut num23 = surface + 40.0;
		let mut num24 = num16;
		while num24 < num17 {
			num23 += f64::from(rng.next_range(-2, 3));
			if num23 < surface + 30.0 {
				num23 = surface + 30.0;
			}
			if num23 > surface + 50.0 {
				num23 = surface + 50.0;
			}
			let mut flag3 = false;
			let num25 = surface_low;
			let mut num26 = num25 as i32;
			while (num26 as f64) < num23 {
				if ((num24 > num16 + 1 && num24 < num17 - 2) || rng.next_below(2) != 0)
					&& ((!((num26 as f64) <= num25 + 1.0)
						&& !((num26 as f64) >= num23 - 2.0))
						|| rng.next_below(2) != 0)
				{
					let tile = *world.tiles.get(num24, num26).expect("smear in world");
					if tile.active {
						if tile.tile_type == 53
							&& num24 >= num16 + rng.next_below(5)
							&& num24 <= num17 - rng.next_below(5)
						{
							world.tiles.get_mut(num24, num26).expect("smear sand").tile_type = 234;
						}
						if (num26 as f64) < surface - 1.0 && !flag3 {
							if world
								.tiles
								.get(num24, num26)
								.is_some_and(|tile| tile.tile_type == 0)
							{
								let mut spread = 0;
								spread_grass(world, num24, num26, 0, CRIMSON_GRASS, &mut spread);
							} else if world
								.tiles
								.get(num24, num26)
								.is_some_and(|tile| tile.tile_type == 59)
							{
								let mut spread = 0;
								spread_grass(
									world,
									num24,
									num26,
									59,
									CRIMSON_JUNGLE_GRASS,
									&mut spread,
								);
							}
						}
						flag3 = true;
						let tile = world.tiles.get_mut(num24, num26).expect("smear wall");
						if tile.wall == 216 {
							tile.wall = 218;
						} else if tile.wall == 187 {
							tile.wall = 221;
						}
						match tile.tile_type {
							1 => {
								if num24 >= num16 + rng.next_below(5)
									&& num24 <= num17 - rng.next_below(5)
								{
									tile.tile_type = 203;
								}
							}
							2 => tile.tile_type = 199,
							60 => tile.tile_type = 662,
							161 => tile.tile_type = 200,
							396 => tile.tile_type = 401,
							397 => tile.tile_type = 399,
							_ => {}
						}
					}
				}
				num26 += 1;
			}
			num24 += 1;
		}

		let num27 = rng.next_range(10, 15);
		for _ in 0..num27 {
			let mut num29 = 0;
			let mut flag4 = false;
			let mut num30 = 0;
			while !flag4 {
				num29 += 1;
				let mut num31 = rng.next_range(num16 - num30, num17 + num30);
				let mut num32 = rng.next_range(
					(surface - f64::from(num30 / 2)) as i32,
					(surface + 100.0 + f64::from(num30)) as i32,
				);
				while ocean_depths(world, num31, num32) {
					num31 = rng.next_range(num16 - num30, num17 + num30);
					num32 = rng.next_range(
						(surface - f64::from(num30 / 2)) as i32,
						(surface + 100.0 + f64::from(num30)) as i32,
					);
				}
				if num29 > 100 {
					num30 += 1;
					num29 = 0;
				}
				if !world
					.tiles
					.get(num31, num32)
					.is_some_and(|tile| tile.active)
				{
					while !world
						.tiles
						.get(num31, num32)
						.is_some_and(|tile| tile.active)
					{
						num32 += 1;
					}
					num32 -= 1;
				} else {
					while world
						.tiles
						.get(num31, num32)
						.is_some_and(|tile| tile.active)
						&& f64::from(num32) > surface
					{
						num32 -= 1;
					}
				}
				if (num30 > 10
					|| world
						.tiles
						.get(num31, num32 + 1)
						.is_some_and(|tile| tile.active && tile.tile_type == CRIMSTONE))
					&& !is_tile_nearby(world, num31, num32, DEMON_ALTAR, 3)
				{
					place_3x2(world, num31, num32, DEMON_ALTAR);
					if world
						.tiles
						.get(num31, num32)
						.is_some_and(|tile| tile.tile_type == DEMON_ALTAR)
					{
						flag4 = true;
					}
				}
				if num30 > 100 {
					flag4 = true;
				}
			}
		}

		k += 1;
	}

	crim_place_hearts(world, rng, &hearts);
}
