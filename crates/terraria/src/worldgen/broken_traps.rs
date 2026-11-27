//! Pass 104 (as recorded): `BrokenTrapCleanup`.
//!
//! Ports `WorldGen.ClearBrokenTraps` and the `KillTile` branch it reaches.
//! Wire and actuator bits are not part of TRTL v2, so they are supplied by a
//! sidecar `WIRE` dump (see `WireGrid`). `noTrapsWorldGen` is false, so the
//! pass always runs.
//!
//! The affected tile types here are pressure plates (`135`), explosives
//! (`137`), detonators (`411`) and spider boulders (`714`). None of them are
//! solid, so `CheckTileBreakability` returns zero; dust draws for them use no
//! RNG, so the pass leaves `genRand` untouched.

use std::collections::HashSet;

use super::World;
use crate::utilities::UnifiedRandom;

/// `WorldGen.IsItATrap`.
fn is_it_a_trap(
	active: bool,
	tile_type: u16,
	actuator: bool,
) -> bool {
	if !active {
		return false;
	}
	if actuator {
		return true;
	}
	is_mechanism(tile_type) && !ignore_when_validating_traps(tile_type)
}

/// `WorldGen.IsItATrigger`.
fn is_it_a_trigger(active: bool, tile_type: u16, frame_x: i16) -> bool {
	if !active {
		return false;
	}
	if matches!(tile_type, 135 | 136 | 132 | 144 | 411 | 423 | 476 | 440 | 441 | 468)
	{
		return true;
	}
	if tile_type == 467 && i32::from(frame_x) / 36 == 4 {
		return true;
	}
	// `Minecart.IsPressurePlate`: type 314, frameX 20 or 21.
	tile_type == 314 && (frame_x == 20 || frame_x == 21)
}

/// `TileID.Sets.Wiring.IsAMechanism`.
fn is_mechanism(tile_type: u16) -> bool {
	matches!(
		tile_type,
		420 | 419
			| 411
			| 4
			| 33
			| 100
			| 93
			| 42
			| 34
			| 215
			| 405
			| 92
			| 35
			| 126
			| 95
			| 149
			| 593
			| 594
			| 564
			| 10
			| 11
			| 387
			| 386
			| 388
			| 389
			| 137
			| 443
			| 141
			| 130
			| 131
			| 546
			| 557
			| 421
			| 422
			| 209
			| 212
			| 216
			| 338
			| 335
			| 497
			| 406
			| 244
			| 452
			| 565
			| 139
			| 506
			| 105
			| 349
			| 531
			| 429
			| 142
			| 143
			| 235
			| 210
			| 425
			| 21
			| 467
			| 219
			| 642
			| 356
			| 663
			| 255
			| 256
			| 257
			| 258
			| 259
			| 260
			| 261
			| 262
			| 263
			| 264
			| 265
			| 266
			| 267
			| 268
			| 207
			| 480
			| 455
			| 509
			| 657
			| 658
			| 720
			| 721
			| 725
			| 733
			| 314
	)
}

/// `TileID.Sets.Wiring.IgnoreWhenValidatingTraps`.
fn ignore_when_validating_traps(tile_type: u16) -> bool {
	matches!(
		tile_type,
		411 | 10 | 11 | 387 | 386 | 388 | 389 | 4 | 215 | 21 | 467 | 219 | 642 | 314
	)
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `Tile.ResetToType(1)`.
fn reset_to_dirt(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = true;
		tile.tile_type = 1;
		tile.liquid = 0;
		tile.liquid_type = 0;
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_in_active(x, y, false);
	}
}

/// `WorldGen.SquareTileFrame`'s inactive branch. During worldgen
/// `TileFrameCosmetic` is skipped for active tiles, so only inactive neighbours
/// change: their slope and half-brick are cleared.
fn square_tile_frame(world: &mut World, i: i32, j: i32) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	for dx in -1..=1 {
		for dy in -1..=1 {
			let (x, y) = (i + dx, j + dy);
			if x <= 5 || y <= 5 || x >= width - 5 || y >= height - 5 {
				continue;
			}
			if world.tiles.get(x, y).is_some_and(|tile| !tile.active) {
				world.tiles.set_half_brick(x, y, false);
				world.tiles.set_slope(x, y, 0);
			}
		}
	}
}

/// `WorldGen.KillTile` for the non-solid tiles this pass can destroy. The
/// `411` detonator partner cascade comes from `Check2x2` via `SquareTileFrame`.
fn kill_tile(world: &mut World, x: i32, y: i32) {
	if x < 0 || y < 0 || x >= world.tiles.width || y >= world.tiles.height {
		return;
	}
	let Some(tile) = world.tiles.get(x, y).copied() else {
		return;
	};
	if !tile.active {
		return;
	}
	let old_type = tile.tile_type;
	let frame_x = world.tiles.frame_x(x, y);
	let frame_y = world.tiles.frame_y(x, y);

	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_in_active(x, y, false);

	// `Check2x2` for a detonator destroys the remaining tiles of its 2x2.
	if old_type == 411 {
		let mut left = x - i32::from(frame_x / 18);
		if i32::from(frame_x / 18) > 1 {
			left += 2;
		}
		let top = y - i32::from(frame_y / 18);
		for gx in left..left + 2 {
			for gy in top..top + 2 {
				if (gx, gy) != (x, y)
					&& world
						.tiles
						.get(gx, gy)
						.is_some_and(|t| t.active && t.tile_type == 411)
				{
					kill_tile(world, gx, gy);
				}
			}
		}
	}

	square_tile_frame(world, x, y);
}

fn clear_broken_traps(world: &mut World, start: (i32, i32), visited: &mut HashSet<(i32, i32)>) {
	let mut t: Vec<(i32, i32)> = Vec::new();
	let mut t2: Vec<(i32, i32)> = vec![start];
	let mut local: Vec<(i32, i32)> = Vec::new();
	let mut local_set: HashSet<(i32, i32)> = HashSet::new();
	let mut trap = false;
	let mut trigger = false;

	let mut budget = 2000;
	while !t2.is_empty() {
		budget -= 1;
		if budget <= 0 {
			break;
		}
		std::mem::swap(&mut t, &mut t2);

		let mut inner = 2000;
		while !t.is_empty() {
			inner -= 1;
			if inner <= 0 {
				break;
			}
			let item = t.remove(0);
			if !world.tiles.in_world(item.0, item.1, 5) {
				continue;
			}
			let Some(tile) = world.tiles.get(item.0, item.1).copied() else {
				continue;
			};
			if !world
				.wires
				.as_ref()
				.is_some_and(|w| w.wire(item.0, item.1))
			{
				continue;
			}
			visited.insert(item);
			local.push(item);
			local_set.insert(item);
			let actuator = world
				.wires
				.as_ref()
				.is_some_and(|w| w.actuator(item.0, item.1));
			if is_it_a_trap(tile.active, tile.tile_type, actuator) {
				trap = true;
			}
			if is_it_a_trigger(tile.active, tile.tile_type, world.tiles.frame_x(item.0, item.1))
			{
				trigger = true;
			}
			if trigger && trap {
				break;
			}
			for next in [
				(item.0 - 1, item.1),
				(item.0 + 1, item.1),
				(item.0, item.1 - 1),
				(item.0, item.1 + 1),
			] {
				if !local_set.contains(&next) {
					t2.push(next);
				}
			}
		}
		if trigger && trap {
			break;
		}
	}

	if trigger && trap {
		return;
	}

	for (x, y) in local {
		if let Some(wires) = world.wires.as_mut() {
			wires.set_wire(x, y, false);
		}
		let actuator = world
			.wires
			.as_ref()
			.is_some_and(|w| w.actuator(x, y));
		if actuator {
			if let Some(wires) = world.wires.as_mut() {
				wires.set_actuator(x, y, false);
			}
			let above_boulder = world
				.tiles
				.get(x, y - 1)
				.is_some_and(|t| is_boulder(t.tile_type))
				&& world.tiles.frame_x(x, y - 1) % 16 == 0;
			if above_boulder {
				for i in 0..2 {
					for j in -2..0 {
						let (nx, ny) = (x + i, y + j);
						if world
							.tiles
							.get(nx, ny)
							.is_some_and(|t| t.active && is_boulder(t.tile_type))
						{
							reset_to_dirt(world, nx, ny);
						}
					}
				}
			}
		}

		let Some(tile) = world.tiles.get(x, y).copied() else {
			continue;
		};
		let actuator = world
			.wires
			.as_ref()
			.is_some_and(|w| w.actuator(x, y));
		if is_it_a_trap(tile.active, tile.tile_type, actuator) && tile.tile_type != 105 {
			kill_tile(world, x, y);
		} else if is_it_a_trigger(
			tile.active,
			tile.tile_type,
			world.tiles.frame_x(x, y),
		) {
			if tile.tile_type == 314 {
				world.tiles.set_frame(x, y, 1, world.tiles.frame_y(x, y));
			} else {
				kill_tile(world, x, y);
			}
		}
	}
}

/// The `GenPassNameID.BrokenTrapCleanup` callback.
pub fn apply_pass(world: &mut World, _rng: &mut UnifiedRandom) {
	let num = 50;
	let width = world.tiles.width;
	let height = world.tiles.height;
	let mut visited: HashSet<(i32, i32)> = HashSet::new();
	for i in num..width - num {
		for j in num..height - 50 {
			if world.wires.as_ref().is_some_and(|w| w.wire(i, j)) && !visited.contains(&(i, j)) {
				clear_broken_traps(world, (i, j), &mut visited);
			}
		}
	}
}

/// Wire and actuator bits for one tile grid. TRTL v2 does not carry them, so
/// the recorded sidecar is loaded into this grid before the pass runs.
#[derive(Clone, Debug)]
pub struct WireGrid {
	width: i32,
	height: i32,
	wire: Vec<bool>,
	actuator: Vec<bool>,
}

impl WireGrid {
	/// Creates an all-false grid.
	#[must_use]
	pub fn new(width: i32, height: i32) -> Self {
		let count = (width as usize) * (height as usize);
		Self {
			width,
			height,
			wire: vec![false; count],
			actuator: vec![false; count],
		}
	}

	/// Reads the oracle `WIRE` sidecar: magic, width, height, then two bytes
	/// (`wire`, `actuator`) per tile in `x`-outer/`y`-inner order.
	///
	/// # Errors
	///
	/// Rejects a bad magic or a length that does not match the dimensions.
	pub fn from_dump(bytes: &[u8]) -> Result<Self, ()> {
		if bytes.len() < 12 || bytes[..4] != *b"WIRE" {
			return Err(());
		}
		let width = i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
		let height = i32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
		if width <= 0 || height <= 0 {
			return Err(());
		}
		let count = (width as usize)
			.checked_mul(height as usize)
			.ok_or(())?;
		if bytes.len() != 12 + count * 2 {
			return Err(());
		}
		let mut wire = Vec::with_capacity(count);
		let mut actuator = Vec::with_capacity(count);
		for record in bytes[12..].chunks_exact(2) {
			wire.push(record[0] != 0);
			actuator.push(record[1] != 0);
		}
		Ok(Self {
			width,
			height,
			wire,
			actuator,
		})
	}

	fn index(&self, x: i32, y: i32) -> Option<usize> {
		(x >= 0 && y >= 0 && x < self.width && y < self.height)
			.then(|| x as usize * self.height as usize + y as usize)
	}

	#[must_use]
	pub fn wire(&self, x: i32, y: i32) -> bool {
		self.index(x, y).is_some_and(|i| self.wire[i])
	}

	#[must_use]
	pub fn actuator(&self, x: i32, y: i32) -> bool {
		self.index(x, y).is_some_and(|i| self.actuator[i])
	}

	pub fn set_wire(&mut self, x: i32, y: i32, value: bool) {
		if let Some(i) = self.index(x, y) {
			self.wire[i] = value;
		}
	}

	pub fn set_actuator(&mut self, x: i32, y: i32, value: bool) {
		if let Some(i) = self.index(x, y) {
			self.actuator[i] = value;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn wire_dump_round_trips() {
		let mut bytes = Vec::new();
		bytes.extend_from_slice(b"WIRE");
		bytes.extend_from_slice(&2i32.to_le_bytes());
		bytes.extend_from_slice(&2i32.to_le_bytes());
		for (wire, actuator) in [(1u8, 0u8), (0, 1), (1, 1), (0, 0)] {
			bytes.push(wire);
			bytes.push(actuator);
		}
		let grid = WireGrid::from_dump(&bytes).unwrap();
		assert!(grid.wire(0, 0));
		assert!(grid.actuator(0, 1));
		assert!(grid.wire(1, 0));
		assert!(grid.actuator(1, 0));
		assert!(!grid.wire(1, 1));
	}
}
