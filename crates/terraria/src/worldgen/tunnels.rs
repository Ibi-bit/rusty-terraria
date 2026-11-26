//! Pass 4: `Tunnels`.
//!
//! Ports the inline `GenPassNameID.Tunnels` callback and the `WorldGen.TileRunner`
//! path it uses. Only the normal-seed branches are reachable: `remixWorldGen`,
//! `tenthAnniversaryWorldGen`, `drunkWorldGen`, `getGoodWorldGen`, `notTheBees`
//! and `dontStarveWorldGen` are false, and `GenVars.mudWall` is false.

use super::World;
use crate::utilities::UnifiedRandom;

const TUNNEL_TILE: u16 = 0;
const SAND: u16 = 53;
/// `GenVars.maxTunnels` (the pass stops one short of it).
const MAX_TUNNELS: i32 = 50;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let count = (f64::from(max_x) * 0.0015) as i32;

	// `GenVars.numTunnels` is cleared before generation.
	let mut num_tunnels = 0;
	for _ in 0..count {
		if num_tunnels >= MAX_TUNNELS - 1 {
			break;
		}

		let mut x = rng.next_range(450, max_x - 450);
		while f64::from(x) > f64::from(max_x) * 0.4 && f64::from(x) < f64::from(max_x) * 0.6 {
			x = rng.next_range(450, max_x - 450);
		}

		let mut array = [0i32; 10];
		let mut array2 = [0i32; 10];
		// `j` is deliberately not reset between scans: each band of ten
		// columns searches from the surface found by the previous one.
		let mut j = 0;
		loop {
			let mut sand_found = false;
			for k in 0..10 {
				x %= max_x;
				while !world
					.tiles
					.get(x, j)
					.expect("tunnel scan stays inside the world")
					.active
				{
					j += 1;
				}
				if world
					.tiles
					.get(x, j)
					.expect("tunnel scan stays inside the world")
					.tile_type
					== SAND
				{
					sand_found = true;
				}
				array[k] = x;
				array2[k] = j - rng.next_range(11, 16);
				x += rng.next_range(5, 11);
			}
			if !sand_found {
				break;
			}
		}

		num_tunnels += 1;
		// `GenVars.tunnelX[GenVars.numTunnels] = array[5]; GenVars.numTunnels++;`
		// happens before the `TileRunner` draws; `Lakes` only reads the value.
		world.gen.tunnel_x[(num_tunnels - 1) as usize] = array[5];
		world.gen.num_tunnels = num_tunnels;
		for l in 0..10 {
			let strength = rng.next_range(5, 8);
			let steps = rng.next_range(6, 9);
			tile_runner(world, rng, array[l], array2[l], f64::from(strength), steps, -2.0, -0.3);
			let strength = rng.next_range(5, 8);
			let steps = rng.next_range(6, 9);
			tile_runner(world, rng, array[l], array2[l], f64::from(strength), steps, 2.0, -0.3);
		}
	}
}

/// `WorldGen.TileRunner` for the arguments `Tunnels` uses: `type = 0`,
/// `addTile = true`, fixed speeds, `noYChange = false`, `overRide = true` and
/// `ignoreTileType = -1`.
///
/// shortcut: only strengths up to 7 occur here, so the `num > 50` chain of
/// extra steps is unreachable and omitted. Extend it when a pass passes a
/// larger strength.
fn tile_runner(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	strength: f64,
	steps: i32,
	speed_x: f64,
	speed_y: f64,
) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;

	let mut num = strength;
	let mut num2 = f64::from(steps);
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	// The default velocities are drawn even when the speeds override them.
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.1;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.1;
	if speed_x != 0.0 || speed_y != 0.0 {
		vel_x = speed_x;
		vel_y = speed_y;
	}

	// `num3`'s selection draw: the flags that change it are all off.
	rng.next_below(4);

	while num > 0.0 && num2 > 0.0 {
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
				// The frame-important / ignore-tile tests before this draw are
				// false for every tile type passes 0-3 produce (0, 1 and 53),
				// so C# always reaches the distance draw.
				let limit = strength
					* 0.5
					* (1.0 + f64::from(rng.next_range(-10, 11)) * 0.015);
				if (f64::from(k) - val_x).abs() + (f64::from(l) - val_y).abs() >= limit {
					continue;
				}

				let tile = world
					.tiles
					.get_mut(k, l)
					.expect("TileRunner loop bounds are inside the world");
				// `CanBeClearedDuringGeneration` is true for 0, 1 and 53, and
				// `tileStone[0]` is false. The only override left is sand above
				// the surface, which keeps its type.
				let keep_type = tile.active && tile.tile_type == SAND && f64::from(l) < world_surface;
				if !keep_type {
					tile.tile_type = TUNNEL_TILE;
				}
				// `addTile` is true.
				tile.active = true;
				tile.liquid = 0;
				tile.liquid_type = 0;
			}
		}

		val_x += vel_x;
		val_y += vel_y;
		// `!drunkWorldGen` short-circuits its draw, and `num > 50` is false.
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_x > 1.0 {
			vel_x = 1.0;
		}
		if vel_x < -1.0 {
			vel_x = -1.0;
		}
		// `noYChange` is false.
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		if vel_y > 1.0 {
			vel_y = 1.0;
		}
		if vel_y < -1.0 {
			vel_y = -1.0;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::tile_runner;
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn runner_carves_dirt_and_activates_tiles() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		world.main_rock_layer = 30.0;
		let mut rng = UnifiedRandom::new(7);

		tile_runner(&mut world, &mut rng, 20, 20, 6.0, 8, -2.0, -0.3);

		let centre = world.tiles.get(20, 20).unwrap();
		assert_eq!(centre.tile_type, 0);
		assert!(centre.active);
		// A tile outside the strength radius is untouched.
		assert!(!world.tiles.get(0, 0).unwrap().active);
	}

	#[test]
	fn sand_above_surface_keeps_its_type() {
		let mut world = World::new(40, 40, 123);
		world.main_world_surface = 10.0;
		world.main_rock_layer = 30.0;
		let sand = world.tiles.get_mut(20, 8).unwrap();
		sand.active = true;
		sand.tile_type = 53;
		let mut rng = UnifiedRandom::new(3);

		tile_runner(&mut world, &mut rng, 20, 8, 6.0, 1, 0.0, 0.0);

		let tile = world.tiles.get(20, 8).unwrap();
		assert_eq!(tile.tile_type, 53);
		assert!(tile.active);
	}
}
