//! `Terraria.GameContent.Biomes.TerrainPass` (pass 0, `Terrain`).
//!
//! The pass replaces every column with air above the surface and dirt/stone
//! below. It reads the beach bounds computed by `Reset` and starts from a fresh
//! `UnifiedRandom(seed)`, matching `WorldGenerator.RunPass`.
//!
//! Only the vanilla small/medium/large branch is ported. Secret seeds are off
//! for numeric seeds and `drunkWorldGen`, `remixWorldGen` and
//! `getGoodWorldGen` are false, so the alternate `GenerateWorldSurfaceOffset`
//! and the no-surface/space branches are not reachable here.

use crate::utilities::UnifiedRandom;
use crate::world::TileGrid;
use crate::worldgen::World;

/// `Passes.Terrain.FlatBeachPadding` from the embedded
/// `Terraria.GameContent.WorldBuilding.Configuration.json`.
pub const FLAT_BEACH_PADDING: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TerrainFeatureType {
	Plateau,
	Hill,
	Dale,
	Mountain,
	Valley,
}

impl TerrainFeatureType {
	fn from_next(value: i32) -> Self {
		match value {
			0 => Self::Plateau,
			1 => Self::Hill,
			2 => Self::Dale,
			3 => Self::Mountain,
			_ => Self::Valley,
		}
	}
}

/// Applies pass 0 to an already cleared world.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let left_beach_end = world.gen.left_beach_end;
	let right_beach_start = world.gen.right_beach_start;

	// `Main.maxTilesY` is an int; the conversions below are the C# int -> double
	// conversions at the same points.
	let mut num3 = f64::from(max_y) * 0.3;
	num3 *= f64::from(rng.next_range(90, 110)) * 0.005;
	let mut num4 = num3 + f64::from(max_y) * 0.2;
	num4 *= f64::from(rng.next_range(90, 110)) * 0.01;

	let mut num5 = num3;
	let mut num6 = num3;
	let mut num7 = num4;
	let mut num8 = num4;
	let num9 = f64::from(max_y) * 0.23;
	let mut history = SurfaceHistory::new();
	let mut num2 = left_beach_end + FLAT_BEACH_PADDING;
	let mut feature = TerrainFeatureType::Plateau;

	for i in 0..max_x {
		num5 = num5.min(num3);
		num6 = num6.max(num3);
		num7 = num7.min(num4);
		num8 = num8.max(num4);

		if num2 <= 0 {
			feature = TerrainFeatureType::from_next(rng.next_range(0, 5));
			num2 = rng.next_range(5, 40);
			if feature == TerrainFeatureType::Plateau {
				num2 *= (f64::from(rng.next_range(5, 30)) * 0.2) as i32;
			}
		}
		num2 -= 1;

		let fi = f64::from(i);
		let fx = f64::from(max_x);
		if fi > fx * 0.45
			&& fi < fx * 0.55
			&& (feature == TerrainFeatureType::Mountain || feature == TerrainFeatureType::Valley)
		{
			feature = TerrainFeatureType::from_next(rng.next_below(3));
		}
		if fi > fx * 0.48 && fi < fx * 0.52 {
			feature = TerrainFeatureType::Plateau;
		}

		num3 += generate_world_surface_offset(rng, feature);

		let mut num10 = 0.17;
		let num11 = 0.26;
		// `WorldGen.GetWorldSize() == 0` is `maxTilesX <= 4200`.
		if max_x <= 4200 {
			num10 += 0.02;
		}

		if i < left_beach_end + FLAT_BEACH_PADDING
			|| i > right_beach_start - FLAT_BEACH_PADDING
		{
			num3 = clamp(num3, f64::from(max_y) * num10, num9);
		} else if num3 < f64::from(max_y) * num10 {
			num3 = f64::from(max_y) * num10;
			num2 = 0;
		} else if num3 > f64::from(max_y) * num11 {
			num3 = f64::from(max_y) * num11;
			num2 = 0;
		}

		while rng.next_range(0, 3) == 0 {
			num4 += f64::from(rng.next_range(-2, 3));
		}

		if num4 < num3 + f64::from(max_y) * 0.06 {
			num4 += 1.0;
		}
		if num4 > num3 + f64::from(max_y) * 0.35 {
			num4 -= 1.0;
		}

		history.record(num3);
		fill_column(&mut world.tiles, i, num3, num4);

		if i == right_beach_start - FLAT_BEACH_PADDING {
			if num3 > num9 {
				retarget_surface_history(&mut world.tiles, &mut history, i, num9);
			}
			feature = TerrainFeatureType::Plateau;
			num2 = max_x - i;
		}
	}

	let world_surface = (num6 + 25.0) as i32 as f64;
	let mut rock_layer = num8;
	let num12 = f64::from(((rock_layer - world_surface) / 6.0) as i32) * 6.0;
	rock_layer = (world_surface + num12) as i32 as f64;
	let num13 = (rock_layer + f64::from(max_y)) as i32 / 2 + rng.next_range(-100, 20);
	let lava_line = num13 + rng.next_range(50, 80);

	world.main_world_surface = world_surface;
	world.main_rock_layer = rock_layer;

	let num14 = 20;
	if num7 < num6 + f64::from(num14) {
		let num15 = (num7 + num6) / 2.0;
		let mut num16 = (num7 - num6).abs();
		if num16 < f64::from(num14) {
			num16 = f64::from(num14);
		}
		num7 = num15 + num16 / 2.0;
		num6 = num15 - num16 / 2.0;
	}

	world.gen.rock_layer = num4;
	world.gen.rock_layer_high = num8;
	world.gen.rock_layer_low = num7;
	world.gen.world_surface = num3;
	world.gen.world_surface_high = num6;
	world.gen.world_surface_low = num5;
	world.gen.water_line = num13;
	world.gen.lava_line = lava_line;
	world.gen.remix_mushroom_layer_low = max_y - 350;
	world.gen.remix_mushroom_layer_high = max_y - 200;
	world.gen.remix_surface_layer_low = world.gen.rock_layer_low as i32;
	world.gen.remix_surface_layer_high = world.gen.remix_mushroom_layer_low;
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
	if value < min {
		min
	} else if value > max {
		max
	} else {
		value
	}
}

fn generate_world_surface_offset(rng: &mut UnifiedRandom, feature: TerrainFeatureType) -> f64 {
	let mut num = 0.0;
	match feature {
		TerrainFeatureType::Plateau => {
			while rng.next_range(0, 7) == 0 {
				num += f64::from(rng.next_range(-1, 2));
			}
		}
		TerrainFeatureType::Hill => {
			while rng.next_range(0, 4) == 0 {
				num -= 1.0;
			}
			while rng.next_range(0, 10) == 0 {
				num += 1.0;
			}
		}
		TerrainFeatureType::Dale => {
			while rng.next_range(0, 4) == 0 {
				num += 1.0;
			}
			while rng.next_range(0, 10) == 0 {
				num -= 1.0;
			}
		}
		TerrainFeatureType::Mountain => {
			while rng.next_range(0, 2) == 0 {
				num -= 1.0;
			}
			while rng.next_range(0, 6) == 0 {
				num += 1.0;
			}
		}
		TerrainFeatureType::Valley => {
			while rng.next_range(0, 2) == 0 {
				num += 1.0;
			}
			while rng.next_range(0, 5) == 0 {
				num -= 1.0;
			}
		}
	}
	num
}

fn fill_column(tiles: &mut TileGrid, x: i32, world_surface: f64, rock_layer: f64) {
	let mut i = 0;
	while f64::from(i) < world_surface {
		if let Some(tile) = tiles.get_mut(x, i) {
			tile.active = false;
		}
		i += 1;
	}
	let mut j = world_surface as i32;
	while j < tiles.height {
		if let Some(tile) = tiles.get_mut(x, j) {
			tile.active = true;
			tile.tile_type = if f64::from(j) < rock_layer { 0 } else { 1 };
		}
		j += 1;
	}
}

fn retarget_column(tiles: &mut TileGrid, x: i32, world_surface: f64) {
	let mut i = 0;
	while f64::from(i) < world_surface {
		if let Some(tile) = tiles.get_mut(x, i) {
			tile.active = false;
		}
		i += 1;
	}
	let mut j = world_surface as i32;
	while j < tiles.height {
		if let Some(tile) = tiles.get_mut(x, j) {
			if tile.tile_type != 1 || !tile.active {
				tile.active = true;
				tile.tile_type = 0;
			}
		}
		j += 1;
	}
}

const HISTORY_LENGTH: usize = 500;

/// `TerrainPass.SurfaceHistory`: a ring buffer indexed relative to the next
/// write position.
struct SurfaceHistory {
	heights: [f64; HISTORY_LENGTH],
	index: usize,
}

impl SurfaceHistory {
	fn new() -> Self {
		Self {
			heights: [0.0; HISTORY_LENGTH],
			index: 0,
		}
	}

	fn get(&self, index: usize) -> f64 {
		self.heights[(index + self.index) % HISTORY_LENGTH]
	}

	fn set(&mut self, index: usize, value: f64) {
		self.heights[(index + self.index) % HISTORY_LENGTH] = value;
	}

	fn record(&mut self, height: f64) {
		self.heights[self.index] = height;
		self.index = (self.index + 1) % HISTORY_LENGTH;
	}
}

fn retarget_surface_history(
	tiles: &mut TileGrid,
	history: &mut SurfaceHistory,
	target_x: i32,
	target_height: f64,
) {
	for i in 0..HISTORY_LENGTH / 2 {
		if history.get(HISTORY_LENGTH - 1) <= target_height {
			break;
		}
		for j in 0..HISTORY_LENGTH - i * 2 {
			let index = HISTORY_LENGTH - j - 1;
			let mut num = history.get(index);
			num -= 1.0;
			history.set(index, num);
			if num <= target_height {
				break;
			}
		}
	}
	for k in 0..HISTORY_LENGTH {
		let world_surface = history.get(HISTORY_LENGTH - k - 1);
		retarget_column(tiles, target_x - k as i32, world_surface);
	}
}
