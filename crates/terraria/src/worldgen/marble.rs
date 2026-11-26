//! Pass 21: `Marble` (the 22nd pass).
//!
//! Ports the inline `GenPassNameID.Marble` callback and
//! `Terraria.GameContent.Biomes.MarbleBiome`. Only the normal-seed branches are
//! reachable: `SecretSeed.dualDungeons`, `remixWorldGen`, `drunkWorldGen` and
//! `Skyblock.denyAllGeneration` are off.
//!
//! The recorded hash only covers tile type/active/wall/liquid. Slope and
//! half-brick state still feed `WorldGen.SolidTile`, which gates two
//! `genRand.Next(4)` draws per placed cell, so they are tracked here. Half
//! bricks are stored as the sentinel slope [`HALF_BRICK_SLOPE`] because TRTL v1
//! has no separate half-brick field; both halves only matter through
//! `SolidTile` (`slope == 0 && !halfBrick`).
//!
//! Framing only matters for randomness: `Framing.WallFrame` draws a frame
//! number when `resetFrame` is set and the wall has no large-frame lookup, and
//! `Tile.SmoothSlope`/`WorldUtils.TileFrame` change no hashed state. The
//! stalactite style correction (`CheckStalactite` -> `UpdateStalagtiteStyle`)
//! is reproduced only for its `genRand.Next(3)` draw.

use std::collections::HashMap;

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const MARBLE: u16 = 367;
const MARBLE_WALL: u16 = 178;
const STALACTITE: u16 = 165;
const SCALE: i32 = 3;
/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `Main.wallLargeFrames` non-zero entries, which skip the random frame draw.
const LARGE_FRAME_WALLS: [u16; 22] = [
	146, 147, 167, 179, 185, 224, 274, 323, 324, 325, 326, 327, 328, 329, 330, 354, 355, 358, 359,
	362, 363, 366,
];
/// Sentinel slope for `Tile.halfBrick() == true`; TRTL v1 has no such field.
const HALF_BRICK_SLOPE: u8 = 6;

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

/// `WorldGen.CanPoundTile`. `CanKillTile` reduces to active and not a
/// wall-350 tile for the blocks this pass touches.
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

/// `frameX`/`frameY` for stalactites placed by this pass. TRTL v1 has no frame
/// fields, and only tile 165's framing feeds back into tile state.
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

fn place_tight(world: &mut World, frames: &mut Frames, rng: &mut UnifiedRandom, x: i32, y: i32) {
	if world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && tile.tile_type == 231)
	{
		return;
	}
	place_unchecked_stalactite(world, frames, rng, x, y);
	if world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && tile.tile_type == STALACTITE)
	{
		check_stalactite(world, frames, rng, x, y);
	}
}

fn write_stalactite(world: &mut World, x: i32, y: i32, tile_type: u16) {
	let tile = world.tiles.get_mut(x, y).unwrap();
	tile.active = true;
	tile.tile_type = tile_type;
	world.tiles.set_slope(x, y, 0);
}

/// `WorldGen.PlaceUncheckedStalactite` for the reachable parent tile types.
fn place_unchecked_stalactite(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
) {
	let prefer_small = rng.next_below(2) == 0;
	let variation = rng.next_below(3);
	if solid_tile(world, x, y - 1) && !active(world, x, y) && !active(world, x, y + 1) {
		let parent = world.tiles.get(x, y - 1).unwrap().tile_type;
		let frame_x = if matches!(parent, 147 | 161 | 163 | 164 | 200) {
			Some(variation * 18)
		} else if parent == 1 || is_moss(parent) || parent == 117 || parent == 25 || parent == 203 {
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
			write_stalactite(world, x, y, STALACTITE);
			frames.set(x, y, frame_x as i16, 72);
		} else {
			write_stalactite(world, x, y, STALACTITE);
			write_stalactite(world, x, y + 1, STALACTITE);
			frames.set(x, y, frame_x as i16, 0);
			frames.set(x, y + 1, frame_x as i16, 18);
		}
	} else {
		if !solid_tile(world, x, y + 1) || active(world, x, y) || active(world, x, y - 1) {
			return;
		}
		let parent = world.tiles.get(x, y + 1).unwrap().tile_type;
		let frame_x =
			if parent == 1 || is_moss(parent) || parent == 117 || parent == 25 || parent == 203 {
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

fn is_moss(tile_type: u16) -> bool {
	matches!(
		tile_type,
		179 | 381 | 534 | 536 | 539 | 625 | 627 | 180 | 181 | 182 | 183
	)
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

/// Same as [`desired_stalactite_style`], but with `j` as the reference row.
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

/// `WorldGen.KillTile` for a stalactite: clear it, then reframe its 3x3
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

/// `WorldGen.TileFrame` for the frame-important tiles this pass creates.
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

/// `SlabStates` from `MarbleBiome`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SlabState {
	Empty,
	Solid,
	HalfBrick,
	BottomRightFilled,
	BottomLeftFilled,
	TopRightFilled,
	TopLeftFilled,
}

impl SlabState {
	fn filled(self, x: i32, y: i32, scale: i32) -> bool {
		match self {
			Self::Empty => false,
			Self::Solid => true,
			Self::HalfBrick => y >= scale / 2,
			Self::BottomRightFilled => x >= scale - y,
			Self::BottomLeftFilled => x < y,
			Self::TopRightFilled => x > y,
			Self::TopLeftFilled => x < scale - y,
		}
	}
}

#[derive(Clone, Copy)]
struct Slab {
	state: SlabState,
	has_wall: bool,
}

impl Slab {
	const EMPTY: Self = Self {
		state: SlabState::Empty,
		has_wall: false,
	};

	fn is_solid(self) -> bool {
		self.state != SlabState::Empty
	}
}

const SLAB_WIDTH: i32 = 56;
const SLAB_HEIGHT: i32 = 26;

fn slab_index(x: i32, y: i32) -> usize {
	(x * SLAB_HEIGHT + y) as usize
}

fn smooth_slab(slabs: &mut [Slab], x: i32, y: i32) {
	let slab = slabs[slab_index(x, y)];
	if !slab.is_solid() {
		return;
	}
	let up = slabs[slab_index(x, y - 1)].is_solid();
	let down = slabs[slab_index(x, y + 1)].is_solid();
	let left = slabs[slab_index(x - 1, y)].is_solid();
	let right = slabs[slab_index(x + 1, y)].is_solid();
	let num =
		(i32::from(up) << 3) | (i32::from(down) << 2) | (i32::from(left) << 1) | i32::from(right);
	let state = match num {
		10 => SlabState::TopLeftFilled,
		9 => SlabState::TopRightFilled,
		6 => SlabState::BottomLeftFilled,
		5 => SlabState::BottomRightFilled,
		4 => SlabState::HalfBrick,
		_ => SlabState::Solid,
	};
	slabs[slab_index(x, y)] = Slab { state, ..slab };
}

/// `MarbleBiome.IsGroupSolid`; `scale / 4 * 3` is zero for scale 3.
fn is_group_solid(world: &World, x: i32, y: i32, scale: i32) -> bool {
	let mut num = 0;
	for i in 0..scale {
		for j in 0..scale {
			if solid_or_sloped(world, x + i, y + j) {
				num += 1;
			}
		}
	}
	num > scale / 4 * 3
}

/// `WorldGen.BiomeTileCheck`.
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

/// `Utils.Lerp`.
fn lerp(value1: f64, value2: f64, amount: f64) -> f64 {
	value1 + (value2 - value1) * amount
}

/// `MarbleBiome.PlaceSlab`.
fn place_slab(
	world: &mut World,
	frames: &mut Frames,
	rng: &mut UnifiedRandom,
	slab: Slab,
	origin_x: i32,
	origin_y: i32,
	scale: i32,
) {
	let num2 = -1;
	let num3 = scale + 1;
	let mut num4 = 0;
	let mut num5 = scale;
	for i in num2..num3 {
		if (i == num2 || i == num3 - 1) && rng.next_below(2) == 0 {
			continue;
		}
		if rng.next_below(2) == 0 {
			num4 -= 1;
		}
		if rng.next_below(2) == 0 {
			num5 += 1;
		}
		for j in num4..num5 {
			let Some(old) = world.tiles.get(origin_x + i, origin_y + j) else {
				continue;
			};
			let tile_type = if ore(old.tile_type) {
				old.tile_type
			} else {
				MARBLE
			};
			frames.remove(origin_x + i, origin_y + j);
			let tile = world.tiles.get_mut(origin_x + i, origin_y + j).unwrap();
			// `Tile.ResetToType` clears liquid, frame and slope but keeps the wall.
			tile.liquid = 0;
			tile.liquid_type = 0;
			tile.active = true;
			tile.tile_type = tile_type;
			tile.active = slab.state.filled(i, j, scale);
			if slab.has_wall {
				tile.wall = MARBLE_WALL;
			}
			world.tiles.set_slope(origin_x + i, origin_y + j, 0);
			let x = origin_x + i;
			let y = origin_y + j;
			frame_tile(world, frames, rng, x, y);
			frame_tile(world, frames, rng, x + 1, y);
			frame_tile(world, frames, rng, x - 1, y);
			frame_tile(world, frames, rng, x, y + 1);
			frame_tile(world, frames, rng, x, y - 1);
			square_wall_frame(world, rng, x, y);
			smooth_slope(world, x, y, true);
			if solid_tile(world, x, y - 1) && rng.next_below(4) == 0 {
				place_tight(world, frames, rng, x, y);
			}
			if solid_tile(world, x, y) && rng.next_below(4) == 0 {
				place_tight(world, frames, rng, x, y - 1);
			}
		}
	}
}

/// `MarbleBiome.Place`. The structure map is write-only for this pass.
fn place(world: &mut World, rng: &mut UnifiedRandom, origin_x: i32, origin_y: i32) -> bool {
	if biome_tile_check(world, origin_x, origin_y) {
		return false;
	}
	let mut slabs = vec![Slab::EMPTY; (SLAB_WIDTH * SLAB_HEIGHT) as usize];
	let mut frames = Frames::default();
	let mut origin_x = origin_x;
	let mut origin_y = origin_y;
	let num = rng.next_range(80, 150) / 3;
	let num2 = rng.next_range(40, 60) / 3;
	let num3 = (num2 * 3 - rng.next_range(20, 30)) / 3;
	origin_x -= num * 3 / 2;
	origin_y -= num2 * 3 / 2;
	for i in -1..num + 1 {
		let num4 = f64::from(i - num / 2) / f64::from(num) + 0.5;
		let num5 = ((0.5 - (num4 - 0.5).abs()) * 5.0) as i32 - 2;
		for j in -1..num2 + 1 {
			let mut has_wall = true;
			let mut flag = false;
			let flag2 = is_group_solid(world, i * 3 + origin_x, j * 3 + origin_y, SCALE);
			let num6 = (j - num2 / 2).abs() - num3 / 4 + num5;
			if num6 > 3 {
				flag = flag2;
				has_wall = false;
			} else if num6 > 0 {
				flag = (j - num2 / 2 > 0) || flag2;
				has_wall = j - num2 / 2 < 0 || num6 <= 2;
			} else if num6 == 0 {
				flag = rng.next_below(2) == 0 && ((j - num2 / 2 > 0) || flag2);
			}
			if (num4 - 0.5).abs() > 0.35 + rng.next_double() * 0.1 && !flag2 {
				has_wall = false;
				flag = false;
			}
			slabs[slab_index(i + 1, j + 1)] = Slab {
				state: if flag {
					SlabState::Solid
				} else {
					SlabState::Empty
				},
				has_wall,
			};
		}
	}
	for k in 0..num {
		for l in 0..num2 {
			smooth_slab(&mut slabs, k + 1, l + 1);
		}
	}
	let num7 = num / 2;
	let num8 = num2 / 2;
	let num9 = (num8 + 1) * (num8 + 1);
	let value = rng.next_double() * 2.0 - 1.0;
	let num10 = rng.next_double() * 2.0 - 1.0;
	let value2 = rng.next_double() * 2.0 - 1.0;
	let mut num11 = 0.0;
	for m in 0..num + 1 {
		let num12 = f64::from(num8) / f64::from(num7) * f64::from(m - num7);
		let num13 = num8.min((f64::from(num9) - num12 * num12).max(0.0).sqrt() as i32);
		num11 = if m >= num / 2 {
			num11 + lerp(num10, value2, f64::from(m) / f64::from(num / 2) - 1.0)
		} else {
			num11 + lerp(value, num10, f64::from(m) / f64::from(num / 2))
		};
		for n in num8 - num13..=num8 + num13 {
			let slab = slabs[slab_index(m + 1, n + 1)];
			place_slab(
				world,
				&mut frames,
				rng,
				slab,
				m * 3 + origin_x,
				n * 3 + origin_y + (num11 as i32),
				SCALE,
			);
		}
	}
	true
}

/// Runs the `Marble` pass (`GenPassNameID.Marble`).
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	// `WorldGenRange("Count")`: 4-8 scaled by `WorldArea`.
	let area_scale = f64::from(max_x) * f64::from(max_y) / 5_040_000.0;
	let mut num = rng.next_range((area_scale * 4.0) as i32, (area_scale * 8.0) as i32 + 1);
	let num2 = f64::from(max_x - 160) / f64::from(num);
	let mut num3 = 0;
	let mut num4 = 0;
	let rock_layer = world.gen.rock_layer as i32;
	while num4 < num {
		let num5 = f64::from(num4) / f64::from(num);
		let mut origin_x = 0;
		let mut origin_y = 0;
		let mut flag = false;
		let mut num6 = 100;
		while !flag {
			num6 -= 1;
			if num6 <= 0 {
				break;
			}
			let x = (num5 * f64::from(max_x - 200)) as i32 + 100;
			let y = rock_layer + 20;
			let width = num2 as i32;
			let height = max_y - (rock_layer + 40) - 200;
			origin_x = rng.next_range(x, x + width);
			origin_y = rng.next_range(y, y + height);
			while f64::from(origin_x) > f64::from(max_x) * 0.45
				&& f64::from(origin_x) < f64::from(max_x) * 0.55
			{
				origin_x = rng.next_range(BEACH_DISTANCE, max_x - BEACH_DISTANCE);
			}
			flag = true;
		}
		num3 += 1;
		if flag && place(world, rng, origin_x, origin_y) {
			num4 += 1;
			num3 = 0;
		} else if num3 > max_x * 10 {
			num = num4;
			num4 += 1;
			num3 = 0;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{biome_tile_check, is_group_solid, ore, place, SlabState};
	use crate::utilities::UnifiedRandom;
	use crate::worldgen::World;

	#[test]
	fn slab_states_match_the_delegates() {
		assert!(!SlabState::Empty.filled(0, 0, 3));
		assert!(SlabState::Solid.filled(0, 0, 3));
		assert!(!SlabState::HalfBrick.filled(0, 0, 3));
		assert!(SlabState::HalfBrick.filled(0, 1, 3));
		assert!(SlabState::BottomRightFilled.filled(3, 0, 3));
		assert!(!SlabState::BottomRightFilled.filled(2, 0, 3));
		assert!(SlabState::BottomLeftFilled.filled(0, 1, 3));
		assert!(SlabState::TopRightFilled.filled(2, 1, 3));
		assert!(SlabState::TopLeftFilled.filled(1, 1, 3));
	}

	#[test]
	fn ore_set_matches_tile_id() {
		for t in [
			6, 7, 8, 9, 22, 37, 58, 107, 108, 111, 166, 167, 168, 169, 204, 211, 221, 222, 223,
		] {
			assert!(ore(t), "tile {t}");
		}
		assert!(!ore(0));
		assert!(!ore(367));
	}

	#[test]
	fn biome_tile_check_finds_marble_and_desert_walls() {
		let mut world = World::new(4200, 1200, 1);
		assert!(!biome_tile_check(&world, 500, 500));
		world.tiles.get_mut(500, 500).unwrap().wall = 216;
		assert!(biome_tile_check(&world, 500, 500));
		let mut world = World::new(4200, 1200, 1);
		world.tiles.get_mut(540, 530).unwrap().active = true;
		world.tiles.get_mut(540, 530).unwrap().tile_type = 368;
		assert!(biome_tile_check(&world, 500, 500));
	}

	#[test]
	fn group_solid_needs_one_solid_tile() {
		let mut world = World::new(4200, 1200, 1);
		assert!(!is_group_solid(&world, 200, 200, 3));
		let tile = world.tiles.get_mut(201, 202).unwrap();
		tile.active = true;
		tile.tile_type = 1;
		assert!(is_group_solid(&world, 200, 200, 3));
	}

	#[test]
	fn placing_into_a_marble_site_marks_the_center() {
		let mut world = World::new(4200, 1200, 1);
		world.gen.rock_layer = 400.0;
		// Fill the candidate region with stone so the biome has something to cut.
		for x in 400..800 {
			for y in 380..800 {
				let tile = world.tiles.get_mut(x, y).unwrap();
				tile.active = true;
				tile.tile_type = 1;
			}
		}
		let mut rng = UnifiedRandom::new(7);
		assert!(place(&mut world, &mut rng, 600, 600));
	}
}
