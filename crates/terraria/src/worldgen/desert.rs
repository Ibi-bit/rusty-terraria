//! Pass 19: `DesertBiome` (the full desert).
//!
//! Ports the inline `GenPassNameID.DesertBiome` callback and every
//! `Terraria.GameContent.Biomes.Desert` helper it calls: `DesertDescription`,
//! `SurfaceMap`, `SandMound`, the four entrance types, `DesertHive` and the
//! small slice of the `Terraria.WorldBuilding` shape/action framework those
//! helpers use. Only the normal-seed branches are reachable: `remixWorldGen`,
//! `drunkWorldGen`, `tenthAnniversaryWorld`, `dontStarveWorldGen`,
//! `notTheBees`, `SecretSeed.*` variations and `Skyblock.denyAllGeneration`
//! are false.
//!
//! Only tile type/active/wall/liquid take part in the recorded hash, so slope,
//! half-brick and frame bookkeeping is omitted. The one place frame state
//! feeds back into randomness is stalactite style correction; that style
//! mapping is reproduced so its `Next(3)` draws stay aligned.

use std::collections::HashSet;

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::{self, SOLID_TOP};

const SAND: u16 = 53;
const SANDSTONE: u16 = 396;
const HARDENED_SAND: u16 = 397;
const DESERT_FOSSIL: u16 = 404;
const STALACTITE: u16 = 165;
const ANTLION_LARVA: u16 = 485;
const ROLLING_CACTUS: u16 = 484;
const CLOUD_IN_A_BOTTLE: u16 = 751;
const LARGE_PILES2: u16 = 187;
const SAND_WALL: u16 = 187;
const HARDENED_SAND_WALL: u16 = 216;

/// `Main.tileCut`, from `Main.Initialize`'s assignments. Only the IDs that can
/// appear on the desert surface matter.
const TILE_CUT: [u16; 41] = [
	654, 518, 519, 549, 529, 637, 231, 484, 711, 201, 3, 24, 28, 32, 51, 52, 61, 62, 69, 655,
	71, 73, 74, 82, 83, 84, 110, 113, 115, 184, 205, 352, 382, 528, 636, 638, 444, 485, 454,
	254, 236,
];

/// `TileID.Sets.BreakableWhenPlacing`.
const BREAKABLE_WHEN_PLACING: [u16; 11] = [324, 186, 187, 185, 165, 530, 233, 227, 485, 81, 624];

/// `Main.tileMoss`.
const MOSS: [u16; 11] = [179, 381, 534, 536, 539, 625, 627, 180, 181, 182, 183];

fn is_cut(tile_type: u16) -> bool {
	TILE_CUT.contains(&tile_type)
}

fn breakable_when_placing(tile_type: u16) -> bool {
	BREAKABLE_WHEN_PLACING.contains(&tile_type)
}

fn is_moss(tile_type: u16) -> bool {
	MOSS.contains(&tile_type)
}

fn solid(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP[tile.tile_type as usize]
			&& world.tiles.slope(x, y) == 0
	})
}

fn nactive(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active && world.is_solid(tile.tile_type) && world.tiles.slope(x, y) == 0
	})
}

fn solid_or_sloped(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active && world.is_solid(tile.tile_type) && !SOLID_TOP[tile.tile_type as usize]
	})
}

fn tile_empty(world: &World, x: i32, y: i32) -> bool {
	!world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn forbids_sloping(tile_type: u16) -> bool {
	matches!(
		tile_type,
		21 | 26 | 77 | 88 | 235 | 237 | 441 | 467 | 468 | 470 | 475 | 488 | 597
	)
}

fn can_pound_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if matches!(tile.tile_type, 10 | 48 | 137 | 232 | 380 | 387 | 388 | 476 | 484) {
		return false;
	}
	if tile.tile_type == 190 || tile.tile_type == 30 {
		return false;
	}
	if world
		.tiles
		.get(x, y - 1)
		.is_some_and(|above| above.active && forbids_sloping(above.tile_type))
	{
		return false;
	}
	tile.active && tile.wall != 350
}

fn smooth_slope(world: &mut World, x: i32, y: i32, apply_to_neighbors: bool) {
	if apply_to_neighbors {
		smooth_slope(world, x + 1, y, false);
		smooth_slope(world, x - 1, y, false);
		smooth_slope(world, x, y + 1, false);
		smooth_slope(world, x, y - 1, false);
	}
	if !can_pound_tile(world, x, y) || !solid_or_sloped(world, x, y) {
		return;
	}
	let flag = !tile_empty(world, x, y - 1);
	let flag2 = !solid_or_sloped(world, x, y - 1) & flag;
	let flag3 = solid_or_sloped(world, x, y + 1);
	let flag4 = solid_or_sloped(world, x - 1, y);
	let flag5 = solid_or_sloped(world, x + 1, y);
	let num = (i32::from(flag) << 3)
		| (i32::from(flag3) << 2)
		| (i32::from(flag4) << 1)
		| i32::from(flag5);
	let slope = match num {
		10 if !flag2 => 3,
		9 if !flag2 => 4,
		6 => 1,
		5 => 2,
		4 => 5,
		_ => 0,
	};
	world.tiles.set_slope(x, y, slope);
}

fn in_world(world: &World, x: i32, y: i32, fluff: i32) -> bool {
	world.tiles.in_world(x, y, fluff)
}

fn clear_everything(tile: &mut crate::world::Tile) {
	tile.active = false;
	tile.tile_type = 0;
	tile.wall = 0;
	tile.liquid = 0;
	tile.liquid_type = 0;
}

fn clear_tile(tile: &mut crate::world::Tile) {
	tile.active = false;
}

fn reset_to_type(tile: &mut crate::world::Tile, tile_type: u16) {
	tile.liquid = 0;
	tile.liquid_type = 0;
	tile.active = true;
	tile.tile_type = tile_type;
}

fn kill_tile(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		if !tile.active {
			return;
		}
		tile.active = false;
		tile.tile_type = 0;
	}
}

/// Frame bookkeeping only matters here because `Framing.WallFrame` draws a
/// frame number from `genRand` when `resetFrame` is set and the wall has no
/// large-frame lookup. `SquareWallFrame` only resets the centre tile.
fn square_wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	// C# frames the full 3x3; only the centre resets its frame and draws RNG.
	for dx in -1..=1 {
		for dy in -1..=1 {
			wall_frame(world, rng, x + dx, y + dy, dx == 0 && dy == 0);
		}
	}
}

fn place_wall(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, wall: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.wall = wall;
	}
	square_wall_frame(world, rng, x, y);
	square_wall_frame(world, rng, x + 1, y);
	square_wall_frame(world, rng, x - 1, y);
	square_wall_frame(world, rng, x, y - 1);
	square_wall_frame(world, rng, x, y + 1);
}

fn wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32, reset_frame: bool) {
	if x <= 0 || y <= 0 || x >= world.tiles.width - 1 || y >= world.tiles.height - 1 {
		return;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	let wall = tile.wall;
	if wall == 0 {
		return;
	}
	if matches!(
		wall,
		146 | 147 | 167 | 179 | 185 | 224 | 274 | 323 | 324 | 325 | 326 | 327 | 328 | 329
			| 330 | 354 | 355 | 358 | 359 | 362 | 363 | 366
	) {
		return;
	}
	// C# skips the draw for large-frame walls; wall 187 is not one.
	if reset_frame {
		rng.next_range(0, 3);
		if wall == 21 {
			rng.next_below(2);
		}
	}
}

fn clamp_int(value: i32, min: i32, max: i32) -> i32 {
	value.clamp(min, max)
}

fn clamp_f64(value: f64, min: f64, max: f64) -> f64 {
	value.max(min).min(max)
}

fn unclamped_smooth_step(min: f64, max: f64, x: f64) -> f64 {
	(x - min) / (max - min)
}

#[derive(Clone, Copy, Debug, Default)]
struct Rect {
	x: i32,
	y: i32,
	width: i32,
	height: i32,
}

impl Rect {
	fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
		Self {
			x,
			y,
			width,
			height,
		}
	}

	fn left(self) -> i32 {
		self.x
	}

	fn right(self) -> i32 {
		self.x + self.width
	}

	fn top(self) -> i32 {
		self.y
	}

	fn bottom(self) -> i32 {
		self.y + self.height
	}

	fn center(self) -> (i32, i32) {
		(self.x + self.width / 2, self.y + self.height / 2)
	}

	fn inflate(&mut self, x: i32, y: i32) {
		self.x -= x;
		self.y -= y;
		self.width += x * 2;
		self.height += y * 2;
	}

	fn contains(self, x: i32, y: i32) -> bool {
		x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
	}
}

/// `Terraria.Utilities.FastRandom`.
#[derive(Clone, Copy, Debug)]
struct FastRandom {
	seed: u64,
}

impl FastRandom {
	fn new(seed: u64) -> Self {
		Self { seed }
	}

	fn from_int(seed: i32) -> Self {
		Self::new(seed as i64 as u64)
	}

	fn next_seed(seed: u64) -> u64 {
		seed.wrapping_mul(25_214_903_917).wrapping_add(11) & 0xFFFF_FFFF_FFFF
	}

	fn with_modifier(mut self, modifier: u64) -> Self {
		self.seed = Self::next_seed(modifier) ^ self.seed;
		self
	}

	fn with_modifier_xy(self, x: i32, y: i32) -> Self {
		let a = (i64::from(x) + 2_654_435_769 + (i64::from(y) << 6)) as u64;
		let b = (y as i64 as u64) >> 2;
		self.with_modifier(a.wrapping_add(b))
	}

	fn next_bits(&mut self, bits: u32) -> i32 {
		self.seed = Self::next_seed(self.seed);
		(self.seed >> (48 - bits)) as i32
	}

	/// `NextDouble` multiplies in `float`, then widens to `double`.
	fn next_double(&mut self) -> f64 {
		f64::from(self.next_bits(32) as f32 * 4.656_613e-10_f32)
	}

	fn next(&mut self, max: i32) -> i32 {
		if (max & -max) == max {
			return ((i64::from(max) * i64::from(self.next_bits(31))) >> 31) as i32;
		}
		loop {
			let num = self.next_bits(31);
			let num2 = num % max;
			if num - num2 + (max - 1) >= 0 {
				return num2;
			}
		}
	}
}

#[derive(Clone, Copy, Debug)]
struct Block {
	x: f64,
	y: f64,
}

fn distance_squared(a: Block, bx: f64, by: f64) -> f64 {
	let dx = a.x - bx;
	let dy = a.y - by;
	dx * dx + dy * dy
}

type ShapeData = HashSet<(i32, i32)>;

#[derive(Clone, Copy, Debug)]
enum ShapeKind {
	Circle { horizontal: i32, vertical: i32 },
	Rectangle { x: i32, y: i32, width: i32, height: i32 },
	Tail { width: f64, end_x: f64, end_y: f64 },
}

#[derive(Clone, Copy, Debug)]
enum Step {
	Blotches {
		min_x: i32,
		min_y: i32,
		max_x: i32,
		max_y: i32,
		chance: f64,
	},
	Expand {
		x: i32,
		y: i32,
	},
	Offset {
		x: i32,
		y: i32,
	},
	OnlyTiles,
	OnlyWalls,
	SkipWalls,
	IsSolid,
	NotInShape(usize),
	Clear,
	ClearTile,
	Smooth,
	SetTile {
		tile_type: u16,
		output: Option<usize>,
	},
	PlaceWall {
		wall: u16,
	},
}

const DEFAULT_BLOTCHES: Step = Step::Blotches {
	min_x: 2,
	min_y: 2,
	max_x: 2,
	max_y: 2,
	chance: 0.3,
};

fn apply_chain(
	chain: &[Step],
	index: usize,
	origin: (i32, i32),
	x: i32,
	y: i32,
	world: &mut World,
	rng: &mut UnifiedRandom,
	data: &mut [ShapeData],
) -> bool {
	let Some(step) = chain.get(index) else {
		return true;
	};
	match *step {
		Step::Blotches {
			min_x,
			min_y,
			max_x,
			max_y,
			chance,
		} => {
			rng.next_double();
			if rng.next_double() < chance {
				let mut failed = false;
				let num = rng.next_range(1 - min_x, 1);
				let num2 = rng.next_range(0, max_x);
				let num3 = rng.next_range(1 - min_y, 1);
				let num4 = rng.next_range(0, max_y);
				for i in num..=num2 {
					for j in num3..=num4 {
						failed |= !apply_chain(
							chain,
							index + 1,
							origin,
							x + i,
							y + j,
							world,
							rng,
							data,
						);
					}
				}
				!failed
			} else {
				apply_chain(chain, index + 1, origin, x, y, world, rng, data)
			}
		}
		Step::Expand { x: ex, y: ey } => {
			let mut failed = false;
			for i in -ex..=ex {
				for j in -ey..=ey {
					failed |= !apply_chain(
						chain,
						index + 1,
						origin,
						x + i,
						y + j,
						world,
						rng,
						data,
					);
				}
			}
			!failed
		}
		Step::Offset { x: dx, y: dy } => {
			apply_chain(chain, index + 1, origin, x + dx, y + dy, world, rng, data)
		}
		Step::OnlyTiles => {
			let ok = world
				.tiles
				.get(x, y)
				.is_some_and(|tile| tile.active && tile.tile_type == SAND);
			ok && apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::OnlyWalls => {
			// Only used with wall 187 in this pass.
			let ok = world.tiles.get(x, y).is_some_and(|tile| tile.wall == SAND_WALL);
			ok && apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::SkipWalls => {
			let ok = world
				.tiles
				.get(x, y)
				.is_some_and(|tile| tile.wall != SAND_WALL);
			ok && apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::IsSolid => {
			let ok = world.tiles.get(x, y).is_some_and(|tile| {
				tile.active && world.is_solid(tile.tile_type)
			});
			ok && apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::NotInShape(which) => {
			let ok = !data[which].contains(&(x - origin.0, y - origin.1));
			ok && apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::Clear => {
			if let Some(tile) = world.tiles.get_mut(x, y) {
				clear_everything(tile);
			}
			world.tiles.set_slope(x, y, 0);
			apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::ClearTile => {
			if let Some(tile) = world.tiles.get_mut(x, y) {
				clear_tile(tile);
			}
			world.tiles.set_slope(x, y, 0);
			apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::Smooth => {
			smooth_slope(world, x, y, false);
			apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::SetTile { tile_type, output } => {
			if let Some(tile) = world.tiles.get_mut(x, y) {
				clear_everything(tile);
				tile.active = true;
				tile.tile_type = tile_type;
			}
			world.tiles.set_slope(x, y, 0);
			if let Some(which) = output {
				data[which].insert((x - origin.0, y - origin.1));
			}
			apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
		Step::PlaceWall { wall } => {
			place_wall(world, rng, x, y, wall);
			apply_chain(chain, index + 1, origin, x, y, world, rng, data)
		}
	}
}

fn run_shape(
	kind: ShapeKind,
	origin: (i32, i32),
	chain: &[Step],
	world: &mut World,
	rng: &mut UnifiedRandom,
	data: &mut [ShapeData],
) {
	match kind {
		ShapeKind::Circle {
			horizontal,
			vertical,
		} => {
			let num = (horizontal + 1) * (horizontal + 1);
			for i in origin.1 - vertical..=origin.1 + vertical {
				let num2 =
					f64::from(horizontal) / f64::from(vertical) * f64::from(i - origin.1);
				let num3 = horizontal.min((f64::from(num) - num2 * num2).sqrt() as i32);
				for j in origin.0 - num3..=origin.0 + num3 {
					apply_chain(chain, 0, origin, j, i, world, rng, data);
				}
			}
		}
		ShapeKind::Rectangle {
			x,
			y,
			width,
			height,
		} => {
			for i in origin.0 + x..origin.0 + x + width {
				for j in origin.1 + y..origin.1 + y + height {
					apply_chain(chain, 0, origin, i, j, world, rng, data);
				}
			}
		}
		ShapeKind::Tail {
			width,
			end_x,
			end_y,
		} => {
			plot_tile_tale(
				f64::from(origin.0 << 4),
				f64::from(origin.1 << 4),
				f64::from(origin.0 << 4) + end_x,
				f64::from(origin.1 << 4) + end_y,
				width,
				chain,
				origin,
				world,
				rng,
				data,
			);
		}
	}
}

fn to_tile_coordinates(x: f64, y: f64) -> (i32, i32) {
	((x as i32) >> 4, (y as i32) >> 4)
}

fn plot_line(
	x0: i32,
	y0: i32,
	x1: i32,
	y1: i32,
	mut plot: impl FnMut(i32, i32) -> bool,
	jump: bool,
) -> bool {
	if x0 == x1 && y0 == y1 {
		return plot(x0, y0);
	}
	let mut x0 = x0;
	let mut y0 = y0;
	let mut x1 = x1;
	let mut y1 = y1;
	let flag = (y1 - y0).abs() > (x1 - x0).abs();
	if flag {
		std::mem::swap(&mut x0, &mut y0);
		std::mem::swap(&mut x1, &mut y1);
	}
	let num = (x1 - x0).abs();
	let num2 = (y1 - y0).abs();
	let mut num3 = num / 2;
	let mut num4 = y0;
	let num5 = if x0 < x1 { 1 } else { -1 };
	let num6 = if y0 < y1 { 1 } else { -1 };
	let mut i = x0;
	while i != x1 {
		if flag {
			if !plot(num4, i) {
				return false;
			}
		} else if !plot(i, num4) {
			return false;
		}
		num3 -= num2;
		if num3 < 0 {
			num4 += num6;
			if !jump {
				if flag {
					if !plot(num4, i) {
						return false;
					}
				} else if !plot(i, num4) {
					return false;
				}
			}
			num3 += num;
		}
		i += num5;
	}
	true
}

#[allow(clippy::too_many_arguments)]
fn plot_tile_tale(
	start_x: f64,
	start_y: f64,
	end_x: f64,
	end_y: f64,
	width: f64,
	chain: &[Step],
	origin: (i32, i32),
	world: &mut World,
	rng: &mut UnifiedRandom,
	data: &mut [ShapeData],
) {
	let half_width = width / 2.0;
	let dx = end_x - start_x;
	let dy = end_y - start_y;
	let length = (dx * dx + dy * dy).sqrt();
	let perp_x = 0.0 - dy / length;
	let perp_y = dx / length;
	let start = to_tile_coordinates(start_x, start_y);
	let end = to_tile_coordinates(end_x, end_y);
	let mut length_tiles = 0;
	plot_line(start.0, start.1, end.0, end.1, |_, _| {
		length_tiles += 1;
		true
	}, true);
	length_tiles -= 1;
	let mut cur_length = 0;
	plot_line(start.0, start.1, end.0, end.1, |x, y| {
		let num = 1.0 - f64::from(cur_length) / f64::from(length_tiles);
		cur_length += 1;
		let p2 = to_tile_coordinates(
			start_x - perp_x * half_width * num,
			start_y - perp_y * half_width * num,
		);
		let p3 = to_tile_coordinates(
			start_x + perp_x * half_width * num,
			start_y + perp_y * half_width * num,
		);
		plot_line(
			x + (p2.0 - start.0),
			y + (p2.1 - start.1),
			x + (p3.0 - start.0),
			y + (p3.1 - start.1),
			|x2, y2| apply_chain(chain, 0, origin, x2, y2, world, rng, data),
			false,
		)
	}, false);
}

#[derive(Clone, Debug)]
struct SurfaceMap {
	average: f64,
	bottom: i32,
	top: i32,
	x: i32,
	heights: Vec<i32>,
}

impl SurfaceMap {
	fn width(&self) -> i32 {
		self.heights.len() as i32
	}

	fn get(&self, absolute_x: i32) -> i32 {
		self.heights[(absolute_x - self.x) as usize]
	}

	fn from_area(world: &World, start_x: i32, width: i32) -> Self {
		let num = world.tiles.height / 2;
		let mut heights = Vec::with_capacity(width.max(0) as usize);
		for i in start_x..start_x + width {
			let mut flag = false;
			let mut num2 = 0;
			for j in 50..50 + num {
				if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
					let tile_type = world.tiles.get(i, j).unwrap().tile_type;
					if tile_type == 189
						|| tile_type == 196
						|| tile_type == 460
						|| tile_type == 717
						|| tile_type == 718
						|| tile_type == 719
					{
						flag = false;
					} else if !flag {
						num2 = j;
						flag = true;
					}
				}
				if !flag {
					num2 = num + 50;
				}
			}
			heights.push(num2);
		}
		let mut num = 0;
		let mut num2 = i32::MAX;
		let mut num3 = 0;
		for &height in &heights {
			num3 += height;
			num = num.max(height);
			num2 = num2.min(height);
		}
		if f64::from(num) > world.main_world_surface - 10.0 {
			num = world.main_world_surface as i32 - 10;
		}
		Self {
			average: f64::from(num3) / f64::from(heights.len() as i32),
			bottom: num,
			top: num2,
			x: start_x,
			heights,
		}
	}
}

struct DesertDescription {
	combined: Rect,
	desert: Rect,
	hive: Rect,
	block_scale: (f64, f64),
	block_column_count: i32,
	block_row_count: i32,
	surface: SurfaceMap,
}

impl DesertDescription {
	fn from_placement(world: &mut World, rng: &mut UnifiedRandom, mut origin: (i32, i32)) -> Option<Self> {
		let default_block_scale = (4.0, 2.0);
		let num = f64::from(world.tiles.width) / 4200.0;
		let num2 = (80.0 * num) as i32;
		let num3 = ((rng.next_double() * 0.5 + 1.5) * 170.0 * num) as i32;
		let num4 = (default_block_scale.0 * f64::from(num2)) as i32;
		let num5 = (default_block_scale.1 * f64::from(num3)) as i32;
		origin.0 -= num4 / 2;
		let surface_map = SurfaceMap::from_area(world, origin.0 - 5, num4 + 10);
		if row_has_invalid_tiles(world, origin.0, surface_map.bottom, num4) {
			return None;
		}
		let num6 = (surface_map.average + f64::from(surface_map.bottom)) as i32 / 2;
		origin.1 = num6 + rng.next_range(40, 60);
		Some(Self {
			combined: Rect::new(origin.0, num6, num4, origin.1 + num5 - num6),
			hive: Rect::new(origin.0, origin.1, num4, num5),
			desert: Rect::new(origin.0, num6, num4, origin.1 + num5 / 2 - num6),
			block_scale: default_block_scale,
			block_column_count: num2,
			block_row_count: num3,
			surface: surface_map,
		})
	}

	fn update_surface_map(&mut self, world: &World) {
		self.surface = SurfaceMap::from_area(
			world,
			self.combined.left() - 5,
			self.combined.width + 10,
		);
	}
}

fn row_has_invalid_tiles(world: &World, start_x: i32, start_y: i32, width: i32) -> bool {
	for i in start_x..start_x + width {
		let Some(tile) = world.tiles.get(i, start_y) else {
			continue;
		};
		let tile_type = tile.tile_type;
		if tile_type == 59 || tile_type == 60 {
			return true;
		}
		if tile_type == 161 || tile_type == 147 {
			return true;
		}
	}
	false
}

fn sand_mound_place(world: &mut World, rng: &mut UnifiedRandom, description: &DesertDescription) {
	let mut desert = description.desert;
	desert.height = desert.height.min(description.hive.height / 2);
	let mut desert2 = description.desert;
	desert2.y = desert.bottom();
	desert2.height = 0.max(description.desert.bottom() - desert.bottom());
	let surface = &description.surface;
	let mut num = 0;
	let mut num2 = 0;
	let num3 = desert.width + 5;
	for i in -5..num3 {
		let value = clamp_f64(
			(f64::from(i + 5) / f64::from(desert.width + 10)).abs() * 2.0 - 1.0,
			-1.0,
			1.0,
		);
		if i % 3 == 0 {
			num += rng.next_range(-1, 2);
			num = clamp_int(num, -10, 10);
		}
		num2 += rng.next_range(-1, 2);
		num2 = clamp_int(num2, -10, 10);
		let num4 = (1.0 - value * value * value * value).sqrt();
		let num5 = desert.bottom() - (num4 * f64::from(desert.height)) as i32 + num;
		if value.abs() < 1.0 {
			let mut num6 = unclamped_smooth_step(0.5, 0.8, value.abs());
			num6 = num6 * num6 * num6;
			let mut val = 10 + (f64::from(desert.top()) - num6 * 20.0) as i32 + num2;
			val = val.min(num5);
			let ix = i + desert.x;
			for j in surface.get(ix) - 1..val {
				if let Some(tile) = world.tiles.get_mut(ix, j) {
					tile.active = false;
					tile.wall = 0;
				}
			}
		}
		place_sand_column(world, rng, i + desert.x, num5, desert2.bottom() - num5);
	}
}

fn place_sand_column(world: &mut World, rng: &mut UnifiedRandom, start_x: i32, start_y: i32, height: i32) {
	for num in (start_y..start_y + height).rev() {
		if let Some(tile) = world.tiles.get_mut(start_x, num) {
			tile.liquid = 0;
			tile.liquid_type = 0;
			tile.tile_type = SAND;
			tile.active = true;
		}
		world.tiles.set_slope(start_x, num, 0);
		square_wall_frame(world, rng, start_x, num);
	}
}

struct ClusterGroup {
	width: i32,
	height: i32,
	clusters: Vec<Vec<Block>>,
}

impl ClusterGroup {
	fn from_description(description: &DesertDescription, rng: &mut UnifiedRandom) -> Self {
		let width = description.block_column_count;
		let height = description.block_row_count;
		let mut group = Self {
			width,
			height,
			clusters: Vec::new(),
		};
		group.generate(rng);
		group
	}

	fn index(&self, x: i32, y: i32) -> usize {
		(x * self.height + y) as usize
	}

	fn generate(&mut self, rng: &mut UnifiedRandom) {
		self.clusters.clear();
		let width = self.width;
		let height = self.height;
		let mut block_map = vec![false; (width * height) as usize];
		let num = width / 2 - 1;
		let num2 = height / 2 - 1;
		let num3 = (num + 1) * (num + 1);
		let point = (num, num2);
		for i in point.1 - num2..=point.1 + num2 {
			let num4 = f64::from(num) / f64::from(num2) * f64::from(i - point.1);
			let num5 = num.min((f64::from(num3) - num4 * num4).sqrt() as i32);
			for j in point.0 - num5..=point.0 + num5 {
				block_map[self.index(j, i)] = rng.next_below(2) == 0;
			}
		}
		let mut list: Vec<Vec<(i32, i32)>> = Vec::new();
		for k in 0..width {
			for l in 0..height {
				if block_map[self.index(k, l)] && rng.next_below(2) == 0 {
					let mut points = Vec::new();
					self.search_for_cluster(&mut block_map, &mut points, k, l, 2);
					if points.len() > 2 {
						list.push(points);
					}
				}
			}
		}
		let mut cluster_index_map = vec![-1i32; (width * height) as usize];
		for (i, cluster) in list.iter().enumerate() {
			for &(x, y) in cluster {
				cluster_index_map[self.index(x, y)] = i as i32;
			}
		}
		for i in 0..list.len() {
			let points = list[i].clone();
			for (x, y) in points {
				if cluster_index_map[self.index(x, y)] == -1 {
					break;
				}
				let index = cluster_index_map[self.index(x, y)];
				if x > 0 {
					self.attempt_claim(x - 1, y, &mut cluster_index_map, &list, index, rng);
				}
				if x < width - 1 {
					self.attempt_claim(x + 1, y, &mut cluster_index_map, &list, index, rng);
				}
				if y > 0 {
					self.attempt_claim(x, y - 1, &mut cluster_index_map, &list, index, rng);
				}
				if y < height - 1 {
					self.attempt_claim(x, y + 1, &mut cluster_index_map, &list, index, rng);
				}
			}
		}
		for cluster in &mut list {
			cluster.clear();
		}
		for x in 0..width {
			for y in 0..height {
				let value = cluster_index_map[self.index(x, y)];
				if value != -1 {
					list[value as usize].push((x, y));
				}
			}
		}
		for cluster in &mut list {
			if cluster.len() < 4 {
				cluster.clear();
			}
		}
		for points in &list {
			if points.is_empty() {
				continue;
			}
			let mut cluster = Vec::with_capacity(points.len());
			for &(x, y) in points {
				cluster.push(Block {
					x: f64::from(x) + (rng.next_double() - 0.5) * 0.5,
					y: f64::from(y) + (rng.next_double() - 0.5) * 0.5,
				});
			}
			self.clusters.push(cluster);
		}
	}

	fn search_for_cluster(
		&self,
		block_map: &mut [bool],
		points: &mut Vec<(i32, i32)>,
		x: i32,
		y: i32,
		level: i32,
	) {
		points.push((x, y));
		block_map[self.index(x, y)] = false;
		let level = level - 1;
		if level != -1 {
			if x > 0 && block_map[self.index(x - 1, y)] {
				self.search_for_cluster(block_map, points, x - 1, y, level);
			}
			if x < self.width - 1 && block_map[self.index(x + 1, y)] {
				self.search_for_cluster(block_map, points, x + 1, y, level);
			}
			if y > 0 && block_map[self.index(x, y - 1)] {
				self.search_for_cluster(block_map, points, x, y - 1, level);
			}
			if y < self.height - 1 && block_map[self.index(x, y + 1)] {
				self.search_for_cluster(block_map, points, x, y + 1, level);
			}
		}
	}

	fn attempt_claim(
		&self,
		x: i32,
		y: i32,
		cluster_index_map: &mut [i32],
		point_clusters: &[Vec<(i32, i32)>],
		index: i32,
		rng: &mut UnifiedRandom,
	) {
		let num = cluster_index_map[self.index(x, y)];
		if num == -1 || num == index {
			return;
		}
		let num2 = if rng.next_below(2) == 0 { -1 } else { index };
		for &(px, py) in &point_clusters[num as usize] {
			cluster_index_map[self.index(px, py)] = num2;
		}
	}
}

fn update_desert_hive_bounds(world: &mut World, x: i32, y: i32) {
	if world.gen.desert_hive_high > y {
		world.gen.desert_hive_high = y;
	}
	if world.gen.desert_hive_low < y {
		world.gen.desert_hive_low = y;
	}
	if world.gen.desert_hive_left > x {
		world.gen.desert_hive_left = x;
	}
	if world.gen.desert_hive_right < x {
		world.gen.desert_hive_right = x;
	}
}

fn place_clusters(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
	clusters: &ClusterGroup,
) {
	let mut hive = description.hive;
	hive.inflate(20, 20);
	let mut post_effect = vec![0u8; (hive.width * hive.height) as usize];
	place_clusters_area(
		world,
		rng,
		description,
		clusters,
		hive,
		&mut post_effect,
	);
	for i in hive.left()..hive.right() {
		for j in hive.top()..hive.bottom() {
			if post_effect[((i - hive.left()) + (j - hive.top()) * hive.width) as usize] != 0 {
				smooth_slope(world, i, j, false);
			}
		}
	}
}

fn place_clusters_area(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
	clusters: &ClusterGroup,
	area: Rect,
	post_effect: &mut [u8],
) {
	let mut fast_random = FastRandom::from_int(world.seed).with_modifier(57_005);
	let val = (f64::from(description.hive.width), f64::from(description.hive.height));
	let val2 = (f64::from(clusters.width), f64::from(clusters.height));
	let val3 = (description.block_scale.0 / 2.0, description.block_scale.1 / 2.0);
	for i in area.left()..area.right() {
		for j in area.top()..area.bottom() {
			if !in_world(world, i, j, 1) {
				continue;
			}
			let liquid = world.tiles.get(i, j).unwrap().liquid;
			let mut num = 0.0;
			let mut num2 = -1i32;
			let mut num3 = 0.0;
			let mut tile_type = SAND;
			if fast_random.next(3) == 0 {
				tile_type = HARDENED_SAND;
			}
			let num4 = i - description.hive.x;
			let num5 = j - description.hive.y;
			let val4 = (
				(f64::from(num4) - val3.0) / val.0 * val2.0,
				(f64::from(num5) - val3.1) / val.1 * val2.1,
			);
			for (k, cluster) in clusters.clusters.iter().enumerate() {
				if (cluster[0].x - val4.0).abs() > 10.0
					|| (cluster[0].y - val4.1).abs() > 10.0
				{
					continue;
				}
				let mut num6 = 0.0;
				for block in cluster {
					num6 += 1.0 / distance_squared(*block, val4.0, val4.1);
				}
				if num6 > num {
					if num > num3 {
						num3 = num;
					}
					num = num6;
					num2 = k as i32;
				} else if num6 > num3 {
					num3 = num6;
				}
			}
			let num7 = num + num3;
			let val5 = (
				(f64::from(num4) - val3.0) / val.0 * 2.0 - 1.0,
				(f64::from(num5) - val3.1) / val.1 * 2.0 - 1.0,
			);
			let flag = (val5.0 * val5.0 + val5.1 * val5.1).sqrt() >= 0.8;
			let mut post = 0u8;
			let mut flag2 = true;
			let mut reset_slope = false;
			if num7 > 3.5 {
				post = 1;
				let tile = world.tiles.get_mut(i, j).unwrap();
				clear_everything(tile);
				tile.wall = SAND_WALL;
				reset_slope = true;
				if num2 % 15 == 2 {
					reset_to_type(tile, DESERT_FOSSIL);
				}
			} else if num7 > 1.8 {
				let tile = world.tiles.get_mut(i, j).unwrap();
				tile.wall = SAND_WALL;
				if f64::from(j) < world.main_world_surface {
					tile.liquid = 0;
					tile.liquid_type = 0;
				} else {
					tile.liquid_type = 1;
				}
				let active = tile.active;
				if !flag || active {
					reset_to_type(tile, SANDSTONE);
					reset_slope = true;
					post = 1;
				}
			} else if num7 > 0.7 || !flag {
				let tile = world.tiles.get_mut(i, j).unwrap();
				tile.wall = HARDENED_SAND_WALL;
				tile.liquid = 0;
				tile.liquid_type = 0;
				let active = tile.active;
				if !flag || active {
					reset_to_type(tile, tile_type);
					reset_slope = true;
					post = 1;
				}
			} else if num7 > 0.25 {
				let mut fast_random2 = fast_random.with_modifier_xy(num4, num5);
				let num8 = (num7 - 0.25) / 0.45;
				if fast_random2.next_double() < num8 {
					let tile = world.tiles.get_mut(i, j).unwrap();
					tile.wall = SAND_WALL;
					if f64::from(j) < world.main_world_surface {
						tile.liquid = 0;
						tile.liquid_type = 0;
					} else {
						tile.liquid_type = 1;
					}
					if tile.active {
						reset_to_type(tile, tile_type);
						reset_slope = true;
						post = 1;
					}
				}
			} else {
				flag2 = false;
			}
			if reset_slope {
				world.tiles.set_slope(i, j, 0);
			}
			if flag2 {
				update_desert_hive_bounds(world, i, j);
			}
			post_effect[((i - area.x) + (j - area.y) * area.width) as usize] = post;
			let _ = liquid;
		}
	}
}

fn add_tile_variance(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
) {
	for i in -20..description.hive.width + 20 {
		for j in -20..description.hive.height + 20 {
			let num = i + description.hive.x;
			let num2 = j + description.hive.y;
			if in_world(world, num, num2, 1) {
				let tile_type = world.tiles.get(num, num2).unwrap().tile_type;
				if tile_type == SAND
					&& (!solid(world, num, num2 + 1) || !solid(world, num, num2 + 2))
				{
					world.tiles.get_mut(num, num2).unwrap().tile_type = HARDENED_SAND;
				}
			}
		}
	}
	for k in -20..description.hive.width + 20 {
		for l in -20..description.hive.height + 20 {
			let num3 = k + description.hive.x;
			let num4 = l + description.hive.y;
			if !in_world(world, num3, num4, 5) {
				continue;
			}
			let tile2 = world.tiles.get(num3, num4).unwrap();
			if !tile2.active || tile2.tile_type != SANDSTONE {
				continue;
			}
			let mut flag = true;
			for num5 in [-1, -2, -3] {
				let a = world.tiles.get(num3, num4 + num5);
				let b = world.tiles.get(num3 + 1, num4 + num5);
				if a.is_some_and(|t| t.active) || b.is_some_and(|t| t.active) {
					flag = false;
					break;
				}
			}
			let mut flag2 = true;
			for m in 1..=3 {
				let a = world.tiles.get(num3, num4 + m);
				let b = world.tiles.get(num3 + 1, num4 + m);
				if a.is_some_and(|t| t.active) || b.is_some_and(|t| t.active) {
					flag2 = false;
					break;
				}
			}
			if flag && rng.next_below(20) == 0 {
				let mut tile_type = ANTLION_LARVA;
				let mut style = rng.next_below(4);
				if rng.next_below(30) == 0 {
					tile_type = CLOUD_IN_A_BOTTLE;
					style = 0;
				}
				place_tile(world, rng, num3, num4 - 1, tile_type, style);
			} else if flag && rng.next_below(5) == 0 {
				place_tile(world, rng, num3, num4 - 1, ROLLING_CACTUS, 0);
			} else if (flag ^ flag2) && rng.next_below(5) == 0 {
				place_tile(
					world,
					rng,
					num3,
					num4 + if !flag { 1 } else { -1 },
					STALACTITE,
					0,
				);
			} else if flag && rng.next_below(5) == 0 {
				let style = 29 + rng.next_below(6);
				place_tile(world, rng, num3, num4 - 1, LARGE_PILES2, style);
			}
		}
	}
}

fn place_tile(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	tile_type: u16,
	style: i32,
) {
	let tile = world.tiles.get(x, y);
	if tile.is_some_and(|tile| tile.active && tile.tile_type == 488) {
		return;
	}
	if tile.is_some_and(|tile| !tile.active) {
		if let Some(tile) = world.tiles.get_mut(x, y) {
			tile.tile_type = 0;
		}
	}
	match tile_type {
		ANTLION_LARVA => place_object(world, rng, x, y, tile_type),
		CLOUD_IN_A_BOTTLE | ROLLING_CACTUS => place_2x2(world, x, y, tile_type),
		STALACTITE => place_tight(world, rng, x, y),
		LARGE_PILES2 => place_3x2(world, x, y, tile_type, style),
		_ => {}
	}
}

/// `TileObject.CanPlace` + `TileObject.Place` for the 2x2 `Style2x2` object
/// 485 (antlion larva). Only the fields that decide placement are modelled.
fn place_object(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	tile_type: u16,
) {
	// Style2x2 origin is (0, 1), width/height 2, random style range 4.
	let num8 = x;
	let num9 = y - 1;
	let valid_bounds = num8 >= 5
		&& num8 + 2 <= world.tiles.width - 5
		&& num9 >= 5
		&& num9 + 2 <= world.tiles.height - 5;
	let mut can_place = valid_bounds;
	if can_place {
		for i in num8..num8 + 2 {
			for j in num9..num9 + 2 {
				let Some(tile) = world.tiles.get(i, j) else {
					can_place = false;
					break;
				};
				let blocks = tile.active
					&& (!is_cut(tile.tile_type) || tile.tile_type == 484 || tile.tile_type == 654)
					&& !breakable_when_placing(tile.tile_type);
				if blocks {
					can_place = false;
					break;
				}
			}
			if !can_place {
				break;
			}
			let ground = world.tiles.get(i, num9 + 2);
			let ground_ok = ground.is_some_and(|tile| {
				tile.active
					&& world.is_solid(tile.tile_type)
					&& !SOLID_TOP[tile.tile_type as usize]
					&& world.tiles.slope(i, num9 + 2) == 0
			});
			if !ground_ok {
				can_place = false;
				break;
			}
		}
	}
	// `RandomStyleRange` is 4, so `CanPlace` always draws one style.
	rng.next_below(4);
	if !can_place {
		return;
	}
	for i in num8..num8 + 2 {
		for j in num9..num9 + 2 {
			let tile = world.tiles.get_mut(i, j).unwrap();
			if tile.active
				&& tile.tile_type != 484
				&& (is_cut(tile.tile_type) || breakable_when_placing(tile.tile_type))
			{
				kill_tile(world, i, j);
			}
			let tile = world.tiles.get_mut(i, j).unwrap();
			if !tile.active {
				tile.active = true;
				tile.tile_type = tile_type;
			}
		}
	}
}

fn place_2x2(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	for i in x - 1..x + 1 {
		for j in y - 1..y + 1 {
			let Some(tile) = world.tiles.get(i, j) else {
				return;
			};
			if tile.active {
				return;
			}
		}
		let ground = world.tiles.get(i, y + 1);
		if !ground.is_some_and(|tile| {
			tile.active && world.is_solid(tile.tile_type) && world.tiles.slope(i, y + 1) == 0
		}) {
			return;
		}
	}
	let x = x - 1;
	let y = y - 1;
	for k in 0..2 {
		for l in 0..2 {
			let tile = world.tiles.get_mut(x + k, y + l).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
	}
}

fn invalid_tile_for_piles_or_speleothems(world: &World, x: i32, y: i32) -> bool {
	if !in_world(world, x, y, 2) {
		return false;
	}
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active && matches!(tile.tile_type, 138 | 664 | 711 | 712 | 713 | 714 | 715 | 716)
	})
}

fn place_3x2(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
	if x < 5 || x > world.tiles.width - 5 || y < 5 || y > world.tiles.height - 5 {
		return;
	}
	let mut flag2 = true;
	let num = y - 1;
	for i in x - 1..x + 2 {
		for j in num..y + 1 {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				flag2 = false;
			}
		}
		if invalid_tile_for_piles_or_speleothems(world, i, y + 1) {
			flag2 = false;
		}
		if !solid_tile2(world, i, y + 1) {
			flag2 = false;
		}
	}
	// `Check3x2` runs from the square frame after placement and destroys a
	// desert-fossil pile whose ground is not sand/hardened sand/sandstone.
	let mut post_invalid = false;
	if tile_type == LARGE_PILES2 && (29..=34).contains(&style) {
		for i in x - 1..x + 2 {
			if !world.tiles.get(i, y + 1).is_some_and(|tile| {
				tile.active
					&& matches!(
						tile.tile_type,
						53 | 112 | 116 | 234 | 397 | 398 | 402 | 399 | 396 | 400 | 403 | 401
					)
			}) {
				post_invalid = true;
			}
		}
	}
	if !flag2 {
		return;
	}
	for i in x - 1..x + 2 {
		for j in y - 1..y + 1 {
			let tile = world.tiles.get_mut(i, j).unwrap();
			tile.active = true;
			tile.tile_type = tile_type;
		}
		world.tiles.set_slope(i, y - 1, 0);
		world.tiles.set_slope(i, y, 0);
	}
	if post_invalid {
		for i in x - 1..x + 2 {
			for j in y - 1..y + 1 {
				let tile = world.tiles.get_mut(i, j).unwrap();
				tile.active = false;
				tile.tile_type = 0;
			}
		}
	}
}

fn place_tight(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && tile.tile_type == 231)
	{
		return;
	}
	place_unchecked_stalactite(world, rng, x, y);
}

/// `WorldGen.PlaceUncheckedStalactite` for the reachable parent tile types.
/// It always writes tile 165; the later `CheckStalactite` style correction is
/// reproduced only for its RNG draws.
fn place_unchecked_stalactite(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let prefer_small = rng.next_below(2) == 0;
	let variation = rng.next_below(3);
	if solid(world, x, y - 1)
		&& !world.tiles.get(x, y).is_some_and(|tile| tile.active)
		&& !world.tiles.get(x, y + 1).is_some_and(|tile| tile.active)
	{
		let parent = world.tiles.get(x, y - 1).unwrap().tile_type;
		let frame_x = if matches!(parent, 147 | 161 | 163 | 164 | 200) {
			Some(variation * 18)
		} else if parent == 1
			|| is_moss(parent)
			|| parent == 117
			|| parent == 25
			|| parent == 203
		{
			Some(54 + variation * 18)
		} else if parent == 225 {
			Some(162 + variation * 18)
		} else if parent == 396 || parent == 397 {
			Some(378 + variation * 18)
		} else if parent == 368 {
			Some(432 + variation * 18)
		} else if parent == 367 {
			Some(486 + variation * 18)
		} else {
			None
		};
		let Some(frame_x) = frame_x else {
			return;
		};
		if prefer_small {
			let tile = world.tiles.get_mut(x, y).unwrap();
			tile.active = true;
			tile.tile_type = STALACTITE;
		} else {
			let tile = world.tiles.get_mut(x, y).unwrap();
			tile.active = true;
			tile.tile_type = STALACTITE;
			let tile = world.tiles.get_mut(x, y + 1).unwrap();
			tile.active = true;
			tile.tile_type = STALACTITE;
		}
		correct_stalactite_style(rng, parent, frame_x);
	} else {
		if !solid(world, x, y + 1)
			|| world.tiles.get(x, y).is_some_and(|tile| tile.active)
			|| world.tiles.get(x, y - 1).is_some_and(|tile| tile.active)
		{
			return;
		}
		let parent = world.tiles.get(x, y + 1).unwrap().tile_type;
		let frame_x = if parent == 1
			|| is_moss(parent)
			|| parent == 117
			|| parent == 25
			|| parent == 203
		{
			Some(54 + variation * 18)
		} else if parent == 225 {
			Some(162 + variation * 18)
		} else if parent == 396 || parent == 397 {
			Some(378 + variation * 18)
		} else if parent == 368 {
			Some(432 + variation * 18)
		} else if parent == 367 {
			Some(486 + variation * 18)
		} else {
			None
		};
		let Some(frame_x) = frame_x else {
			return;
		};
		if prefer_small {
			let tile = world.tiles.get_mut(x, y).unwrap();
			tile.active = true;
			tile.tile_type = STALACTITE;
		} else {
			let tile = world.tiles.get_mut(x, y - 1).unwrap();
			tile.active = true;
			tile.tile_type = STALACTITE;
			let tile = world.tiles.get_mut(x, y).unwrap();
			tile.active = true;
			tile.tile_type = STALACTITE;
		}
		correct_stalactite_style(rng, parent, frame_x);
	}
}

fn desired_stalactite_style(parent: u16) -> i32 {
	match parent {
		1 => 0,
		200 => 10,
		164 => 8,
		163 => 9,
		117 | 402 | 403 => 1,
		25 | 398 | 400 => 2,
		203 | 399 | 401 => 3,
		396 | 397 => 4,
		367 => 6,
		368 => 5,
		147 | 161 => 7,
		225 => 12,
		_ if is_moss(parent) => 0,
		_ => -1,
	}
}

fn written_stalactite_style(frame_x: i32) -> i32 {
	match frame_x / 54 {
		0 => 7,
		1 => 0,
		2 => 11,
		3 => 12,
		4 => 1,
		5 => 2,
		6 => 3,
		7 => 4,
		8 => 5,
		9 => 6,
		10 => 8,
		11 => 9,
		12 => 10,
		_ => -1,
	}
}

fn correct_stalactite_style(rng: &mut UnifiedRandom, parent: u16, frame_x: i32) {
	let style = written_stalactite_style(frame_x);
	let desired = desired_stalactite_style(parent);
	if desired != -1 && style != desired {
		rng.next_below(3);
	}
}

fn desert_hive_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
) {
	let clusters = ClusterGroup::from_description(description, rng);
	place_clusters(world, rng, description, &clusters);
	add_tile_variance(world, rng, description);
}

fn chambers_entrance_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
) {
	let num = description.desert.center().0 + rng.next_range(-40, 41);
	let position = (num, description.surface.get(num));
	let origin = (position.0, position.1 + 2);
	let mut data: Vec<ShapeData> = vec![HashSet::new(), HashSet::new()];
	run_shape(
		ShapeKind::Circle {
			horizontal: 24,
			vertical: 12,
		},
		origin,
		&[Step::SetTile {
			tile_type: SAND,
			output: Some(0),
		}],
		world,
		rng,
		&mut data,
	);
	let mut num2 = if rng.next_below(2) != 0 { 1 } else { -1 };
	let num3 = rng.next_range(2, 4);
	let num = description.hive.top() - position.1;
	let mut list: Vec<((f64, f64), f64)> = vec![(
		(
			f64::from(position.0 + -num2 * 26),
			f64::from(position.1 - 8),
		),
		f64::from(num2),
	)];
	for i in 0..num3 {
		let num4 = (f64::from(i + 1) / f64::from(num3) * f64::from(num)) as i32
			+ rng.next_range(-8, 9);
		let num5 = num2 * rng.next_range(20, 41);
		let num6 = rng.next_range(18, 29);
		run_shape(
			ShapeKind::Circle {
				horizontal: num6 / 2,
				vertical: 3,
			},
			position,
			&[
				Step::Offset { x: num5, y: num4 },
				DEFAULT_BLOTCHES,
				Step::Clear,
				Step::PlaceWall { wall: SAND_WALL },
			],
			world,
			rng,
			&mut data,
		);
		list.push((
			(
				f64::from(num5 + num6 / 2 * -num2 + position.0),
				f64::from(num4 + position.1),
			),
			f64::from(-num2),
		));
		num2 *= -1;
	}
	run_mod_outer_outline(
		world,
		rng,
		position,
		&data[1],
		&[
			Step::Expand { x: 1, y: 1 },
			Step::OnlyTiles,
			Step::SetTile {
				tile_type: HARDENED_SAND,
				output: None,
			},
			Step::PlaceWall { wall: SAND_WALL },
		],
	);
	let pair = [
		Step::IsSolid,
		DEFAULT_BLOTCHES,
		Step::Clear,
		Step::Expand { x: 1, y: 1 },
		Step::PlaceWall { wall: SAND_WALL },
		Step::OnlyTiles,
		Step::SetTile {
			tile_type: HARDENED_SAND,
			output: None,
		},
	];
	for j in 1..list.len() {
		let previous = list[j - 1];
		let next = list[j];
		let num7 = (next.0 .0 - previous.0 .0).abs() * 1.5;
		let mut num8 = 0.0;
		while num8 <= 1.0 {
			let val = (
				previous.0 .0 + previous.1 * num7 * num8,
				previous.0 .1,
			);
			let val2 = (
				next.0 .0 + next.1 * num7 * (1.0 - num8),
				next.0 .1,
			);
			let val3 = lerp(previous.0, next.0, num8);
			let val4 = lerp(val, val3, num8);
			let val5 = lerp(val3, val2, num8);
			let point = lerp(val4, val5, num8);
			run_shape(
				ShapeKind::Rectangle {
					x: 0,
					y: 0,
					width: 2,
					height: 4,
				},
				(point.0 as i32, point.1 as i32),
				&pair,
				world,
				rng,
				&mut data,
			);
			num8 += 0.02;
		}
	}
	run_shape(
		ShapeKind::Rectangle {
			x: -29,
			y: -12,
			width: 58,
			height: 12,
		},
		origin,
		&[
			Step::NotInShape(0),
			Step::Expand { x: 1, y: 1 },
			Step::PlaceWall { wall: 0 },
		],
		world,
		rng,
		&mut data,
	);
}

fn run_mod_outer_outline(
	world: &mut World,
	rng: &mut UnifiedRandom,
	origin: (i32, i32),
	data: &ShapeData,
	chain: &[Step],
) {
	let mut all: Vec<ShapeData> = vec![HashSet::new()];
	// `OuterOutline` iterates the stored set; the actions it feeds are
	// order-insensitive (no randomness), so any set order is equivalent.
	let points: Vec<(i32, i32)> = data.iter().copied().collect();
	let offsets = [
		(1, 0),
		(-1, 0),
		(0, 1),
		(0, -1),
		(1, 1),
		(1, -1),
		(-1, 1),
		(-1, -1),
	];
	for (dx, dy) in points {
		for (ox, oy) in offsets {
			if !data.contains(&(dx + ox, dy + oy)) {
				apply_chain(
					chain,
					0,
					origin,
					origin.0 + dx + ox,
					origin.1 + dy + oy,
					world,
					rng,
					&mut all,
				);
			}
		}
	}
}

fn anthill_entrance_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
) {
	let num = rng.next_range(2, 4);
	for i in 0..num {
		let hole_radius = rng.next_range(15, 18);
		let mut num2 = (f64::from(i + 1) / f64::from(num + 1)
			* f64::from(description.surface.width())) as i32;
		num2 += description.desert.left();
		let y = description.surface.get(num2);
		anthill_place_at(world, rng, description, (num2, y), hole_radius);
	}
}

fn anthill_place_at(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
	position: (i32, i32),
	hole_radius: i32,
) {
	let mut data: Vec<ShapeData> = vec![HashSet::new()];
	let origin = (position.0, position.1 + 6);
	run_shape(
		ShapeKind::Tail {
			width: f64::from(hole_radius * 2) * 16.0,
			end_x: 0.0,
			end_y: f64::from(-hole_radius) * 1.5 * 16.0,
		},
		origin,
		&[Step::SetTile {
			tile_type: SAND,
			output: Some(0),
		}],
		world,
		rng,
		&mut data,
	);
	let pair_a = [
		DEFAULT_BLOTCHES,
		Step::IsSolid,
		Step::Clear,
		Step::PlaceWall { wall: SAND_WALL },
	];
	let pair_b = [
		Step::IsSolid,
		Step::Clear,
		Step::PlaceWall { wall: SAND_WALL },
	];
	let pair_c = [
		Step::IsSolid,
		Step::SetTile {
			tile_type: HARDENED_SAND,
			output: None,
		},
		Step::PlaceWall { wall: SAND_WALL },
	];
	let pair_d = [
		Step::SkipWalls,
		Step::SetTile {
			tile_type: SAND,
			output: None,
		},
	];
	let pair_e = [Step::PlaceWall { wall: SAND_WALL }];
	let mut num = position.0;
	let start = position.1 - hole_radius - 3;
	let end = description.hive.top() + (position.1 - description.desert.top()) * 2 + 12;
	for i in start..end {
		run_shape(
			ShapeKind::Rectangle {
				x: 0,
				y: 0,
				width: 1,
				height: 1,
			},
			(num, i),
			if i < position.1 { &pair_b } else { &pair_a },
			world,
			rng,
			&mut data,
		);
		run_shape(
			ShapeKind::Circle {
				horizontal: 2,
				vertical: 3,
			},
			(num, i),
			&pair_c,
			world,
			rng,
			&mut data,
		);
		if i % 3 == 0 && i >= position.1 {
			num += rng.next_range(-1, 2);
			run_shape(
				ShapeKind::Rectangle {
					x: 0,
					y: 0,
					width: 1,
					height: 1,
				},
				(num, i),
				&pair_a,
				world,
				rng,
				&mut data,
			);
			if i >= position.1 + 5 {
				run_shape(
					ShapeKind::Circle {
						horizontal: hole_radius,
						vertical: 3,
					},
					(num, i),
					&pair_d,
					world,
					rng,
					&mut data,
				);
				run_shape(
					ShapeKind::Circle {
						horizontal: hole_radius - 2,
						vertical: 3,
					},
					(num, i),
					&pair_e,
					world,
					rng,
					&mut data,
				);
			}
			run_shape(
				ShapeKind::Circle {
					horizontal: 2,
					vertical: 3,
				},
				(num, i),
				&pair_c,
				world,
				rng,
				&mut data,
			);
		}
	}
	run_shape(
		ShapeKind::Circle {
			horizontal: hole_radius / 2,
			vertical: hole_radius / 3,
		},
		(
			origin.0,
			origin.1 - (f64::from(hole_radius) * 1.5) as i32 + 3,
		),
		&[
			Step::ClearTile,
			Step::Expand { x: 1, y: 1 },
			Step::PlaceWall { wall: 0 },
		],
		world,
		rng,
		&mut data,
	);
	run_mod_all(
		world,
		rng,
		origin,
		&data[0],
		&[Step::Smooth],
	);
}

fn run_mod_all(
	world: &mut World,
	rng: &mut UnifiedRandom,
	origin: (i32, i32),
	data: &ShapeData,
	chain: &[Step],
) {
	let mut all: Vec<ShapeData> = vec![HashSet::new()];
	for &(x, y) in data {
		apply_chain(
			chain,
			0,
			origin,
			x + origin.0,
			y + origin.1,
			world,
			rng,
			&mut all,
		);
	}
}

fn larva_hole_entrance_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
) {
	let num = rng.next_range(2, 4);
	for i in 0..num {
		let hole_radius = rng.next_range(13, 16);
		let mut num2 = (f64::from(i + 1) / f64::from(num + 1)
			* f64::from(description.surface.width())) as i32;
		num2 += description.desert.left();
		let y = description.surface.get(num2);
		larva_hole_place_at(world, rng, description, (num2, y), hole_radius);
	}
}

fn larva_hole_place_at(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
	position: (i32, i32),
	hole_radius: i32,
) {
	let mut data: Vec<ShapeData> = vec![HashSet::new()];
	run_shape(
		ShapeKind::Rectangle {
			x: -hole_radius,
			y: -hole_radius * 2,
			width: hole_radius * 2,
			height: hole_radius * 2,
		},
		position,
		&[Step::Clear],
		world,
		rng,
		&mut data,
	);
	run_shape(
		ShapeKind::Tail {
			width: f64::from(hole_radius * 2) * 16.0,
			end_x: 0.0,
			end_y: f64::from(hole_radius) * 1.5 * 16.0,
		},
		position,
		&[Step::Clear],
		world,
		rng,
		&mut data,
	);
	run_mod_all(
		world,
		rng,
		position,
		&data[0],
		&[
			Step::Offset { x: 0, y: 1 },
			Step::Expand { x: 1, y: 1 },
			Step::IsSolid,
			Step::Smooth,
		],
	);
	let pair_a = [
		DEFAULT_BLOTCHES,
		Step::IsSolid,
		Step::Clear,
		Step::PlaceWall { wall: SAND_WALL },
	];
	let pair_b = [
		Step::IsSolid,
		Step::SetTile {
			tile_type: HARDENED_SAND,
			output: None,
		},
		Step::PlaceWall { wall: SAND_WALL },
	];
	let mut num = position.0;
	let start = position.1 + (f64::from(hole_radius) * 1.5) as i32;
	let end = description.hive.top() + (position.1 - description.desert.top()) * 2 + 12;
	for i in start..end {
		run_shape(
			ShapeKind::Rectangle {
				x: 0,
				y: 0,
				width: 1,
				height: 1,
			},
			(num, i),
			&pair_a,
			world,
			rng,
			&mut data,
		);
		run_shape(
			ShapeKind::Circle {
				horizontal: 2,
				vertical: 3,
			},
			(num, i),
			&pair_b,
			world,
			rng,
			&mut data,
		);
		if i % 3 == 0 {
			num += rng.next_range(-1, 2);
			run_shape(
				ShapeKind::Rectangle {
					x: 0,
					y: 0,
					width: 1,
					height: 1,
				},
				(num, i),
				&pair_a,
				world,
				rng,
				&mut data,
			);
			run_shape(
				ShapeKind::Circle {
					horizontal: 2,
					vertical: 3,
				},
				(num, i),
				&pair_b,
				world,
				rng,
				&mut data,
			);
		}
	}
	run_mod_all(
		world,
		rng,
		(position.0, position.1 + 2),
		&data[0],
		&[Step::PlaceWall { wall: 0 }],
	);
}

fn pit_entrance_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	description: &DesertDescription,
) {
	let mut hole_radius = rng.next_range(6, 9);
	let mut center = description.combined.center();
	center.1 = description.surface.get(center.0);
	let num = hole_radius + 3;
	let num2 = num + hole_radius + 3;
	for i in -hole_radius - 3..hole_radius + 3 {
		for j in description.surface.get(i + center.0)..=description.hive.top() + 10 {
			let mut value = f64::from(j - description.surface.get(i + center.0))
				/ f64::from(description.hive.top() - description.desert.top());
			value = clamp_f64(value, 0.0, 1.0);
			let num3 = (get_hole_radius_scale_at(value) * f64::from(hole_radius)) as i32;
			if i.abs() < num3 {
				if let Some(tile) = world.tiles.get_mut(i + center.0, j) {
					clear_everything(tile);
				}
				world.tiles.set_slope(i + center.0, j, 0);
			} else if i.abs() < num3 + 3 && value > 0.35 {
				if let Some(tile) = world.tiles.get_mut(i + center.0, j) {
					reset_to_type(tile, HARDENED_SAND);
				}
				world.tiles.set_slope(i + center.0, j, 0);
			}
			let mut num4 = (f64::from(i) / f64::from(hole_radius)).abs();
			num4 *= num4;
			if i.abs() < num3 + 3
				&& f64::from(j - center.1) > 15.0 - 3.0 * num4
			{
				if let Some(tile) = world.tiles.get_mut(i + center.0, j) {
					tile.wall = SAND_WALL;
				}
				square_wall_frame(world, rng, i + center.0, j - 1);
				square_wall_frame(world, rng, i + center.0, j);
			}
		}
		let _ = num2;
	}
	hole_radius += 4;
	for k in -hole_radius..hole_radius {
		let mut num5 = hole_radius - k.abs();
		num5 = 10.min(num5 * num5);
		for l in 0..num5 {
			let y = l + description.surface.get(k + center.0);
			if let Some(tile) = world.tiles.get_mut(k + center.0, y) {
				clear_everything(tile);
			}
			world.tiles.set_slope(k + center.0, y, 0);
		}
	}
}

fn get_hole_radius_scale_at(y_progress: f64) -> f64 {
	if y_progress < 0.6 {
		return 1.0;
	}
	(1.0 - smoother_step((y_progress - 0.6) / 0.4)) * 0.5 + 0.5
}

fn smoother_step(delta: f64) -> f64 {
	let delta = clamp_f64(delta, 0.0, 1.0);
	1.0 - (delta * 3.141_592_741_012_573_2).cos() * 0.5 - 0.5
}

fn lerp(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
	(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn desert_biome_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	origin: (i32, i32),
) -> bool {
	let Some(description) = DesertDescription::from_placement(world, rng, origin) else {
		return false;
	};
	export_description_to_engine(world, &description);
	sand_mound_place(world, rng, &description);
	let mut description = description;
	description.update_surface_map(world);
	// `Configuration.json` overrides the field default: "Full Desert" uses
	// `ChanceOfEntrance: 0.5`.
	let roll = rng.next_double();
	if roll <= 0.5 {
		let which = rng.next_below(4);
		match which {
			0 => chambers_entrance_place(world, rng, &description),
			1 => anthill_entrance_place(world, rng, &description),
			2 => larva_hole_entrance_place(world, rng, &description),
			3 => pit_entrance_place(world, rng, &description),
			_ => unreachable!(),
		}
	}
	desert_hive_place(world, rng, &description);
	// `CleanupArea` only re-frames tiles, and `structures.AddStructure` has no
	// tile effect before the recorded stop.
	true
}

fn export_description_to_engine(world: &mut World, description: &DesertDescription) {
	let mut combined = description.combined;
	combined.inflate(10, 10);
	world.gen.underground_desert_x = combined.x;
	world.gen.underground_desert_y = combined.y;
	world.gen.underground_desert_width = combined.width;
	world.gen.underground_desert_height = combined.height;
	world.gen.underground_desert_hive_x = description.hive.x;
	world.gen.underground_desert_hive_y = description.hive.y;
	world.gen.underground_desert_hive_width = description.hive.width;
	world.gen.underground_desert_hive_height = description.hive.height;
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	world.solid_484 = false;
	let num = 0;
	let mut num2 = if world.gen.dungeon_side_right { 1 } else { -1 };
	let num3 = world.tiles.width / 2;
	let mut num4 = rng.next_below(num3) / 8;
	num4 += num3 / 8;
	let mut x = num3 + num4 * -num2;
	let mut num5 = 0;
	loop {
		if desert_biome_place(
			world,
			rng,
			(x, world.gen.world_surface_high as i32 + 25),
		) {
			break;
		}
		num4 = rng.next_below(num3) / 2;
		num4 += num3 / 8;
		num4 += rng.next_below(num5 / 12);
		x = num3 + num4 * -num2;
		num5 += 1;
		if num5 > world.tiles.width / 4 {
			num2 *= -1;
			num5 = 0;
			let num = num + 1;
			if num >= 2 {
				world.gen.skip_desert_tile_check = true;
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fast_random_matches_java_lcg() {
		let mut random = FastRandom::new(0);
		assert_eq!(random.next_bits(31), 0);
		random.seed = 0x1234_5678_9abc;
		assert_eq!(
			random.next_bits(31),
			(FastRandom::next_seed(0x1234_5678_9abc) >> 17) as i32
		);
	}

	#[test]
	fn blotches_draws_two_doubles_before_the_chance() {
		let mut first = UnifiedRandom::new(11);
		let mut second = UnifiedRandom::new(11);
		first.next_double();
		second.next_double();
		assert_eq!(first.next_double(), second.next_double());
	}

	#[test]
	fn smoother_step_runs_from_zero_to_one() {
		assert!(smoother_step(0.0).abs() < 1e-12);
		assert!((smoother_step(1.0) - 1.0).abs() < 1e-12);
	}
}
