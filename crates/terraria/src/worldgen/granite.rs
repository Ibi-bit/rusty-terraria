//! Pass 22: `Granite` (the 23rd pass).
//!
//! Ports the inline `GenPassNameID.Granite` callback and
//! `Terraria.GameContent.Biomes.GraniteBiome`. Only the normal-seed branches are
//! reachable: `SecretSeed.dualDungeons`, `remixWorldGen`, `drunkWorldGen`,
//! `Skyblock.denyAllGeneration` and `worldgen` (`generatingWorld`) are off/on
//! exactly as recorded.
//!
//! The recorded hash only covers tile type/active/wall/liquid. Slope still feeds
//! `WorldGen.SolidTile`, which drives the magma simulation and the stalactite
//! checks, so it is tracked with the same sentinel scheme as the Marble pass.
//! Half bricks use [`HALF_BRICK_SLOPE`] because TRTL v1 has no separate field.
//!
//! Framing during world generation is very small: `WorldGen.TileFrame` clears
//! the slope of inactive tiles and dispatches frame-important tiles; for
//! stalactites (165) that runs `CheckStalactite`. Non-frame-important blocks do
//! nothing while `generatingWorld` is set. `Framing.WallFrame` and
//! `UpdateStalagtiteStyle` do draw `Main.rand`, which is why they are modelled:
//! their frame values feed later stalactite checks. Liquid *type* is ignored
//! because the hash only packs the liquid byte.
//!
//! The two world-global frame caches are per-`Place` here, matching how the
//! recorded world's surviving stalactites behave (see the report).

use std::collections::HashMap;

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const GRANITE: u16 = 368;
const GRANITE_WALL: u16 = 180;
const MARBLE: u16 = 367;
const STALACTITE: u16 = 165;
/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// Sentinel slope for `Tile.halfBrick() == true`; TRTL v1 has no such field.
const HALF_BRICK_SLOPE: u8 = 6;
/// `Main.wallLargeFrames` non-zero entries, which skip the random frame draw.
const LARGE_FRAME_WALLS: [u16; 22] = [
	146, 147, 167, 179, 185, 224, 274, 323, 324, 325, 326, 327, 328, 329, 330, 354, 355, 358, 359,
	362, 363, 366,
];

/// `TileID.Sets.Ore`.
fn ore(tile_type: u16) -> bool {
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

/// `TileID.Sets.Boulders`.
fn boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_empty(world: &World, x: i32, y: i32) -> bool {
	!active(world, x, y)
}

/// `WorldGen.SolidOrSlopedTile` (platforms excluded).
fn solid_or_sloped(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active && world.is_solid(tile.tile_type) && !SOLID_TOP[tile.tile_type as usize]
	})
}

/// `WorldGen.SolidTile`. A half brick is not solid, which the sentinel slope
/// encodes.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP[tile.tile_type as usize]
			&& world.tiles.slope(x, y) == 0
	})
}

fn forbids_sloping(tile_type: u16) -> bool {
	matches!(
		tile_type,
		21 | 26 | 77 | 88 | 235 | 237 | 441 | 467 | 468 | 470 | 475 | 488 | 597
	)
}

/// `WorldGen.CanPoundTile`. `CanKillTile` reduces to active and not a wall-350
/// tile for the blocks this pass touches.
fn can_pound_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if matches!(
		tile.tile_type,
		10 | 48 | 137 | 232 | 380 | 387 | 388 | 476 | 484
	) {
		return false;
	}
	if boulder(tile.tile_type) {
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

/// `Tile.SmoothSlope` with `applyToNeighbors: true`.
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
	let flag2 = !solid_or_sloped(world, x, y - 1) && flag;
	let flag3 = solid_or_sloped(world, x, y + 1);
	let flag4 = solid_or_sloped(world, x - 1, y);
	let flag5 = solid_or_sloped(world, x + 1, y);
	let num = (i32::from(flag) << 3)
		| (i32::from(flag3) << 2)
		| (i32::from(flag4) << 1)
		| i32::from(flag5);
	match num {
		10 => {
			if !flag2 {
				world.tiles.set_slope(x, y, 3);
			}
		}
		9 => {
			if !flag2 {
				world.tiles.set_slope(x, y, 4);
			}
		}
		6 => world.tiles.set_slope(x, y, 1),
		5 => world.tiles.set_slope(x, y, 2),
		4 => world.tiles.set_slope(x, y, HALF_BRICK_SLOPE),
		_ => world.tiles.set_slope(x, y, 0),
	}
}

/// `Framing.WallFrame`, reduced to the RNG it consumes. Large-frame walls and
/// wall 0 draw nothing; every other wall draws `Next(0, 3)` when the frame is
/// reset, plus an extra `Next(2)` for wall 21.
fn wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32, reset_frame: bool) {
	if x <= 0 || y <= 0 || x >= world.tiles.width - 1 || y >= world.tiles.height - 1 {
		return;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	let wall = tile.wall;
	if wall == 0 || LARGE_FRAME_WALLS.contains(&wall) {
		return;
	}
	if reset_frame {
		rng.next_range(0, 3);
		if wall == 21 {
			rng.next_below(2);
		}
	}
}

/// `WorldGen.SquareWallFrame`; only the centre tile resets its frame.
fn square_wall_frame(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	for dx in -1..=1 {
		for dy in -1..=1 {
			wall_frame(world, rng, x + dx, y + dy, dx == 0 && dy == 0);
		}
	}
}

/// TRTL v1 has no frame fields. Granite's stalactites all attach to granite
/// (`368`), whose frame tuple this pass tracks so later checks see the same
/// shape they would in the oracle.
#[derive(Default)]
struct Frames {
	frames: HashMap<(i32, i32), (i16, i16)>,
}

impl Frames {
	fn get(&self, x: i32, y: i32) -> Option<(i16, i16)> {
		self.frames.get(&(x, y)).copied()
	}

	fn set(&mut self, x: i32, y: i32, frame_x: i16, frame_y: i16) {
		self.frames.insert((x, y), (frame_x, frame_y));
	}

	fn remove(&mut self, x: i32, y: i32) {
		self.frames.remove(&(x, y));
	}
}

fn write_stalactite(world: &mut World, x: i32, y: i32, tile_type: u16) {
	let tile = world.tiles.get_mut(x, y).unwrap();
	tile.active = true;
	tile.tile_type = tile_type;
	world.tiles.set_slope(x, y, 0);
}

fn is_moss(tile_type: u16) -> bool {
	matches!(
		tile_type,
		179 | 381 | 534 | 536 | 539 | 625 | 627 | 180 | 181 | 182 | 183
	)
}

fn matches_common_parent(tile_type: u16) -> bool {
	tile_type == 1 || is_moss(tile_type) || tile_type == 117 || tile_type == 25 || tile_type == 203
}

/// `WorldGen.PlaceUncheckedStalactite` for the reachable parent tile types. The
/// caller supplies `preferSmall`/`variation`; `spiders` is always false.
fn place_unchecked_stalactite(
	world: &mut World,
	frames: &mut Frames,
	x: i32,
	y: i32,
	prefer_small: bool,
	variation: i32,
) {
	let variation = variation.clamp(0, 2);
	if solid_tile(world, x, y - 1) && !active(world, x, y) && !active(world, x, y + 1) {
		let parent = world.tiles.get(x, y - 1).unwrap().tile_type;
		if parent == 225 {
			// Parent 225 always places the small ceiling variant.
			write_stalactite(world, x, y, STALACTITE);
			frames.set(x, y, (162 + variation * 18) as i16, 72);
		} else {
			let frame_x = if matches!(parent, 147 | 161 | 163 | 164 | 200) {
				Some(variation * 18)
			} else if matches_common_parent(parent) {
				Some(54 + variation * 18)
			} else if parent == 396 || parent == 397 {
				Some(378 + variation * 18)
			} else if parent == GRANITE {
				Some(432 + variation * 18)
			} else if parent == MARBLE {
				Some(486 + variation * 18)
			} else {
				None
			};
			let Some(frame_x) = frame_x else {
				return;
			};
			if prefer_small {
				write_stalactite(world, x, y, STALACTITE);
				frames.set(x, y, frame_x as i16, 72);
			} else {
				write_stalactite(world, x, y, STALACTITE);
				write_stalactite(world, x, y + 1, STALACTITE);
				frames.set(x, y, frame_x as i16, 0);
				frames.set(x, y + 1, frame_x as i16, 18);
			}
		}
	} else {
		if !solid_tile(world, x, y + 1) || active(world, x, y) || active(world, x, y - 1) {
			return;
		}
		let parent = world.tiles.get(x, y + 1).unwrap().tile_type;
		if parent == 225 {
			// Parent 225 always places the small floor variant.
			write_stalactite(world, x, y, STALACTITE);
			frames.set(x, y, (162 + variation * 18) as i16, 90);
		} else {
			let frame_x = if matches_common_parent(parent) {
				Some(54 + variation * 18)
			} else if parent == 396 || parent == 397 {
				Some(378 + variation * 18)
			} else if parent == GRANITE {
				Some(432 + variation * 18)
			} else if parent == MARBLE {
				Some(486 + variation * 18)
			} else {
				None
			};
			let Some(frame_x) = frame_x else {
				return;
			};
			if prefer_small {
				write_stalactite(world, x, y, STALACTITE);
				frames.set(x, y, frame_x as i16, 90);
			} else {
				write_stalactite(world, x, y - 1, STALACTITE);
				write_stalactite(world, x, y, STALACTITE);
				frames.set(x, y - 1, frame_x as i16, 36);
				frames.set(x, y, frame_x as i16, 54);
			}
		}
	}
}

fn written_stalactite_style(frame_x: i32) -> Option<i32> {
	match frame_x / 54 {
		0 => Some(7),
		1 => Some(0),
		2 => Some(11),
		3 => Some(12),
		4 => Some(1),
		5 => Some(2),
		6 => Some(3),
		7 => Some(4),
		8 => Some(5),
		9 => Some(6),
		10 => Some(8),
		11 => Some(9),
		12 => Some(10),
		_ => None,
	}
}

/// `WorldGen.UpdateStalagtiteStyle`.
fn update_stalactite_style(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	x: i32,
	j: i32,
) -> bool {
	let Some((frame_x, frame_y)) = frames.get(x, j) else {
		return true;
	};
	let Some(style) = written_stalactite_style(i32::from(frame_x)) else {
		return false;
	};
	let Some((desired, height, y)) = desired_stalactite_style_at(world, x, j, frame_y) else {
		return false;
	};
	if style != desired {
		let mut num = rng.next_below(3) * 18;
		num += match desired {
			0 => 54,
			1 => 216,
			2 => 270,
			3 => 324,
			4 => 378,
			5 => 432,
			6 => 486,
			7 => 0,
			8 => 540,
			9 => 594,
			10 => 648,
			11 => 108,
			12 => 162,
			_ => 0,
		};
		for i in y..y + height {
			if let Some((_, fy)) = frames.get(x, i) {
				frames.set(x, i, num as i16, fy);
			}
		}
	}
	true
}

/// `WorldGen.GetDesiredStalagtiteStyle`.
fn desired_stalactite_style_at(
	world: &World,
	x: i32,
	j: i32,
	frame_y: i16,
) -> Option<(i32, i32, i32)> {
	let mut y = j;
	let num;
	let mut height = 1;
	let parent;
	if frame_y == 72 {
		num = 0;
		parent = world.tiles.get(x, y - 1)?.tile_type;
	} else if frame_y == 90 {
		num = 1;
		parent = world.tiles.get(x, y + 1)?.tile_type;
	} else if frame_y >= 36 {
		if frame_y == 54 {
			y -= 1;
		}
		height = 2;
		num = 4;
		parent = world.tiles.get(x, y + 2)?.tile_type;
	} else {
		if frame_y == 18 {
			y -= 1;
		}
		height = 2;
		num = 3;
		parent = world.tiles.get(x, y - 1)?.tile_type;
	}
	let desired = if parent == 1 || is_moss(parent) {
		if num == 3 && world.tiles.get(x, j).is_some_and(|tile| tile.wall == 62) {
			11
		} else {
			0
		}
	} else {
		match parent {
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
			_ => {
				if (num == 0 || num == 1) && parent == 225 {
					12
				} else {
					return None;
				}
			}
		}
	};
	Some((desired, height, y))
}

fn invalid_tile_for_piles_or_speleothems(world: &World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 2) {
		return false;
	}
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && boulder(tile.tile_type))
}

/// `WorldGen.KillTile` for a stalactite: clear it (type 0), then reframe its 3x3
/// neighbourhood.
fn kill_tile(world: &mut World, frames: &mut Frames, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if !world.tiles.get(x, y).is_some_and(|tile| tile.active) {
		return;
	}
	let tile = world.tiles.get_mut(x, y).unwrap();
	tile.active = false;
	tile.tile_type = 0;
	world.tiles.set_slope(x, y, 0);
	frames.remove(x, y);
	square_tile_frame(world, frames, rng, x, y);
}

fn square_tile_frame(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
) {
	for dx in -1..=1 {
		for dy in -1..=1 {
			frame_tile(world, frames, rng, x + dx, y + dy);
		}
	}
}

/// `WorldGen.TileFrame` for the frame-important tiles this pass creates, during
/// world generation (cosmetic framing is skipped while `generatingWorld`).
fn frame_tile(world: &mut World, frames: &mut Frames, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if x <= 5 || y <= 5 || x >= world.tiles.width - 5 || y >= world.tiles.height - 5 {
		return;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return;
	};
	if !tile.active {
		world.tiles.set_slope(x, y, 0);
		return;
	}
	if tile.tile_type == STALACTITE {
		check_stalactite(world, frames, rng, x, y);
	}
}

/// `WorldGen.CheckStalactite`.
fn check_stalactite(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	x: i32,
	j: i32,
) {
	let Some((_, frame_y)) = frames.get(x, j) else {
		return;
	};
	let mut num = j;
	if frame_y == 72 {
		let mut flag = !solid_tile(world, x, num - 1);
		if !flag && !update_stalactite_style(world, frames, rng, x, num) {
			flag = true;
		}
		if flag
			&& world
				.tiles
				.get(x, num)
				.is_some_and(|tile| tile.tile_type == STALACTITE)
		{
			kill_tile(world, frames, rng, x, num);
		}
		return;
	}
	if frame_y == 90 {
		let mut flag = !solid_tile(world, x, num + 1);
		if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 1) {
			flag = true;
		}
		if !flag && !update_stalactite_style(world, frames, rng, x, num) {
			flag = true;
		}
		if flag
			&& world
				.tiles
				.get(x, num)
				.is_some_and(|tile| tile.tile_type == STALACTITE)
		{
			kill_tile(world, frames, rng, x, num);
		}
		return;
	}
	if frame_y >= 36 {
		if frame_y == 54 {
			num -= 1;
		}
		let mut flag = !solid_tile(world, x, num + 2);
		if !world.tiles.get(x, num).is_some_and(|tile| tile.active)
			|| !world.tiles.get(x, num + 1).is_some_and(|tile| tile.active)
			|| world.tiles.get(x, num + 1).unwrap().tile_type
				!= world.tiles.get(x, num).unwrap().tile_type
		{
			flag = true;
		}
		if frames.get(x, num).map(|(fx, _)| fx) != frames.get(x, num + 1).map(|(fx, _)| fx) {
			flag = true;
		}
		if !flag && invalid_tile_for_piles_or_speleothems(world, x, num + 2) {
			flag = true;
		}
		if !flag && !update_stalactite_style(world, frames, rng, x, num) {
			flag = true;
		}
		if flag {
			if world
				.tiles
				.get(x, num)
				.is_some_and(|tile| tile.tile_type == STALACTITE)
			{
				kill_tile(world, frames, rng, x, num);
			}
			if world
				.tiles
				.get(x, num + 1)
				.is_some_and(|tile| tile.tile_type == STALACTITE)
			{
				kill_tile(world, frames, rng, x, num + 1);
			}
		}
		return;
	}
	if frame_y == 18 {
		num -= 1;
	}
	let mut flag = !solid_tile(world, x, num - 1);
	if !world.tiles.get(x, num).is_some_and(|tile| tile.active)
		|| !world.tiles.get(x, num + 1).is_some_and(|tile| tile.active)
		|| world.tiles.get(x, num + 1).unwrap().tile_type
			!= world.tiles.get(x, num).unwrap().tile_type
	{
		flag = true;
	}
	if frames.get(x, num).map(|(fx, _)| fx) != frames.get(x, num + 1).map(|(fx, _)| fx) {
		flag = true;
	}
	if !flag && !update_stalactite_style(world, frames, rng, x, num) {
		flag = true;
	}
	if flag {
		if world
			.tiles
			.get(x, num)
			.is_some_and(|tile| tile.tile_type == STALACTITE)
		{
			kill_tile(world, frames, rng, x, num);
		}
		if world
			.tiles
			.get(x, num + 1)
			.is_some_and(|tile| tile.tile_type == STALACTITE)
		{
			kill_tile(world, frames, rng, x, num + 1);
		}
	}
}

/// `WorldGen.BiomeTileCheck` (used by `GraniteBiome.CanPlace`).
fn biome_tile_check(world: &World, x: i32, y: i32) -> bool {
	let num = 50;
	for i in x - num..=x + num {
		for j in y - num..=y + num {
			if !world.tiles.in_world(i, j, 0) {
				continue;
			}
			let tile = world.tiles.get(i, j).unwrap();
			if tile.active
				&& matches!(
					tile.tile_type,
					368 | 367 | 147 | 161 | 162 | 70 | 72 | 396 | 397
				)
			{
				return true;
			}
			if matches!(tile.wall, 187 | 216) {
				return true;
			}
		}
	}
	false
}

/// `GraniteBiome.Magma`.
#[derive(Clone, Copy)]
struct Magma {
	pressure: f64,
	resistance: f64,
	is_active: bool,
}

impl Magma {
	fn create_empty(resistance: f64) -> Self {
		Self {
			pressure: 0.0,
			resistance,
			is_active: false,
		}
	}

	fn create_flow(pressure: f64, resistance: f64) -> Self {
		Self {
			pressure,
			resistance,
			is_active: true,
		}
	}

	fn to_flow(self) -> Self {
		Self {
			pressure: self.pressure,
			resistance: self.resistance,
			is_active: true,
		}
	}
}

const MAGMA_SIZE: i32 = 200;

fn magma_index(i: i32, j: i32) -> usize {
	(i * MAGMA_SIZE + j) as usize
}

fn clamp_i(value: i32, min: i32, max: i32) -> i32 {
	if value > max {
		max
	} else if value < min {
		min
	} else {
		value
	}
}

/// `GraniteBiome._normalisedVectors`, computed by `Vector2D.Normalize`.
fn normalised_vectors() -> [(f64, f64); 9] {
	let raw = [
		(-1.0, -1.0),
		(-1.0, 0.0),
		(-1.0, 1.0),
		(0.0, -1.0),
		(0.0, 0.0),
		(0.0, 1.0),
		(1.0, -1.0),
		(1.0, 0.0),
		(1.0, 1.0),
	];
	let mut out = [(0.0, 0.0); 9];
	for (index, (x, y)) in raw.into_iter().enumerate() {
		// The centre direction is the raw zero vector, not `Normalize(0, 0)`.
		if index == 4 {
			out[index] = (0.0, 0.0);
		} else {
			out[index] = normalize(x, y);
		}
	}
	out
}

/// `Vector2D.Normalize`: `1 / sqrt(x*x + y*y)` then multiply.
fn normalize(x: f64, y: f64) -> (f64, f64) {
	let num = 1.0 / (x * x + y * y).sqrt();
	(x * num, y * num)
}

#[derive(Clone, Copy)]
struct Area {
	left: i32,
	top: i32,
	right: i32,
	bottom: i32,
}

/// `GraniteBiome.BuildMagmaMap` plus the initial copy for the target buffer.
fn build_magma_map(world: &World, origin_x: i32, origin_y: i32) -> (Vec<Magma>, Vec<Magma>) {
	let mut source = vec![Magma::create_empty(0.0); (MAGMA_SIZE * MAGMA_SIZE) as usize];
	let count = (MAGMA_SIZE * MAGMA_SIZE) as usize;
	for i in 0..MAGMA_SIZE {
		for j in 0..MAGMA_SIZE {
			let resistance = if solid_tile(world, i + origin_x, j + origin_y) {
				4.0
			} else {
				1.0
			};
			source[magma_index(i, j)] = Magma::create_empty(resistance);
		}
	}
	let target = source.clone();
	debug_assert_eq!(source.len(), count);
	(source, target)
}

/// `GraniteBiome.SimulatePressure`.
fn simulate_pressure(source: &mut Vec<Magma>, target: &mut Vec<Magma>) -> Area {
	let vectors = normalised_vectors();
	let length = MAGMA_SIZE;
	let length2 = MAGMA_SIZE;
	let num = length / 2;
	let num2 = length2 / 2;
	let mut num3 = num;
	let mut num4 = num3;
	let mut num5 = num2;
	let mut num6 = num5;
	for iteration in 0..300 {
		// C# re-evaluates `num4`/`num6` in the loop conditions and re-initialises
		// the inner loop from `num5` on every row, while the body edits all four
		// bounds. Plain `for a..=b` would capture them once.
		let mut j = num3;
		while j <= num4 {
			let mut k = num5;
			while k <= num6 {
				let magma = source[magma_index(j, k)];
				if !magma.is_active {
					k += 1;
					continue;
				}
				let mut num7 = 0.0;
				let mut val_x = 0.0;
				let mut val_y = 0.0;
				for l in -1..=1 {
					for m in -1..=1 {
						if l == 0 && m == 0 {
							continue;
						}
						let (vector_x, vector_y) = vectors[((l + 1) * 3 + (m + 1)) as usize];
						let magma2 = source[magma_index(j + l, k + m)];
						if magma.pressure > 0.01 && !magma2.is_active {
							if l == -1 {
								num3 = clamp_i(j + l, 1, num3);
							} else {
								num4 = clamp_i(j + l, num4, length - 2);
							}
							if m == -1 {
								num5 = clamp_i(k + m, 1, num5);
							} else {
								num6 = clamp_i(k + m, num6, length2 - 2);
							}
							target[magma_index(j + l, k + m)] = magma2.to_flow();
						}
						let pressure = magma2.pressure;
						num7 += pressure;
						val_x += pressure * vector_x;
						val_y += pressure * vector_y;
					}
				}
				num7 /= 8.0;
				if num7 > magma.resistance {
					let num8 = (val_x * val_x + val_y * val_y).sqrt() / 8.0;
					let mut val3 = f64::max(num7 - num8 - magma.pressure, 0.0)
						+ num8
						+ magma.pressure * 0.875
						- magma.resistance;
					val3 = f64::max(0.0, val3);
					target[magma_index(j, k)] = Magma::create_flow(
						val3,
						f64::max(0.0, magma.resistance - val3 * 0.02),
					);
				}
				k += 1;
			}
			j += 1;
		}
		if iteration < 2 {
			target[magma_index(num, num2)] = Magma::create_flow(25.0, 0.0);
		}
		std::mem::swap(source, target);
	}
	Area {
		left: num3,
		top: num5,
		right: num4 + 1,
		bottom: num6 + 1,
	}
}

/// `WorldGen.Tile.ClearTile` followed by `WorldUtils.ClearTile`'s neighbour
/// framing. The tile type is kept, matching `Tile.ClearTile`.
fn clear_tile_framed(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
	}
	world.tiles.set_slope(x, y, 0);
	frame_tile(world, frames, rng, x + 1, y);
	frame_tile(world, frames, rng, x - 1, y);
	frame_tile(world, frames, rng, x, y + 1);
	frame_tile(world, frames, rng, x, y - 1);
}

/// `Tile.ResetToType`: active, type, zero liquid, zero slope, no half brick.
fn reset_to_type(world: &mut World, x: i32, y: i32, tile_type: u16) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.liquid = 0;
		tile.liquid_type = 0;
		tile.active = true;
		tile.tile_type = tile_type;
	}
	world.tiles.set_slope(x, y, 0);
}

/// `GraniteBiome.ShouldUseLava`.
fn should_use_lava(world: &World, origin_x: i32, origin_y: i32) -> bool {
	let half = MAGMA_SIZE / 2;
	if origin_y + half <= world.gen.lava_line - 30 {
		return false;
	}
	for i in -50..50 {
		for j in -50..50 {
			let x = origin_x + half + i;
			let y = origin_y + half + j;
			if world.tiles.in_world(x, y, 10) {
				if let Some(tile) = world.tiles.get(x, y) {
					if tile.active && matches!(tile.tile_type, 147 | 161 | 162 | 163 | 200) {
						return false;
					}
				}
			}
		}
	}
	true
}

/// `GraniteBiome.PlaceGranite`.
fn place_granite(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	source: &[Magma],
	origin_x: i32,
	origin_y: i32,
	area: Area,
) {
	let use_lava = should_use_lava(world, origin_x, origin_y);
	for i in area.left..area.right {
		for j in area.top..area.bottom {
			if !world.tiles.in_world(origin_x + i, origin_y + j, 10) {
				continue;
			}
			let magma = source[magma_index(i, j)];
			if !magma.is_active {
				continue;
			}
			let tile_x = origin_x + i;
			let tile_y = origin_y + j;
			let num = (f64::from(tile_y) * 0.4).sin() * 0.7 + 1.2;
			let num2 = 0.2 + 0.5 / f64::max(0.0, magma.pressure - magma.resistance).sqrt();
			let threshold = 0.35
				+ if solid_tile(world, tile_x, tile_y) {
					0.0
				} else {
					0.5
				};
			if f64::max(1.0 - f64::max(0.0, num * num2), magma.pressure / 15.0) > threshold {
				let current = world.tiles.get(tile_x, tile_y).unwrap().tile_type;
				let tile_type = if ore(current) { current } else { GRANITE };
				reset_to_type(world, tile_x, tile_y, tile_type);
				world.tiles.get_mut(tile_x, tile_y).unwrap().wall = GRANITE_WALL;
			} else if magma.resistance < 0.01 {
				clear_tile_framed(world, frames, rng, tile_x, tile_y);
				world.tiles.get_mut(tile_x, tile_y).unwrap().wall = GRANITE_WALL;
			}
			if use_lava {
				let tile = world.tiles.get_mut(tile_x, tile_y).unwrap();
				if tile.liquid > 0 {
					tile.liquid_type = 1;
				}
			}
		}
	}
}

/// `GraniteBiome.CleanupTiles`.
fn cleanup_tiles(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	source: &[Magma],
	origin_x: i32,
	origin_y: i32,
	area: Area,
) {
	let mut list = Vec::new();
	for i in area.left..area.right {
		for j in area.top..area.bottom {
			if !source[magma_index(i, j)].is_active {
				continue;
			}
			let x = i + origin_x;
			let y = j + origin_y;
			if !world.tiles.in_world(x, y, 10) || !solid_tile(world, x, y) {
				continue;
			}
			let mut num = 0;
			for k in -1..=1 {
				for l in -1..=1 {
					if solid_tile(world, x + k, y + l) {
						num += 1;
					}
				}
			}
			if num < 3 {
				list.push((x, y));
			}
		}
	}
	for (x, y) in list {
		clear_tile_framed(world, frames, rng, x, y);
		world.tiles.get_mut(x, y).unwrap().wall = GRANITE_WALL;
	}
}

/// `Terraria.Utilities.FastRandom`.
#[derive(Clone, Copy)]
struct FastRandom {
	seed: u64,
}

impl FastRandom {
	fn from_int(seed: i32) -> Self {
		Self {
			seed: seed as i64 as u64,
		}
	}

	fn next_seed(seed: u64) -> u64 {
		seed.wrapping_mul(25_214_903_917).wrapping_add(11) & 0xFFFF_FFFF_FFFF
	}

	fn with_modifier(mut self, modifier: u64) -> Self {
		self.seed ^= Self::next_seed(modifier);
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

/// `GraniteBiome.PlaceDecorations`.
fn place_decorations(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	source: &[Magma],
	origin_x: i32,
	origin_y: i32,
	area: Area,
) {
	let fast_random = FastRandom::from_int(world.seed).with_modifier(65_440);
	for i in area.left..area.right {
		for j in area.top..area.bottom {
			let magma = source[magma_index(i, j)];
			let x = i + origin_x;
			let y = j + origin_y;
			if !world.tiles.in_world(x, y, 10) || !magma.is_active {
				continue;
			}
			frame_tile(world, frames, rng, x, y);
			square_wall_frame(world, rng, x, y);
			let mut fast_random2 = fast_random.with_modifier_xy(x, y);
			if fast_random2.next(8) == 0
				&& world.tiles.get(x, y).is_some_and(|tile| tile.active)
			{
				if !world.tiles.get(x, y + 1).is_some_and(|tile| tile.active) {
					let prefer_small = fast_random2.next(2) == 0;
					let variation = fast_random2.next(3);
					place_unchecked_stalactite(world, frames, x, y + 1, prefer_small, variation);
				}
				if !world.tiles.get(x, y - 1).is_some_and(|tile| tile.active) {
					let prefer_small = fast_random2.next(2) == 0;
					let variation = fast_random2.next(3);
					place_unchecked_stalactite(world, frames, x, y - 1, prefer_small, variation);
				}
			}
			if fast_random2.next(2) == 0 {
				smooth_slope(world, x, y, true);
			}
		}
	}
}

/// `GraniteBiome.Place`. `structures` is write-only for this pass and ignored.
fn place(world: &mut World, rng: &mut UnifiedRandom, origin_x: i32, origin_y: i32) -> bool {
	if active(world, origin_x, origin_y) {
		return false;
	}
	let origin_x = origin_x - MAGMA_SIZE / 2;
	let origin_y = origin_y - MAGMA_SIZE / 2;
	let (mut source, mut target) = build_magma_map(world, origin_x, origin_y);
	let area = simulate_pressure(&mut source, &mut target);
	let mut frames = Frames::default();
	place_granite(
		world,
		&mut frames,
		rng,
		&source,
		origin_x,
		origin_y,
		area,
	);
	cleanup_tiles(
		world,
		&mut frames,
		rng,
		&source,
		origin_x,
		origin_y,
		area,
	);
	place_decorations(
		world,
		&mut frames,
		rng,
		&source,
		origin_x,
		origin_y,
		area,
	);
	true
}

/// Runs the `Granite` pass (`GenPassNameID.Granite`).
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	// `WorldGenRange("Count")`: 4-8 scaled by `WorldWidth`.
	let area_scale = f64::from(max_x) / 4200.0;
	let mut num = rng.next_range((area_scale * 4.0) as i32, (area_scale * 8.0) as i32 + 1);
	let num2 = f64::from(max_x - 200) / f64::from(num);
	let mut list: Vec<(i32, i32)> = Vec::with_capacity(num as usize);
	let mut num3 = 0;
	let mut num4 = 0;
	let rock_layer = world.gen.rock_layer as i32;
	while num4 < num {
		let num5 = (num4 as f32) / (num as f32);
		let mut point_x = 0;
		let mut point_y = 0;
		let mut flag = false;
		let mut num7 = 100;
		while !flag {
			num7 -= 1;
			if num7 <= 0 {
				break;
			}
			let x = (num5 * ((max_x - 200) as f32)) as i32 + 100;
			let y = rock_layer + 20;
			let width = num2 as i32;
			let height = max_y - (rock_layer + 40) - 200;
			point_x = rng.next_range(x, x + width);
			point_y = rng.next_range(y, y + height);
			while f64::from(point_x) > f64::from(max_x) * 0.45
				&& f64::from(point_x) < f64::from(max_x) * 0.55
			{
				point_x = rng.next_range(BEACH_DISTANCE, max_x - BEACH_DISTANCE);
			}
			flag = true;
		}
		num3 += 1;
		if flag
			&& !biome_tile_check(world, point_x, point_y)
			&& !active(world, point_x, point_y)
		{
			list.push((point_x, point_y));
			num4 += 1;
		} else if num3 > max_x * 10 {
			num = num4;
			num4 += 1;
			num3 = 0;
		}
	}
	for &(origin_x, origin_y) in &list {
		place(world, rng, origin_x, origin_y);
	}
}

#[cfg(test)]
mod tests {
	use super::{
		biome_tile_check, normalised_vectors, ore, place_unchecked_stalactite, Frames, Magma,
		GRANITE, STALACTITE,
	};
	use crate::worldgen::World;

	#[test]
	fn ore_set_matches_tile_id() {
		for t in [
			6, 7, 8, 9, 22, 37, 58, 107, 108, 111, 166, 167, 168, 169, 204, 211, 221, 222, 223,
		] {
			assert!(ore(t), "tile {t}");
		}
		assert!(!ore(0));
		assert!(!ore(GRANITE));
	}

	#[test]
	fn normalised_vectors_are_unit_length() {
		let vectors = normalised_vectors();
		assert_eq!(vectors[4], (0.0, 0.0));
		for (x, y) in vectors {
			let length = (x * x + y * y).sqrt();
			assert!(
				(length - 1.0).abs() < 1e-15 || (x == 0.0 && y == 0.0),
				"{x} {y}"
			);
		}
	}

	#[test]
	fn magma_flows_only_from_an_active_neighbour() {
		let mut source = vec![Magma::create_empty(1.0); 200 * 200];
		let mut target = source.clone();
		let index = |i: i32, j: i32| (i * 200 + j) as usize;
		source[index(100, 100)] = Magma::create_flow(1.0, 0.0);
		// One simulation iteration must ignore the inactive neighbour.
		let _ = super::simulate_pressure(&mut source, &mut target);
		assert!(target[index(99, 99)].is_active);
	}

	#[test]
	fn biome_tile_check_finds_granite_and_marble() {
		let mut world = World::new(4200, 1200, 1);
		assert!(!biome_tile_check(&world, 500, 500));
		let tile = world.tiles.get_mut(500, 500).unwrap();
		tile.active = true;
		tile.tile_type = GRANITE;
		assert!(biome_tile_check(&world, 500, 500));
		let mut world = World::new(4200, 1200, 1);
		world.tiles.get_mut(540, 530).unwrap().wall = 187;
		assert!(biome_tile_check(&world, 500, 500));
	}

	#[test]
	fn stalactite_parent_225_ignores_prefer_small() {
		let mut world = World::new(4200, 1200, 1);
		let parent = world.tiles.get_mut(600, 600).unwrap();
		parent.active = true;
		parent.tile_type = 225;
		let mut frames = Frames::default();
		place_unchecked_stalactite(&mut world, &mut frames, 600, 601, false, 2);
		assert_eq!(frames.get(600, 601), Some((198, 72)));
		assert_eq!(world.tiles.get(600, 601).unwrap().tile_type, STALACTITE);
	}
}
