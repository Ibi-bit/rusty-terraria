//! Pass 17: `Jungle`.
//!
//! Ports `Terraria.GameContent.Biomes.JunglePass` and the `WorldGen.TileRunner`,
//! `WorldGen.KillTile` and `WorldGen.MudWallRunner` paths it uses. Only the
//! normal-seed branches are reachable: `drunkWorldGen`, `remixWorldGen`,
//! `getGoodWorldGen`, `notTheBees`, `dontStarveWorldGen`,
//! `tenthAnniversaryWorldGen` and `SecretSeed.extraLiquid` are false.

use super::World;
use crate::utilities::UnifiedRandom;

const STONE: u16 = 1;
const SAND: u16 = 53;
const CLAY: u16 = 40;
const MUD: u16 = 59;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_scale = f64::from(max_x) / 4200.0 * 1.5;

	// `CreateStartPoint`.
	let mut x = world.gen.jungle_origin_x;
	let mut y = ((f64::from(max_y) + world.main_rock_layer) as i32) / 2;
	let mut zero_x = 0i32;
	let mut zero_y = 0i32;

	apply_random_movement(world, rng, &mut x, &mut y, 100, 100, world_scale);
	zero_x += x;
	zero_y += y;
	place_first_pass_mud(world, rng, x, y, 3, world_scale);
	place_gems_at(world, rng, x, y, 63, 2, world_scale);

	apply_random_movement(world, rng, &mut x, &mut y, 250, 150, world_scale);
	zero_x += x;
	zero_y += y;
	place_first_pass_mud(world, rng, x, y, 0, world_scale);
	place_gems_at(world, rng, x, y, 65, 2, world_scale);

	let old_x = x;
	let old_y = y;
	apply_random_movement(world, rng, &mut x, &mut y, 400, 150, world_scale);
	zero_x += x;
	zero_y += y;
	place_first_pass_mud(world, rng, x, y, -3, world_scale);
	place_gems_at(world, rng, x, y, 67, 2, world_scale);

	x = zero_x / 3;
	y = zero_y / 3;
	let num = rng.next_range((400.0 * world_scale) as i32, (600.0 * world_scale) as i32);
	let num2 = (25.0 * world_scale) as i32;
	x = x.clamp(
		world.gen.left_beach_end + num / 2 + num2,
		world.gen.right_beach_start - num / 2 - num2,
	);

	tile_runner(
		world,
		rng,
		x,
		y,
		f64::from(num),
		10_000,
		59,
		true,
		0.0,
		-20.0,
		true,
	);
	// `SecretSeed.extraLiquid` is false, and `mudWall` stays set here.
	generate_tunnel_to_surface(world, rng, x, y);

	generate_holes_in_mud_walls(world, rng);
	generate_finishing_touches(world, rng, old_x, old_y, world_scale);
}

fn apply_random_movement(
	world: &World,
	rng: &mut UnifiedRandom,
	x: &mut i32,
	y: &mut i32,
	x_range: i32,
	y_range: i32,
	world_scale: f64,
) {
	*x += rng.next_range(
		(f64::from(-x_range) * world_scale) as i32,
		1 + (f64::from(x_range) * world_scale) as i32,
	);
	*y += rng.next_range(
		(f64::from(-y_range) * world_scale) as i32,
		1 + (f64::from(y_range) * world_scale) as i32,
	);
	*y = (*y).clamp(world.main_rock_layer as i32, world.tiles.height);
}

fn place_gems_at(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	base_gem: i32,
	gem_variants: i32,
	world_scale: f64,
) {
	let span = (125.0 * world_scale) as i32;
	let mut i = 0i32;
	while f64::from(i) < 6.0 * world_scale {
		let gem_x = x + rng.next_range(-span, span);
		let gem_y = y + rng.next_range(-span, span);
		let strength = f64::from(rng.next_range(3, 7));
		let steps = rng.next_range(3, 8);
		let gem = rng.next_range(base_gem, base_gem + gem_variants);
		tile_runner(
			world, rng, gem_x, gem_y, strength, steps, gem, false, 0.0, 0.0, false,
		);
		i += 1;
	}
}

fn place_first_pass_mud(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	x_speed_scale: i32,
	world_scale: f64,
) {
	let strength =
		f64::from(rng.next_range((250.0 * world_scale) as i32, (500.0 * world_scale) as i32));
	let steps = rng.next_range(50, 150);
	let dungeon_side = if world.gen.dungeon_side_right { 1 } else { -1 };
	tile_runner(
		world,
		rng,
		x,
		y,
		strength,
		steps,
		i32::from(MUD),
		true,
		f64::from(dungeon_side * x_speed_scale),
		0.0,
		false,
	);
}

#[allow(clippy::too_many_arguments)]
fn generate_tunnel_to_surface(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;

	let mut num = f64::from(rng.next_range(5, 11));
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(10, 20)) * 0.1;
	let mut num2 = 0i32;
	let mut flag = true;

	while flag {
		if val_y < world_surface {
			let mut value = val_x as i32;
			let mut value2 = val_y as i32;
			value = value.clamp(10, max_x - 10);
			value2 = value2.clamp(10, max_y - 10);
			if value2 < 5 {
				value2 = 5;
			}
			if wall(world, value, value2) == 0
				&& !active(world, value, value2)
				&& wall(world, value, value2 - 3) == 0
				&& !active(world, value, value2 - 3)
				&& wall(world, value, value2 - 1) == 0
				&& !active(world, value, value2 - 1)
				&& wall(world, value, value2 - 4) == 0
				&& !active(world, value, value2 - 4)
				&& wall(world, value, value2 - 2) == 0
				&& !active(world, value, value2 - 2)
				&& wall(world, value, value2 - 5) == 0
				&& !active(world, value, value2 - 5)
			{
				flag = false;
			}
		}

		world.gen.jungle_x = val_x as i32;
		num += f64::from(rng.next_range(-20, 21)) * 0.1;
		if num < 5.0 {
			num = 5.0;
		}
		if num > 10.0 {
			num = 10.0;
		}
		let mut value3 = (val_x - num * 0.5) as i32;
		let mut value4 = (val_x + num * 0.5) as i32;
		let mut value5 = (val_y - num * 0.5) as i32;
		let mut value6 = (val_y + num * 0.5) as i32;
		value3 = value3.clamp(10, max_x - 10);
		value4 = value4.clamp(10, max_x - 10);
		value5 = value5.clamp(10, max_y - 10);
		value6 = value6.clamp(10, max_y - 10);

		for k in value3..value4 {
			for l in value5..value6 {
				let limit = num * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() < limit {
					kill_tile(world, k, l);
				}
			}
		}

		num2 += 1;
		if num2 > 10 && rng.next_below(50) < num2 {
			num2 = 0;
			let mut num4 = -2;
			if rng.next_below(2) == 0 {
				num4 = 2;
			}
			let strength = f64::from(rng.next_range(3, 20));
			let steps = rng.next_range(10, 100);
			tile_runner(
				world,
				rng,
				val_x as i32,
				val_y as i32,
				strength,
				steps,
				-1,
				true,
				f64::from(num4),
				0.0,
				false,
			);
		}

		val_x += vel_x;
		val_y += vel_y;
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.01;
		if vel_y > 0.0 {
			vel_y = 0.0;
		}
		if vel_y < -2.0 {
			vel_y = -2.0;
		}
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.1;
		if val_x < f64::from(i - 200) {
			vel_x += f64::from(rng.next_range(5, 21)) * 0.1;
		}
		if val_x > f64::from(i + 200) {
			vel_x -= f64::from(rng.next_range(5, 21)) * 0.1;
		}
		if vel_x > 1.5 {
			vel_x = 1.5;
		}
		if vel_x < -1.5 {
			vel_x = -1.5;
		}
	}
}

fn generate_holes_in_mud_walls(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let surface = world.gen.world_surface as i32 + 10;
	let underworld = max_y - 200;

	let mut i = 0;
	while i < max_x / 4 {
		let mut x = rng.next_range(20, max_x - 20);
		let mut y = rng.next_range(surface, underworld);
		while wall(world, x, y) != 64 && wall(world, x, y) != 15 {
			x = rng.next_range(20, max_x - 20);
			y = rng.next_range(surface, underworld);
		}
		mud_wall_runner(world, rng, x, y);
		i += 1;
	}
}

fn generate_finishing_touches(
	world: &mut World,
	rng: &mut UnifiedRandom,
	old_x: i32,
	old_y: i32,
	world_scale: f64,
) {
	let mut num = old_x;
	let mut num2 = old_y;

	let span_x = (5.0 * world_scale) as i32;
	let span_y = (6.0 * world_scale) as i32;
	let mut i = 0i32;
	while f64::from(i) <= 20.0 * world_scale {
		num += rng.next_range(-span_x, span_y);
		num2 += rng.next_range(-span_x, span_y);
		let strength = f64::from(rng.next_range(40, 100));
		let steps = rng.next_range(300, 500);
		tile_runner(
			world,
			rng,
			num,
			num2,
			strength,
			steps,
			i32::from(MUD),
			false,
			0.0,
			0.0,
			false,
		);
		i += 1;
	}

	let span_x = (600.0 * world_scale) as i32;
	let span_y = (200.0 * world_scale) as i32;
	let mut j = 0i32;
	while f64::from(j) <= 10.0 * world_scale {
		num = old_x + rng.next_range(-span_x, span_x);
		num2 = old_y + rng.next_range(-span_y, span_y);
		while !mud_at(world, num, num2) {
			num = old_x + rng.next_range(-span_x, span_x);
			num2 = old_y + rng.next_range(-span_y, span_y);
		}
		let mut k = 0i32;
		while f64::from(k) < 8.0 * world_scale {
			num += rng.next_range(-30, 31);
			num2 += rng.next_range(-30, 31);
			let mut tile_type = -1;
			if rng.next_below(7) == 0 {
				tile_type = -2;
			}
			let strength = f64::from(rng.next_range(10, 20));
			let steps = rng.next_range(30, 70);
			tile_runner(
				world, rng, num, num2, strength, steps, tile_type, false, 0.0, 0.0, false,
			);
			k += 1;
		}
		j += 1;
	}

	let mut l = 0i32;
	while f64::from(l) <= 300.0 * world_scale {
		num = old_x + rng.next_range(-span_x, span_x);
		num2 = old_y + rng.next_range(-span_y, span_y);
		while !mud_at(world, num, num2) {
			num = old_x + rng.next_range(-span_x, span_x);
			num2 = old_y + rng.next_range(-span_y, span_y);
		}
		let strength = f64::from(rng.next_range(4, 10));
		let steps = rng.next_range(5, 30);
		tile_runner(
			world,
			rng,
			num,
			num2,
			strength,
			steps,
			i32::from(STONE),
			false,
			0.0,
			0.0,
			false,
		);
		if rng.next_below(4) == 0 {
			let gem = rng.next_range(63, 69);
			let offset_x = rng.next_range(-1, 2);
			let offset_y = rng.next_range(-1, 2);
			let strength = f64::from(rng.next_range(3, 7));
			let steps = rng.next_range(4, 8);
			tile_runner(
				world,
				rng,
				num + offset_x,
				num2 + offset_y,
				strength,
				steps,
				gem,
				false,
				0.0,
				0.0,
				false,
			);
		}
		l += 1;
	}
}

fn mud_at(world: &World, x: i32, y: i32) -> bool {
	x >= 1
		&& x < world.tiles.width - 1
		&& y >= 1
		&& y < world.tiles.height - 1
		&& world
			.tiles
			.get(x, y)
			.expect("mud search stays inside the world")
			.tile_type
			== MUD
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.expect("tunnel probe stays inside the world")
		.active
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world
		.tiles
		.get(x, y)
		.expect("wall probe stays inside the world")
		.wall
}

/// `WorldGen.KillTile` during world generation: it clears an active tile and
/// resets its type, leaving liquid and wall alone.
fn kill_tile(world: &mut World, x: i32, y: i32) {
	if x < 0 || y < 0 || x >= world.tiles.width || y >= world.tiles.height {
		return;
	}
	let tile = world
		.tiles
		.get_mut(x, y)
		.expect("KillTile bounds checked above");
	if !tile.active {
		return;
	}
	tile.active = false;
	tile.tile_type = 0;
}

fn place_wall(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, wall_id: u16) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	if x <= 1 || y <= 1 || x >= max_x - 2 || y >= max_y - 2 {
		return;
	}
	let tile = world
		.tiles
		.get_mut(x, y)
		.expect("PlaceWall bounds checked above");
	if tile.wall == 0 {
		tile.wall = wall_id;
		// `PlaceWall` calls `SquareWallFrame`, whose centre `WallFrame` draws
		// the frame number because `resetFrame` is true.
		rng.next_below(3);
	}
}

/// `WorldGen.MudWallRunner`.
fn mud_wall_runner(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;

	let num = f64::from(rng.next_range(8, 21));
	let num2 = f64::from(rng.next_range(8, 33));
	let mut num3 = num2;
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;

	while num > 0.0 && num3 > 0.0 {
		let num4 = num * (num3 / num2);
		num3 -= 1.0;
		let mut num5 = (val_x - num4 * 0.5) as i32;
		let mut num6 = (val_x + num4 * 0.5) as i32;
		let mut num7 = (val_y - num4 * 0.5) as i32;
		let mut num8 = (val_y + num4 * 0.5) as i32;
		if num5 < 0 {
			num5 = 0;
		}
		if num6 > max_x {
			num6 = max_x;
		}
		if num7 < 0 {
			num7 = 0;
		}
		if num8 > max_y {
			num8 = max_y;
		}

		for k in num5..num6 {
			for l in num7..num8 {
				let limit = num * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() < limit
					&& f64::from(l) > world_surface
				{
					world
						.tiles
						.get_mut(k, l)
						.expect("MudWallRunner loop bounds are inside the world")
						.wall = 0;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_y > 1.0 {
			vel_y = 1.0;
		}
		if vel_y < -1.0 {
			vel_y = -1.0;
		}
	}
}

/// `WorldGen.TileRunner` for the arguments the Jungle pass uses: `addTile` is
/// always false, `overRide` is true and `ignoreTileType` is -1.
#[allow(clippy::too_many_arguments)]
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	tile_type: i32,
	mud_wall: bool,
	speed_x: f64,
	speed_y: f64,
	no_y_change: bool,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let water_line = world.gen.water_line;
	let lava_line = world.gen.lava_line;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	// The defaults are drawn even when the speeds override them.
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;
	if speed_x != 0.0 || speed_y != 0.0 {
		vel_x = speed_x;
		vel_y = speed_y;
	}

	// `num3`'s selection draw: the flags that change it are all off.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
		if val_y < 0.0 && num2 > 0.0 && tile_type == i32::from(MUD) {
			num2 = 0.0;
		}
		num = strength * (num2 / f64::from(steps));
		num2 -= 1.0;

		let mut num4 = (val_x - num * 0.5) as i32;
		let mut num5 = (val_x + num * 0.5) as i32;
		let mut num6 = (val_y - num * 0.5) as i32;
		let mut num7 = (val_y + num * 0.5) as i32;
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

		for k in num4..num5 {
			for l in num6..num7 {
				// No generated tile is frame-important and `ignoreTileType`
				// is -1, so C# always reaches the distance draw.
				let limit = strength * 0.5 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				let distance = (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs();
				if mud_wall
					&& f64::from(l) > world_surface
					&& wall(world, k, l - 1) != 2
					&& l < max_y - 210 - rng.next_below(3)
				{
					let wall_limit =
						strength * 0.45 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.01);
					if distance < wall_limit {
						if l > lava_line - rng.next_range(0, 4) - 50 {
							if wall(world, k, l - 1) != 64
								&& wall(world, k, l + 1) != 64
								&& wall(world, k - 1, l) != 64
								&& wall(world, k + 1, l) != 64
							{
								place_wall(world, rng, k, l, 15);
							}
						} else if wall(world, k, l - 1) != 15
							&& wall(world, k, l + 1) != 15
							&& wall(world, k - 1, l) != 15
							&& wall(world, k + 1, l) != 15
						{
							place_wall(world, rng, k, l, 64);
						}
					}
				}

				if tile_type < 0 {
					let tile = world
						.tiles
						.get_mut(k, l)
						.expect("TileRunner loop bounds are inside the world");
					if tile.active && tile.tile_type == SAND {
						continue;
					}
					// `-2` floods an active tile above the water line or below
					// the lava line before clearing it.
					if tile_type == -2 && tile.active && (l < water_line || l > lava_line) {
						tile.liquid = u8::MAX;
						tile.liquid_type = u8::from(l > lava_line);
					}
					tile.active = false;
					continue;
				}

				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");
				let mut keep_type = false;
				if tile.active {
					keep_type = tile_stone(tile_type) && tile.tile_type != STONE;
					if !can_be_cleared(tile.tile_type) {
						keep_type = true;
					}
					match tile.tile_type {
						SAND => {
							// `UndergroundDesertLocation` is still empty here.
							if tile_type == i32::from(CLAY) {
								keep_type = true;
							}
							if f64::from(l) < world_surface && tile_type != i32::from(MUD) {
								keep_type = true;
							}
						}
						45 | 147 | 189 | 190 | 196 | 460 | 717 | 718 | 719 => {
							keep_type = true;
						}
						396 | 397 => {
							keep_type = !ore(tile_type);
						}
						1 => {
							if tile_type == i32::from(MUD)
								&& f64::from(l) < world_surface + f64::from(rng.next_range(-50, 50))
							{
								keep_type = true;
							}
						}
						367 | 368 => {
							if tile_type == i32::from(MUD) {
								keep_type = true;
							}
						}
						_ => {}
					}
				}

				if !keep_type {
					tile.tile_type = tile_type as u16;
				}
				// `addTile` is false: the active flag and liquid stay untouched.
				if no_y_change && f64::from(l) < world_surface && tile_type != i32::from(MUD) {
					tile.wall = 2;
				}
				if tile_type == i32::from(MUD) && l > water_line && tile.liquid > 0 {
					tile.liquid = 0;
					tile.liquid_type = 0;
				}
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `!drunkWorldGen` short-circuits its draw.
		if num > 50.0 {
			val_x += vel_x;
			val_y += vel_y;
			num2 -= 1.0;
			vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
			vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
			if num > 100.0 {
				val_x += vel_x;
				val_y += vel_y;
				num2 -= 1.0;
				vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
				vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
				if num > 150.0 {
					val_x += vel_x;
					val_y += vel_y;
					num2 -= 1.0;
					vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
					vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
					if num > 200.0 {
						val_x += vel_x;
						val_y += vel_y;
						num2 -= 1.0;
						vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
						vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
						if num > 250.0 {
							val_x += vel_x;
							val_y += vel_y;
							num2 -= 1.0;
							vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
							vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
							if num > 300.0 {
								val_x += vel_x;
								val_y += vel_y;
								num2 -= 1.0;
								vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
								vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
								if num > 400.0 {
									val_x += vel_x;
									val_y += vel_y;
									num2 -= 1.0;
									vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
									vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
									if num > 500.0 {
										val_x += vel_x;
										val_y += vel_y;
										num2 -= 1.0;
										vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
										vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
										if num > 600.0 {
											val_x += vel_x;
											val_y += vel_y;
											num2 -= 1.0;
											vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
											vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
											if num > 700.0 {
												val_x += vel_x;
												val_y += vel_y;
												num2 -= 1.0;
												vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
												vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
												if num > 800.0 {
													val_x += vel_x;
													val_y += vel_y;
													num2 -= 1.0;
													vel_y +=
														f64::from(rng.next_range(-10, 11)) * 0.05;
													vel_x +=
														f64::from(rng.next_range(-10, 11)) * 0.05;
													if num > 900.0 {
														val_x += vel_x;
														val_y += vel_y;
														num2 -= 1.0;
														vel_y += f64::from(rng.next_range(-10, 11))
															* 0.05;
														vel_x += f64::from(rng.next_range(-10, 11))
															* 0.05;
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}

		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		if !no_y_change {
			vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		} else if tile_type != i32::from(MUD) && num < 3.0 {
			if vel_y > 1.0 {
				vel_y = 1.0;
			}
			if vel_y < -1.0 {
				vel_y = -1.0;
			}
		}
		if tile_type == i32::from(MUD) && !no_y_change {
			if vel_y > 0.5 {
				vel_y = 0.5;
			}
			if vel_y < -0.5 {
				vel_y = -0.5;
			}
			if val_y < world.main_rock_layer + 100.0 {
				vel_y = 1.0;
			}
			if val_y > f64::from(max_y - 300) {
				vel_y = -1.0;
			}
		}
	}
}

fn tile_stone(tile_type: i32) -> bool {
	matches!(tile_type, 63 | 64 | 65 | 66 | 67 | 68 | 130 | 131 | 566)
}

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

fn ore(tile_type: i32) -> bool {
	matches!(
		tile_type,
		6 | 7
			| 8
			| 9
			| 22
			| 37
			| 58
			| 107
			| 108
			| 111
			| 166
			| 167
			| 168
			| 169
			| 204
			| 211
			| 221
			| 222
			| 223
	)
}

#[cfg(test)]
mod tests {
	use super::{kill_tile, place_wall, tile_runner};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn mud_runner_writes_walls_and_clears_liquid() {
		let mut world = World::new(400, 400, 123);
		world.main_world_surface = 10.0;
		world.main_rock_layer = 20.0;
		world.gen.water_line = 10;
		world.gen.lava_line = 300;
		world.tiles.get_mut(200, 200).unwrap().liquid = 255;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(
			&mut world, &mut rng, 200, 200, 40.0, 100, 59, true, 0.0, 0.0, false,
		);

		let mut walls = 0;
		let mut mud = 0;
		for x in 0..400 {
			for y in 0..400 {
				let tile = world.tiles.get(x, y).unwrap();
				if tile.wall != 0 {
					walls += 1;
				}
				if tile.tile_type == 59 {
					mud += 1;
				}
			}
		}
		assert!(walls > 0);
		assert!(mud > 0);
		assert_eq!(world.tiles.get(200, 200).unwrap().liquid, 0);
	}

	#[test]
	fn negative_runner_carves_but_leaves_sand_and_wall_alone() {
		let mut world = World::new(80, 80, 123);
		world.main_world_surface = 5.0;
		let sand = world.tiles.get_mut(40, 40).unwrap();
		sand.active = true;
		sand.tile_type = 53;
		sand.wall = 15;
		let dirt = world.tiles.get_mut(40, 39).unwrap();
		dirt.active = true;
		dirt.tile_type = 0;
		let mut rng = UnifiedRandom::new(3);

		tile_runner(
			&mut world, &mut rng, 40, 40, 30.0, 40, -1, false, 0.0, 0.0, false,
		);

		let sand = world.tiles.get(40, 40).unwrap();
		assert!(sand.active);
		assert_eq!(sand.tile_type, 53);
		// Walls are untouched without `mudWall`.
		assert_eq!(sand.wall, 15);
	}

	#[test]
	fn gem_runner_only_replaces_stone_or_inactive_tiles() {
		let mut world = World::new(80, 80, 123);
		world.main_world_surface = 5.0;
		let dirt = world.tiles.get_mut(40, 40).unwrap();
		dirt.active = true;
		dirt.tile_type = 0;
		let stone = world.tiles.get_mut(40, 39).unwrap();
		stone.active = true;
		stone.tile_type = 1;
		let mut rng = UnifiedRandom::new(3);

		tile_runner(
			&mut world, &mut rng, 40, 40, 30.0, 40, 63, false, 0.0, 0.0, false,
		);

		assert_eq!(world.tiles.get(40, 40).unwrap().tile_type, 0);
		assert_eq!(world.tiles.get(40, 39).unwrap().tile_type, 63);
	}

	#[test]
	fn kill_tile_clears_only_active_tiles() {
		let mut world = World::new(20, 20, 123);
		let tile = world.tiles.get_mut(5, 5).unwrap();
		tile.active = true;
		tile.tile_type = 59;
		tile.wall = 15;
		tile.liquid = 3;

		kill_tile(&mut world, 5, 5);
		kill_tile(&mut world, 6, 5);

		let tile = world.tiles.get(5, 5).unwrap();
		assert!(!tile.active);
		assert_eq!(tile.tile_type, 0);
		assert_eq!(tile.wall, 15);
		assert_eq!(tile.liquid, 3);
	}

	#[test]
	fn place_wall_skips_edges_and_existing_walls() {
		let mut world = World::new(20, 20, 123);
		let mut rng = UnifiedRandom::new(1);
		place_wall(&mut world, &mut rng, 1, 5, 15);
		place_wall(&mut world, &mut rng, 5, 1, 15);
		place_wall(&mut world, &mut rng, 5, 5, 15);
		world.tiles.get_mut(6, 5).unwrap().wall = 15;
		place_wall(&mut world, &mut rng, 6, 5, 64);

		assert_eq!(world.tiles.get(1, 5).unwrap().wall, 0);
		assert_eq!(world.tiles.get(5, 1).unwrap().wall, 0);
		assert_eq!(world.tiles.get(5, 5).unwrap().wall, 15);
		assert_eq!(world.tiles.get(6, 5).unwrap().wall, 15);
	}
}
