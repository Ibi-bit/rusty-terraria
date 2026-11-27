//! Pass 85: `WebsInSpiderCavesAndHoneyPlusSpeleothemsInBeehives`.
//!
//! Ports the inline callback. Normal-seed generation runs: the Skyblock,
//! Starvation, remix and many-spider-caves branches are off, so honey walls
//! (`86`) get honey and tight stalactites and spider walls (`62`) lose their
//! liquid. Inactive cells in spider caves get web tiles (`51`).
//!
//! The recorded pass places webs through `WorldGen.PlaceTile`, which clears
//! the new tile's frame to zero before activating it; the follow-up
//! `TileFrame` leaves this world's frames unchanged. Stalactites attach to
//! hive (`225`) parents, the only parent types the recording reaches.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const HONEY_WALL: u16 = 86;
const SPIDER_WALL: u16 = 62;
const WEB: u16 = 51;
const STALACTITE: u16 = 165;
const HIVE: u16 = 225;
const CLOUD_IN_A_BOTTLE: u16 = 231;

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn wall(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.wall)
}

fn tile_type(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

fn any_shimmer(world: &World, x: i32, y: i32) -> bool {
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
}

/// `Main.tileSolid` overrides left by earlier passes and still in effect here.
/// `CaveWallsInEnclosedSpaces` sets `tileSolid[162] = false`; it is restored
/// only after this pass.
const NON_SOLID_AT_PASS: [u16; 1] = [162];

/// `WorldGen.SolidTile(x, y)`: solid, top-solid tiles do not count, and
/// neither do half bricks, slopes or inactive tiles.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& !NON_SOLID_AT_PASS.contains(&tile.tile_type)
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP[tile.tile_type as usize]
			&& !world.tiles.half_brick(x, y)
			&& world.tiles.slope(x, y) == 0
			&& !world.tiles.in_active(x, y)
	})
}

/// `Tile.honey(true)`.
fn set_honey(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.liquid_type = 2;
	}
}

/// `Tile.lava(false)` only clears the lava bit.
fn clear_lava(world: &mut World, x: i32, y: i32) {
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.liquid_type &= !1;
	}
}

/// `WorldGen.PlaceTile(i, j, 51, mute: true)` for a web.
fn place_web(world: &mut World, x: i32, y: i32) {
	let tile = world.tiles.get_mut(x, y).expect("pass loop stays in world");
	tile.tile_type = 0;
	tile.active = false;
	world.tiles.set_frame(x, y, 0, 0);
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	let tile = world.tiles.get_mut(x, y).unwrap();
	tile.active = true;
	tile.tile_type = WEB;
}

/// `WorldGen.PlaceTight(x, y)` with `spiders = false`.
fn place_tight(world: &mut World, x: i32, y: i32, rng: &mut UnifiedRandom) {
	let skip = any_shimmer(world, x, y)
		|| (active(world, x, y) && tile_type(world, x, y) == CLOUD_IN_A_BOTTLE);
	if skip {
		return;
	}
	place_unchecked_stalactite(world, x, y, rng);
}

/// `WorldGen.PlaceUncheckedStalactite`. The hive parent branch always writes a
/// single tile, so `CheckStalactite` sees the desired style and keeps it.
fn place_unchecked_stalactite(world: &mut World, x: i32, y: i32, rng: &mut UnifiedRandom) {
	let _prefer_small = rng.next_below(2) == 0;
	let variation = rng.next_below(3);

	if solid_tile(world, x, y - 1) && !active(world, x, y) && !active(world, x, y + 1) {
		if tile_type(world, x, y - 1) == HIVE {
			write_stalactite(world, x, y, 162 + variation * 18, 72);
		}
	} else if solid_tile(world, x, y + 1)
		&& !active(world, x, y)
		&& !active(world, x, y - 1)
		&& tile_type(world, x, y + 1) == HIVE
	{
		write_stalactite(world, x, y, 162 + variation * 18, 90);
	}
}

fn write_stalactite(world: &mut World, x: i32, y: i32, frame_x: i32, frame_y: i32) {
	let tile = world.tiles.get_mut(x, y).unwrap();
	tile.active = true;
	tile.tile_type = STALACTITE;
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_frame(x, y, frame_x as i16, frame_y as i16);
}

pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let top = world.main_world_surface as i32;

	for i in 100..max_x - 100 {
		for j in top..max_y - 100 {
			if wall(world, i, j) == HONEY_WALL {
				if world.tiles.get(i, j).is_some_and(|tile| tile.liquid > 0) {
					set_honey(world, i, j);
				}
				if rng.next_below(3) == 0 {
					place_tight(world, i, j, rng);
				}
			}
			if wall(world, i, j) == SPIDER_WALL {
				if let Some(tile) = world.tiles.get_mut(i, j) {
					tile.liquid = 0;
				}
				clear_lava(world, i, j);
			}
			if wall(world, i, j) == SPIDER_WALL && !active(world, i, j) && rng.next_below(10) != 0 {
				let radius = rng.next_range(2, 5);
				let mut solid_found = false;
				'outer: for k in i - radius..=i + radius {
					for l in j - radius..=j + radius {
						if solid_tile(world, k, l) {
							solid_found = true;
							break 'outer;
						}
					}
				}
				if solid_found {
					place_web(world, i, j);
				}
			}
		}
	}
}
