//! Pass 1: `DunesAndPyramidLocations`.
//!
//! Ports `WorldGen`'s Dunes pass and `DunesBiome`. Only the normal-seed
//! branches are implemented: dual dungeons, remix, drunk and secret seeds are
//! off. The pyramid location scan writes only `GenVars.PyrX/PyrY`, which this
//! port does not model, but its RNG draw is still consumed.

use super::World;
use crate::utilities::UnifiedRandom;

const HEIGHT_SCALE: f64 = 1.0;
const PYRAMID_CHANCE: f64 = 0.8;

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let width = world.tiles.width;
	let height = world.tiles.height;

	// `DungeonCrawler.SetupDungeonGenVarVariables`, normal-seed branch: one
	// dungeon colour draw, the two entrance-type draws, then the entrance
	// settings' `RandomSeed` draw. The dungeon's own values do not affect tiles.
	rng.next_below(3);
	rng.next_below(3);
	rng.next_below(3);
	rng.next();

	let num2 = f64::from(width) / 4200.0;
	let scale = |value: i32| (num2 * f64::from(value)) as i32;
	let count = rng.next_range(scale(1), scale(2) + 1);

	let jungle_origin_x = world.gen.jungle_origin_x;
	let snow_origin_left = world.gen.snow_origin_left;
	let snow_origin_right = world.gen.snow_origin_right;
	let jungle_clearance = (600.0 * num2) as i32;

	for _ in 0..count {
		let mut attempts = 0;
		let origin = loop {
			let x = rng.next_range(500, width - 500);
			let y = rng.next_range(0, height);
			attempts += 1;

			if origin_allowed(
				x,
				width,
				jungle_origin_x,
				jungle_clearance,
				snow_origin_left,
				snow_origin_right,
				attempts,
			) {
				break (x, y);
			}
		};

		place(world, origin, rng);

		if rng.next_double() <= PYRAMID_CHANCE {
			// Pyramid X for the later pyramid pass; the tile scan that follows
			// in the oracle writes no tiles and draws no RNG.
			rng.next_range(origin.0 - 200, origin.0 + 200);
		}
	}
}

/// The oracle keeps rejecting the jungle and snow bands for the first
/// `width`/`2 * width` attempts, but never the centre band.
fn origin_allowed(
	x: i32,
	width: i32,
	jungle_origin_x: i32,
	jungle_clearance: i32,
	snow_origin_left: i32,
	snow_origin_right: i32,
	attempts: i32,
) -> bool {
	let mut near_jungle = (x - jungle_origin_x).abs() < jungle_clearance;
	let near_center = (x - width / 2).abs() < 300;
	let mut near_snow = x > snow_origin_left - 300 && x < snow_origin_right + 300;
	if attempts >= width {
		near_jungle = false;
	}
	if attempts >= width * 2 {
		near_snow = false;
	}
	!(near_jungle | near_center | near_snow)
}

#[derive(Clone, Copy, Debug)]
struct Rect {
	left: i32,
	width: i32,
}

impl Rect {
	fn center_x(self) -> i32 {
		self.left + self.width / 2
	}
}

/// `SurfaceMap` from `Terraria.GameContent.Biomes.Desert`. Only the height
/// lookup is used by `DunesBiome`; `Top`, `Bottom` and `Average` are not.
struct SurfaceMap {
	heights: Vec<i16>,
	x: i32,
}

impl SurfaceMap {
	fn from_area(tiles: &crate::world::TileGrid, start_x: i32, width: i32) -> Self {
		let scan_height = tiles.height / 2;
		let mut heights = vec![0i16; width as usize];
		for i in start_x..start_x + width {
			let mut found = false;
			let mut surface = 0;
			for j in 50..50 + scan_height {
				let tile = tiles.get(i, j).expect("surface scan inside world");
				if tile.active {
					if is_cloud(tile.tile_type) {
						found = false;
					} else if !found {
						surface = j;
						found = true;
					}
				}
				if !found {
					surface = scan_height + 50;
				}
			}
			heights[(i - start_x) as usize] = surface as i16;
		}
		Self {
			heights,
			x: start_x,
		}
	}

	fn get(&self, absolute_x: i32) -> i16 {
		self.heights[(absolute_x - self.x) as usize]
	}
}

fn is_cloud(tile_type: u16) -> bool {
	matches!(tile_type, 189 | 196 | 460 | 717 | 718 | 719)
}

struct DunesDescription {
	area: Rect,
	surface: SurfaceMap,
	wind_left: bool,
}

impl DunesDescription {
	fn create_from_placement(
		tiles: &crate::world::TileGrid,
		origin_x: i32,
		width: i32,
		rng: &mut UnifiedRandom,
	) -> Self {
		let area = Rect {
			left: origin_x - width / 2,
			width,
		};
		Self {
			area,
			surface: SurfaceMap::from_area(tiles, area.left - 20, area.width + 40),
			wind_left: rng.next_below(2) == 0,
		}
	}
}

fn place(world: &mut World, origin: (i32, i32), rng: &mut UnifiedRandom) {
	// Both heights only size `Rectangle.Height`, which Dunes never reads.
	rng.next_range(60, 100);
	rng.next_range(60, 100);
	let random = rng.next_range(150, 251);
	let random2 = rng.next_range(150, 251);

	// Both descriptions read the pre-Dunes tiles before either is placed.
	let description = DunesDescription::create_from_placement(
		&world.tiles,
		origin.0 - random / 2 + 30,
		random,
		rng,
	);
	let description2 = DunesDescription::create_from_placement(
		&world.tiles,
		origin.0 + random2 / 2 - 30,
		random2,
		rng,
	);

	place_single(world, &description, rng);
	place_single(world, &description2, rng);
}

fn place_single(world: &mut World, description: &DunesDescription, rng: &mut UnifiedRandom) {
	let num = rng.next_below(3) + 8;
	for i in 0..num - 1 {
		let num2 = (2.0 / f64::from(num) * f64::from(description.area.width)) as i32;
		let mut num3 = ((f64::from(i) / f64::from(num) * f64::from(description.area.width))
			+ f64::from(description.area.left)) as i32
			+ num2 * 2 / 5;
		num3 += rng.next_range(-5, 6);
		let num4 = f64::from(i) / f64::from(num - 2);
		let num5 = 1.0 - (num4 - 0.5).abs() * 2.0;
		place_hill(
			world,
			num3 - num2 / 2,
			num3 + num2 / 2,
			(num5 * 0.3 + 0.2) * HEIGHT_SCALE,
			description,
			rng,
		);
	}

	let num6 = rng.next_below(2) + 1;
	for _ in 0..num6 {
		let num7 = description.area.width / 2;
		let x = description.area.center_x() + rng.next_range(-10, 11);
		place_hill(
			world,
			x - num7 / 2,
			x + num7 / 2,
			0.8 * HEIGHT_SCALE,
			description,
			rng,
		);
	}
}

fn place_hill(
	world: &mut World,
	start_x: i32,
	end_x: i32,
	scale: f64,
	description: &DunesDescription,
	rng: &mut UnifiedRandom,
) {
	let start = (start_x, i32::from(description.surface.get(start_x)));
	let end = (end_x, i32::from(description.surface.get(end_x)));
	let mut point = (
		(start.0 + end.0) / 2,
		(start.1 + end.1) / 2 - (35.0 * scale) as i32,
	);

	let num = (end.0 - point.0) / 4;
	let min_value = (end.0 - point.0) / 16;
	let offset = rng.next_range(min_value, num + 1);
	if description.wind_left {
		point.0 -= offset;
	} else {
		point.0 += offset;
	}

	let point2 = (0, (scale * 12.0) as i32);
	let point3 = (point2.0 / -2, point2.1 / -2);
	let first_anchor = if description.wind_left {
		point2
	} else {
		point3
	};
	let second_anchor = if description.wind_left {
		point3
	} else {
		point2
	};
	place_curved_line(world, start, point, first_anchor, description);
	place_curved_line(world, point, end, second_anchor, description);
}

fn place_curved_line(
	world: &mut World,
	start: (i32, i32),
	end: (i32, i32),
	anchor_offset: (i32, i32),
	description: &DunesDescription,
) {
	let mut p = ((start.0 + end.0) / 2, (start.1 + end.1) / 2);
	p.0 += anchor_offset.0;
	p.1 += anchor_offset.1;

	let v1 = (f64::from(start.0), f64::from(start.1));
	let v2 = (f64::from(end.0), f64::from(end.1));
	let v3 = (f64::from(p.0), f64::from(p.1));
	let num = 0.5 / (v2.0 - v1.0);

	let mut point = (-1, -1);
	let mut t = 0.0;
	while t <= 1.0 {
		let v4 = lerp(v1, v3, t);
		let v5 = lerp(v3, v2, t);
		let lerped = lerp(v4, v5, t);
		let p2 = (lerped.0 as i32, lerped.1 as i32);
		if p2 != point {
			point = p2;
			let num3 = description.area.width / 2 - (p2.0 - description.area.center_x()).abs();
			let num4 = i32::from(description.surface.get(p2.0))
				.wrapping_add(csharp_to_int(f64::from(num3).sqrt() * 3.0));

			for i in p2.1 - 10..p2.1 {
				let tile = world.tiles.get_mut(p2.0, i).expect("clear inside world");
				if tile.active && tile.tile_type != 53 {
					tile.active = false;
					tile.tile_type = 0;
					tile.wall = 0;
					tile.liquid = 0;
					tile.liquid_type = 0;
				}
			}
			for j in p2.1..num4 {
				let tile = world.tiles.get_mut(p2.0, j).expect("fill inside world");
				tile.active = true;
				tile.tile_type = 53;
				tile.liquid = 0;
				tile.liquid_type = 0;
			}
		}
		t += num;
	}
}

/// Unchecked C# `(int)double`: NaN and out-of-range values become `int.MinValue`
/// on x64/Mono. `num3` can be negative, so `Math.Sqrt` can return NaN here.
fn csharp_to_int(value: f64) -> i32 {
	if value.is_nan() || value < -2_147_483_648.0 || value >= 2_147_483_648.0 {
		i32::MIN
	} else {
		value as i32
	}
}

fn lerp(value1: (f64, f64), value2: (f64, f64), amount: f64) -> (f64, f64) {
	(
		value1.0 + (value2.0 - value1.0) * amount,
		value1.1 + (value2.1 - value1.1) * amount,
	)
}

#[cfg(test)]
mod tests {
	use super::{is_cloud, origin_allowed, SurfaceMap};
	use crate::world::TileGrid;

	#[test]
	fn unchecked_casts_match_mono() {
		use super::csharp_to_int;
		assert_eq!(csharp_to_int(233.9), 233);
		assert_eq!(csharp_to_int(-0.5), 0);
		assert_eq!(csharp_to_int(f64::NAN), i32::MIN);
		assert_eq!(csharp_to_int(1e20), i32::MIN);
		assert_eq!(csharp_to_int(-1e20), i32::MIN);
	}

	#[test]
	fn rejection_bands_expire_after_their_attempt_limits() {
		let allowed = |x, attempts| origin_allowed(x, 4200, 840, 600, 2468, 2756, attempts);
		assert!(!allowed(840, 1));
		assert!(allowed(840, 4200));
		assert!(!allowed(2468, 1));
		assert!(allowed(2468, 8400));
		// The centre band is never disabled.
		assert!(!allowed(2100, i32::MAX));
	}

	#[test]
	fn cloud_tiles_do_not_count_as_surface() {
		let mut tiles = TileGrid::new(1, 200);
		let tile = tiles.get_mut(0, 60).unwrap();
		tile.active = true;
		tile.tile_type = 189; // cloud
		let tile = tiles.get_mut(0, 70).unwrap();
		tile.active = true;
		tile.tile_type = 1; // stone

		let surface = SurfaceMap::from_area(&tiles, 0, 1);
		assert_eq!(surface.get(0), 70);
	}

	#[test]
	fn empty_column_falls_back_below_the_scan() {
		let tiles = TileGrid::new(1, 200);
		let surface = SurfaceMap::from_area(&tiles, 0, 1);
		// `Main.maxTilesY / 2 + 50`.
		assert_eq!(surface.get(0), 150);
	}

	#[test]
	fn recognises_the_cloud_tile_set() {
		for tile_type in [189, 196, 460, 717, 718, 719] {
			assert!(is_cloud(tile_type));
		}
		assert!(!is_cloud(1));
		assert!(!is_cloud(53));
	}
}
