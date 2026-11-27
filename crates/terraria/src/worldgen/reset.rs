//! The RNG-consuming prefix of `WorldGen.Reset` up to the beach bounds.
//!
//! `TerrainPass` reads the beach bounds and `Dunes` reads the jungle and snow
//! origins, all computed before the pass list runs. Every other Reset value is
//! irrelevant to passes 0 and 1, but every `genRand` call still has to happen
//! so the beach draws see the same stream position as the oracle.
//!
//! Only the normal/vanilla branches are ported: the secret-seed flags are all
//! off for numeric seeds, and `drunkWorldGen`, `remixWorldGen` and
//! `tenthAnniversaryWorldGen` are false.

use crate::utilities::UnifiedRandom;

const BEACH_SAND_RANDOM_CENTER: i32 = 320;
const BEACH_SAND_RANDOM_WIDTH_RANGE: i32 = 20;
const BEACH_SAND_DUNGEON_EXTRA_WIDTH: i32 = 40;
const BEACH_SAND_JUNGLE_EXTRA_WIDTH: i32 = 20;
const DUNGEON_BEACH_PADDING: i32 = 50;

/// The `Reset` values the implemented passes read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResetValues {
	pub left_beach_end: i32,
	pub right_beach_start: i32,
	pub jungle_origin_x: i32,
	pub snow_origin_left: i32,
	pub snow_origin_right: i32,
	/// `GenVars.CurrentDungeonGenVars.dungeonSide == DungeonSide.Right`.
	pub dungeon_side_right: bool,
	/// `GenVars.CurrentDungeonGenVars.dungeonLocation`.
	pub dungeon_location: i32,
	/// `GenVars.crimsonLeft`, deciding which half the evil biome prefers.
	pub crimson_left: bool,
	/// `GenVars.copper`/`iron`/`silver`/`gold`, the tier that `OresAndShinies`
	/// places.
	pub copper: u16,
	pub iron: u16,
	pub silver: u16,
	pub gold: u16,
	/// `WorldGen.crimson`, choosing crimstone (`204`) or ebonstone (`22`).
	pub crimson: bool,
	/// `GenVars.jungleHut`: the shrine's tile type after Reset maps the draw.
	pub jungle_hut: u16,
}

/// Returns `(leftBeachEnd, rightBeachStart)` after resetting `Main.rand`.
pub fn beach_bounds(seed: i32, width: i32) -> (i32, i32) {
	let values = reset_values(seed, width);
	(values.left_beach_end, values.right_beach_start)
}

/// Runs the `Reset` RNG prefix and returns the values later passes read.
pub fn reset_values(seed: i32, width: i32) -> ResetValues {
	let mut rng = UnifiedRandom::new(seed);

	let jungle_hut = match rng.next_below(5) {
		0 => 119,
		1 => 120,
		2 => 158,
		3 => 175,
		_ => 45,
	};
	let crimson_left = rng.next_below(2) == 1;
	randomize_weather(&mut rng);

	// hellChestItem shuffle: 5, 4, 3, 2, 1 items left.
	for remaining in (1..=5).rev() {
		rng.next_below(remaining);
	}
	rng.next_range(172_800, 259_200); // slimeRainTime
	rng.next_range(8640, 86_400); // cloudBGActive
	// `dontStarveWorldGen` is false, so iron and gold draw their tier too.
	let copper = if rng.next_below(2) == 0 { 166 } else { 7 };
	let iron = if rng.next_below(2) == 0 { 167 } else { 6 };
	let silver = if rng.next_below(2) == 0 { 168 } else { 9 };
	let gold = if rng.next_below(2) == 0 { 169 } else { 8 };
	// `WorldGenParam_Evil` is -1, so the random draw decides `crimson`.
	let crimson = rng.next_below(2) == 0;
	rng.next_below(i32::MAX); // WorldId

	randomize_tree_style(&mut rng, width);
	randomize_cave_backgrounds(&mut rng, width);
	randomize_backgrounds(&mut rng);
	rng.next_below(9); // RandomizeMoonState: one draw, guaranteeNewStyle is false.

	let side_left = rng.next_below(2) == 0;
	let jungle_origin_x = {
		let n = f64::from(rng.next_range(15, 30));
		if side_left {
			(f64::from(width) * (1.0 - n * 0.01)) as i32
		} else {
			(f64::from(width) * (n * 0.01)) as i32
		}
	};

	let max_x = f64::from(width);
	let mut num7 = rng.next_below(width);
	if side_left {
		while f64::from(num7) < max_x * 0.25 || f64::from(num7) > max_x * 0.4 {
			num7 = rng.next_below(width);
		}
	} else {
		while f64::from(num7) < max_x * 0.6 || f64::from(num7) > max_x * 0.75 {
			num7 = rng.next_below(width);
		}
	}

	let num9 = f64::from(width) / 4200.0;
	let mut num8 = rng.next_range(50, 90);
	num8 += (f64::from(rng.next_range(20, 40)) * num9) as i32;
	num8 += (f64::from(rng.next_range(20, 40)) * num9) as i32;
	let snow_origin_left = (num7 - num8).max(0);
	num8 = rng.next_range(50, 90);
	num8 += (f64::from(rng.next_range(20, 40)) * num9) as i32;
	num8 += (f64::from(rng.next_range(20, 40)) * num9) as i32;
	let snow_origin_right = (num7 + num8).min(width);

	let mut left_beach_end = rng.next_range(
		BEACH_SAND_RANDOM_CENTER - BEACH_SAND_RANDOM_WIDTH_RANGE,
		BEACH_SAND_RANDOM_CENTER + BEACH_SAND_RANDOM_WIDTH_RANGE,
	);
	left_beach_end += if side_left {
		BEACH_SAND_JUNGLE_EXTRA_WIDTH
	} else {
		BEACH_SAND_DUNGEON_EXTRA_WIDTH
	};

	let mut right_beach_start = width
		- rng.next_range(
			BEACH_SAND_RANDOM_CENTER - BEACH_SAND_RANDOM_WIDTH_RANGE,
			BEACH_SAND_RANDOM_CENTER + BEACH_SAND_RANDOM_WIDTH_RANGE,
		);
	right_beach_start -= if side_left {
		BEACH_SAND_DUNGEON_EXTRA_WIDTH
	} else {
		BEACH_SAND_JUNGLE_EXTRA_WIDTH
	};

	// Small synthetic test worlds cannot hold a dungeon; only the real oracle
	// sizes reach this draw. Skipping it cannot affect earlier values because
	// nothing after it reads the RNG in this prefix.
	let dungeon_location = if side_left {
		let min = left_beach_end + DUNGEON_BEACH_PADDING;
		let max = (width as f64 * 0.2) as i32;
		if min < max {
			rng.next_range(min, max)
		} else {
			0
		}
	} else {
		let min = (width as f64 * 0.8) as i32;
		let max = right_beach_start - DUNGEON_BEACH_PADDING;
		if min < max {
			rng.next_range(min, max)
		} else {
			0
		}
	};

	ResetValues {
		left_beach_end,
		right_beach_start,
		jungle_origin_x,
		snow_origin_left,
		snow_origin_right,
		dungeon_side_right: !side_left,
		dungeon_location,
		crimson_left,
		copper,
		iron,
		silver,
		gold,
		crimson,
		jungle_hut,
	}
}

/// The RNG calls before the beach draws, in Reset order. Values that do not
/// influence later draws are dropped.
fn randomize_weather(rng: &mut UnifiedRandom) {
	rng.next_range(10, 200); // numClouds
	loop {
		let speed = (rng.next_double() as f32) * 0.35f32;
		let direction = (rng.next_below(2) * 2 - 1) as f32;
		if speed * direction != 0.0 {
			break;
		}
	}
}

fn randomize_tree_style(rng: &mut UnifiedRandom, width: i32) {
	let max_x = f64::from(width);
	if width == 4200 {
		rng.next_range(
			(max_x * 0.5 - max_x * 0.25) as i32,
			(max_x * 0.5 + max_x * 0.25) as i32,
		);
		let mut styles = [rng.next_below(6), rng.next_below(6)];
		while styles[1] == styles[0] {
			styles[1] = rng.next_below(6);
		}
		for style in &styles {
			if *style == 0 {
				rng.next_below(3);
			}
		}
		return;
	}
	if width == 6400 {
		rng.next_range(
			(max_x * 0.334 - max_x * 0.2) as i32,
			(max_x * 0.334 + max_x * 0.2) as i32,
		);
		rng.next_range(
			(max_x * 0.667 - max_x * 0.2) as i32,
			(max_x * 0.667 + max_x * 0.2) as i32,
		);
		let mut styles = [rng.next_below(6), rng.next_below(6), rng.next_below(6)];
		while styles[1] == styles[0] {
			styles[1] = rng.next_below(6);
		}
		while styles[2] == styles[0] || styles[2] == styles[1] {
			styles[2] = rng.next_below(6);
		}
		for style in &styles {
			if *style == 0 {
				rng.next_below(3);
			}
		}
		return;
	}
	for f in [0.25, 0.5, 0.75] {
		rng.next_range(
			(max_x * f - max_x * 0.15) as i32,
			(max_x * f + max_x * 0.15) as i32,
		);
	}
	let mut styles = [
		rng.next_below(6),
		rng.next_below(6),
		rng.next_below(6),
		rng.next_below(6),
	];
	while styles[1] == styles[0] {
		styles[1] = rng.next_below(6);
	}
	while styles[2] == styles[0] || styles[2] == styles[1] {
		styles[2] = rng.next_below(6);
	}
	while styles[3] == styles[0] || styles[3] == styles[1] || styles[3] == styles[2] {
		styles[3] = rng.next_below(6);
	}
	for style in &styles {
		if *style == 0 {
			rng.next_below(3);
		}
	}
}

fn randomize_cave_backgrounds(rng: &mut UnifiedRandom, width: i32) {
	let max_x = f64::from(width);
	if width == 4200 {
		rng.next_range(
			(max_x * 0.5 - max_x * 0.25) as i32,
			(max_x * 0.5 + max_x * 0.25) as i32,
		);
		let mut styles = [rng.next_below(8), rng.next_below(8)];
		while styles[1] == styles[0] {
			styles[1] = rng.next_below(8);
		}
	} else if width == 6400 {
		rng.next_range(
			(max_x * 0.334 - max_x * 0.2) as i32,
			(max_x * 0.334 + max_x * 0.2) as i32,
		);
		rng.next_range(
			(max_x * 0.667 - max_x * 0.2) as i32,
			(max_x * 0.667 + max_x * 0.2) as i32,
		);
		let mut styles = [rng.next_below(8), rng.next_below(8), rng.next_below(8)];
		while styles[1] == styles[0] {
			styles[1] = rng.next_below(8);
		}
		while styles[2] == styles[0] || styles[2] == styles[1] {
			styles[2] = rng.next_below(8);
		}
	} else {
		for f in [0.25, 0.5, 0.75] {
			rng.next_range(
				(max_x * f - max_x * 0.15) as i32,
				(max_x * f + max_x * 0.15) as i32,
			);
		}
		let mut styles = [
			rng.next_below(8),
			rng.next_below(8),
			rng.next_below(8),
			rng.next_below(8),
		];
		while styles[1] == styles[0] {
			styles[1] = rng.next_below(8);
		}
		while styles[2] == styles[0] || styles[2] == styles[1] {
			styles[2] = rng.next_below(8);
		}
		while styles[3] == styles[0] || styles[3] == styles[1] || styles[3] == styles[2] {
			styles[3] = rng.next_below(8);
		}
	}
	rng.next_below(4); // iceBackStyle
	rng.next_below(3); // hellBackStyle
	rng.next_below(2); // jungleBackStyle
}

fn randomize_backgrounds(rng: &mut UnifiedRandom) {
	let tree_bg1 = roll_random_forest_bg_style(rng);
	let mut tree_bg2 = roll_random_forest_bg_style(rng);
	while tree_bg2 == tree_bg1 {
		tree_bg2 = roll_random_forest_bg_style(rng);
	}
	let mut tree_bg3 = roll_random_forest_bg_style(rng);
	while tree_bg3 == tree_bg1 || tree_bg3 == tree_bg2 {
		tree_bg3 = roll_random_forest_bg_style(rng);
	}
	let mut tree_bg4 = roll_random_forest_bg_style(rng);
	while tree_bg4 == tree_bg1 || tree_bg4 == tree_bg2 || tree_bg4 == tree_bg3 {
		tree_bg4 = roll_random_forest_bg_style(rng);
	}

	let corrupt = rng.next_below(6);
	if corrupt == 5 {
		rng.next_below(2);
	}
	rng.next_below(7);
	let mut snow = rng.next_below(9);
	if snow == 2 && rng.next_below(2) == 0 {
		snow = if rng.next_below(2) == 0 { 21 } else { 22 };
	}
	if snow == 3 && rng.next_below(2) == 0 {
		snow = if rng.next_below(2) == 0 { 31 } else { 32 };
	}
	if snow == 4 && rng.next_below(2) == 0 {
		snow = if rng.next_below(2) == 0 { 41 } else { 42 };
	}
	let _ = snow; // setBG only stores it; the draw above still matters.
	rng.next_below(6);
	rng.next_below(7);
	let desert = rng.next_below(6);
	if desert == 5 {
		rng.next_below(5);
	}
	rng.next_below(8);
	rng.next_below(5);
	rng.next_below(3);
}

fn roll_random_forest_bg_style(rng: &mut UnifiedRandom) -> i32 {
	const MAX_VALUE: i32 = 14;
	let mut num = rng.next_below(MAX_VALUE);
	if (num == 1 || num == 2) && rng.next_below(2) == 0 {
		num = rng.next_below(MAX_VALUE);
	}
	if num == 0 {
		num = rng.next_below(MAX_VALUE);
	}
	if num == 3 && rng.next_below(3) == 0 {
		num = 31;
	}
	if num == 5 && rng.next_below(2) == 0 {
		num = 51;
	}
	if num == 7 && rng.next_below(4) == 0 {
		num = rng.next_range(71, 74);
	}
	num
}
