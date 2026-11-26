//! Pass 39: `DirtWallCleanup` (the oracle's "Clean Up Dirt" pass).
//!
//! The prompt's `/tmp/wg40-a.trtl` reference stops after this pass, one past
//! `Shimmer`; this module supplies that extra step so the recorded hash can be
//! compared. Only the normal-seed branch is reachable.

use super::World;
use crate::utilities::UnifiedRandom;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let surface = world.main_world_surface;

	for i in 3..max_x - 3 {
		let mut flag = true;
		let mut j = 0;
		while f64::from(j) < surface {
			let tile = *world.tiles.get(i, j).expect("cleanup tile");
			if flag {
				if matches!(tile.wall, 2 | 40 | 64 | 86) {
					world.tiles.get_mut(i, j).expect("cleanup wall").wall = 0;
				}
				if !tile.active || !matches!(tile.tile_type, 53 | 112 | 234) {
					if matches!(
						world.tiles.get(i - 1, j).expect("cleanup wall").wall,
						2 | 40
					) {
						world.tiles.get_mut(i - 1, j).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(i - 2, j).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(i - 2, j).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(i - 3, j).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(i - 3, j).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(i + 1, j).expect("cleanup wall").wall,
						2 | 40
					) {
						world.tiles.get_mut(i + 1, j).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(i + 2, j).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(i + 2, j).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(i + 3, j).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(i + 3, j).expect("cleanup wall").wall = 0;
					}
					if world.tiles.get(i, j).expect("cleanup tile").active {
						flag = false;
					}
				}
			} else if world.tiles.get(i, j).expect("cleanup wall").wall == 0
				&& world.tiles.get(i, j + 1).expect("cleanup wall").wall == 0
				&& world.tiles.get(i, j + 2).expect("cleanup wall").wall == 0
				&& world.tiles.get(i, j + 3).expect("cleanup wall").wall == 0
				&& world.tiles.get(i, j + 4).expect("cleanup wall").wall == 0
				&& world.tiles.get(i - 1, j).expect("cleanup wall").wall == 0
				&& world.tiles.get(i + 1, j).expect("cleanup wall").wall == 0
				&& world.tiles.get(i - 2, j).expect("cleanup wall").wall == 0
				&& world.tiles.get(i + 2, j).expect("cleanup wall").wall == 0
				&& !world.tiles.get(i, j).expect("cleanup tile").active
				&& !world.tiles.get(i, j + 1).expect("cleanup tile").active
				&& !world.tiles.get(i, j + 2).expect("cleanup tile").active
				&& !world.tiles.get(i, j + 3).expect("cleanup tile").active
			{
				flag = true;
			}
			j += 1;
		}
	}

	for num2 in (5..=max_x - 5).rev() {
		let mut flag2 = true;
		let mut k = 0;
		while f64::from(k) < surface {
			let tile = *world.tiles.get(num2, k).expect("cleanup tile");
			if flag2 {
				if matches!(tile.wall, 2 | 40 | 64) {
					world.tiles.get_mut(num2, k).expect("cleanup wall").wall = 0;
				}
				if !tile.active || tile.tile_type != 53 {
					if matches!(
						world.tiles.get(num2 - 1, k).expect("cleanup wall").wall,
						2 | 40
					) {
						world.tiles.get_mut(num2 - 1, k).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(num2 - 2, k).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(num2 - 2, k).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(num2 - 3, k).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(num2 - 3, k).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(num2 + 1, k).expect("cleanup wall").wall,
						2 | 40
					) {
						world.tiles.get_mut(num2 + 1, k).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(num2 + 2, k).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(num2 + 2, k).expect("cleanup wall").wall = 0;
					}
					if matches!(
						world.tiles.get(num2 + 3, k).expect("cleanup wall").wall,
						2 | 40
					) && rng.next_below(2) == 0
					{
						world.tiles.get_mut(num2 + 3, k).expect("cleanup wall").wall = 0;
					}
					if world.tiles.get(num2, k).expect("cleanup tile").active {
						flag2 = false;
					}
				}
			} else if world.tiles.get(num2, k).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2, k + 1).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2, k + 2).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2, k + 3).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2, k + 4).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2 - 1, k).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2 + 1, k).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2 - 2, k).expect("cleanup wall").wall == 0
				&& world.tiles.get(num2 + 2, k).expect("cleanup wall").wall == 0
				&& !world.tiles.get(num2, k).expect("cleanup tile").active
				&& !world.tiles.get(num2, k + 1).expect("cleanup tile").active
				&& !world.tiles.get(num2, k + 2).expect("cleanup tile").active
				&& !world.tiles.get(num2, k + 3).expect("cleanup tile").active
			{
				flag2 = true;
			}
			k += 1;
		}
	}
}
