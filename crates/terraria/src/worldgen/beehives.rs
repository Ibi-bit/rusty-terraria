//! Pass 47: `Beehives`.
//!
//! Ports the inline `GenPassNameID.Beehives` callback, `HiveBiome`,
//! `HoneyPatchBiome` and the slice of `WorldUtils` shapes/actions they use.
//! Only the normal-seed branches are reachable: `drunkWorldGen`,
//! `remixWorldGen`, `SecretSeed.extraLiquid`, `Skyblock.denyAllGeneration` and
//! the dual-dungeon pass disable are false.
//!
//! The recorded hash covers active/type/wall/liquid, so half-brick and slope
//! are tracked only where `WorldGen.SolidTile` reads them back. The structure
//! map starts empty: this pass-only branch has no earlier passes to populate
//! it, and only this pass's own protected rectangles can affect it.
//!
//! `shortcut: prior-pass protected structures (the Shimmer rectangle) are not
//! reconstructed, upgrade when the whole generation chain is ported.`

use std::collections::HashSet;

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

const HIVE: u16 = 225;
const HONEY_BLOCK: u16 = 229;
const JUNGLE_GRASS: u16 = 60;
const MUD: u16 = 59;
const HIVE_WALL: u16 = 86;

/// Tiles that make `StructureMap.CanPlace`'s default valid-tile array reject a
/// rectangle (`TileID.Sets.GeneralPlacementTiles`, which defaults to true).
const INVALID_PLACEMENT_TILES: [u16; 28] = [
	225, 41, 481, 43, 482, 44, 483, 226, 203, 112, 25, 70, 151, 21, 31, 696, 467, 12, 665, 639,
	138, 664, 711, 712, 713, 714, 715, 716,
];

const BOULDERS: [u16; 10] = [138, 484, 664, 665, 711, 712, 713, 714, 715, 716];

#[derive(Clone, Copy, Debug)]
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

	fn inflate(&mut self, x: i32, y: i32) {
		self.x -= x;
		self.y -= y;
		self.width += x * 2;
		self.height += y * 2;
	}

	/// `Rectangle.Intersects`: touching edges do not count.
	fn intersects(self, other: Self) -> bool {
		other.x < self.x + self.width
			&& self.x < other.x + other.width
			&& other.y < self.y + self.height
			&& self.y < other.y + other.height
	}
}

/// `StructureMap`, reduced to the protected rectangles Beehives can observe.
struct Structures {
	protected: Vec<Rect>,
}

impl Structures {
	fn new() -> Self {
		Self {
			protected: Vec::new(),
		}
	}

	fn can_place(&self, world: &World, area: Rect, padding: i32) -> bool {
		let max_x = world.tiles.width;
		let max_y = world.tiles.height;
		if area.x < 0
			|| area.y < 0
			|| area.x + area.width > max_x - 1
			|| area.y + area.height > max_y - 1
		{
			return false;
		}
		let mut padded = area;
		padded.inflate(padding, padding);
		for protected in &self.protected {
			if padded.intersects(*protected) {
				return false;
			}
		}
		for x in padded.x..padded.x + padded.width {
			for y in padded.y..padded.y + padded.height {
				let Some(tile) = world.tiles.get(x, y) else {
					return false;
				};
				if tile.active && INVALID_PLACEMENT_TILES.contains(&tile.tile_type) {
					return false;
				}
			}
		}
		true
	}

	fn add_protected(&mut self, area: Rect, padding: i32) {
		let mut area = area;
		area.inflate(padding, padding);
		self.protected.push(area);
	}
}

fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& world.is_solid(tile.tile_type)
		&& !SOLID_TOP.get(tile.tile_type as usize).copied().unwrap_or(false)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `GenBase._tiles[x, y].active() && WorldGen.SolidOrSlopedTile(x, y)`.
fn solid_or_sloped(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| {
		tile.active
			&& world.is_solid(tile.tile_type)
			&& !SOLID_TOP.get(tile.tile_type as usize).copied().unwrap_or(false)
			&& !world.tiles.in_active(x, y)
	})
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

/// `Shapes.Circle.Perform`, which never quits on action failure here.
fn circle(ox: i32, oy: i32, horizontal: i32, vertical: i32, f: &mut impl FnMut(i32, i32)) {
	let num = (horizontal + 1) * (horizontal + 1);
	for i in oy - vertical..=oy + vertical {
		let num2 = f64::from(horizontal) / f64::from(vertical) * f64::from(i - oy);
		let num3 = horizontal.min((f64::from(num) - num2 * num2).sqrt() as i32);
		for j in ox - num3..=ox + num3 {
			f(j, i);
		}
	}
}

fn scan_circle(world: &World, ox: i32, oy: i32, radius: i32) -> (i32, i32, i32) {
	let mut solid = 0;
	let mut mud_or_grass = 0;
	let mut grass = 0;
	circle(ox, oy, radius, radius, &mut |x, y| {
		if !solid_or_sloped(world, x, y) {
			return;
		}
		solid += 1;
		let tile_type = world.tiles.get(x, y).expect("scanned tile is in world").tile_type;
		if tile_type == JUNGLE_GRASS || tile_type == MUD {
			mud_or_grass += 1;
			if tile_type == JUNGLE_GRASS {
				grass += 1;
			}
		}
	});
	(solid, mud_or_grass, grass)
}

fn count_solid_circle(world: &World, ox: i32, oy: i32, radius: i32) -> i32 {
	let mut count = 0;
	circle(ox, oy, radius, radius, &mut |x, y| {
		if solid_or_sloped(world, x, y) {
			count += 1;
		}
	});
	count
}

fn too_close_to_important_locations(world: &World, x: i32, y: i32) -> bool {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num = 150;
	for i in (x - num..x + num).step_by(10) {
		if i <= 0 || i > max_x - 1 {
			continue;
		}
		for j in (y - num..y + num).step_by(10) {
			if j <= 0 || j >= max_y {
				continue;
			}
			let tile = world.tiles.get(i, j).expect("scan stays in world");
			if tile.active && tile.tile_type == 226 {
				return true;
			}
			if matches!(tile.wall, 83 | 3 | 87) {
				return true;
			}
		}
	}
	false
}

fn hive_too_close_to_important_locations(world: &World, x: i32, y: i32) -> bool {
	too_close_to_important_locations(world, x, y)
}

fn honey_too_close_to_important_locations(world: &World, x: i32, y: i32) -> bool {
	let max_y = world.tiles.height;
	if y >= max_y - 200 - 30 {
		return true;
	}
	too_close_to_important_locations(world, x, y)
}

fn bad_spot_for_honey_fall(world: &World, x: i32, y: i32) -> bool {
	let center = world.tiles.get(x, y).expect("honey fall is in world");
	let below = world.tiles.get(x, y + 1).expect("honey fall is in world");
	let right = world.tiles.get(x + 1, y).expect("honey fall is in world");
	if center.active && below.active && right.active {
		return !world
			.tiles
			.get(x + 1, y + 1)
			.expect("honey fall is in world")
			.active;
	}
	true
}

fn spot_actually_not_in_hive(world: &World, x: i32, y: i32) -> bool {
	let max_x = world.tiles.width;
	for i in x - 1..=x + 2 {
		for j in y - 1..=y + 2 {
			if i < 10 || i > max_x - 10 {
				return true;
			}
			let tile = world.tiles.get(i, j).expect("hive spot is in world");
			if tile.active && tile.tile_type != HIVE {
				return true;
			}
		}
	}
	false
}

fn create_blocked_honey_cube(world: &mut World, x: i32, y: i32) {
	for i in x - 1..=x + 2 {
		for j in y - 1..=y + 2 {
			let tile = world.tiles.get_mut(i, j).expect("honey cube is in world");
			if i >= x && i <= x + 1 && j >= y && j <= y + 1 {
				tile.active = false;
				tile.liquid = u8::MAX;
				tile.liquid_type = 2;
			} else {
				tile.active = true;
				tile.tile_type = HIVE;
			}
		}
	}
}

fn forbids_sloping(tile_type: u16) -> bool {
	matches!(
		tile_type,
		21 | 26 | 77 | 88 | 235 | 237 | 441 | 467 | 468 | 470 | 475 | 488 | 597
	)
}

fn can_kill_tile(world: &World, x: i32, y: i32) -> bool {
	let (max_x, max_y) = (world.tiles.width, world.tiles.height);
	if x < 0 || y < 0 || x >= max_x || y >= max_y {
		return false;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if !tile.active || tile.wall == 350 {
		return false;
	}
	if y >= 1 {
		if let Some(above) = world.tiles.get(x, y - 1) {
			if above.active {
				if matches!(above.tile_type, 21 | 26 | 72 | 77 | 88 | 467 | 488)
					&& tile.tile_type != above.tile_type
				{
					return false;
				}
			}
		}
	}
	true
}

fn can_pound_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	if matches!(tile.tile_type, 10 | 48 | 137 | 232 | 380 | 387 | 388 | 476 | 484) {
		return false;
	}
	if BOULDERS.contains(&tile.tile_type) {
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
	can_kill_tile(world, x, y)
}

fn pound_tile(world: &mut World, x: i32, y: i32) {
	if !can_pound_tile(world, x, y) {
		return;
	}
	let half = world.tiles.half_brick(x, y);
	world.tiles.set_half_brick(x, y, !half);
}

fn create_dent_for_honey_fall(world: &mut World, x: i32, y: i32, dir: i32) {
	let max_x = world.tiles.width;
	let dir = -dir;
	let y = y + 1;
	let mut x = x;
	let mut num = 0;
	while (num < 4 || solid_tile(world, x, y)) && x > 10 && x < max_x - 10 {
		num += 1;
		x += dir;
		if solid_tile(world, x, y) {
			pound_tile(world, x, y);
			if !active(world, x, y + 1) {
				let tile = world.tiles.get_mut(x, y + 1).expect("dent is in world");
				tile.active = true;
				tile.tile_type = HIVE;
			}
		}
	}
}

fn create_stand_for_larva(world: &mut World, x: f64, y: f64) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let index = world.gen.num_larva;
	world.gen.larva_x[index] = (x as i32).clamp(5, max_x - 5);
	world.gen.larva_y[index] = (y as i32).clamp(5, max_y - 5);
	world.gen.num_larva += 1;
	if world.gen.num_larva >= world.gen.larva_x.len() {
		world.gen.num_larva = world.gen.larva_x.len() - 1;
	}
	let num = x as i32;
	let num2 = y as i32;
	let mut i = num - 1;
	while i <= num + 1 && i > 0 && i < max_x {
		let mut j = num2 - 2;
		while j <= num2 + 1 && j > 0 && j < max_y {
			if j != num2 + 1 {
				world.tiles.get_mut(i, j).expect("larva stand is in world").active = false;
			} else {
				let tile = world.tiles.get_mut(i, j).expect("larva stand is in world");
				tile.active = true;
				tile.tile_type = HIVE;
				world.tiles.set_slope(i, j, 0);
				world.tiles.set_half_brick(i, j, false);
			}
			j += 1;
		}
		i += 1;
	}
}

fn frame_out_all_hive_contents(world: &World, rng: &mut UnifiedRandom, origin: (i32, i32), half: i32) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num = 10.max(origin.0 - half);
	let num2 = (max_x - 10).min(origin.0 + half);
	let num3 = 10.max(origin.1 - half);
	let num4 = (max_y - 10).min(origin.1 + half);
	for i in num..num2 {
		for j in num3..num4 {
			let tile = world.tiles.get(i, j).expect("frame region is in world");
			// `SquareTileFrame` draws no RNG for type 225 during generation.
			if tile.wall == HIVE_WALL {
				// `Framing.WallFrame` with `resetFrame`: wall 86 has no large frame.
				rng.next_range(0, 3);
			}
		}
	}
}

fn create_hive_tunnel(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
) -> (f64, f64) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let num4 = f64::from(rng.next_range(12, 21));
	let mut num = num4;
	let mut num2 = f64::from(rng.next_range(10, 21));
	let mut val_x = f64::from(i);
	let mut val_y = f64::from(j);
	let mut vel_x = f64::from(rng.next_range(-10, 11)) * 0.2;
	let mut vel_y = f64::from(rng.next_range(-10, 11)) * 0.2;
	while num > 0.0 && num2 > 0.0 {
		if val_y > f64::from(max_y - 250) {
			num2 = 0.0;
		}
		num = num4 * (1.0 + f64::from(rng.next_range(-20, 20)) * 0.01);
		num2 -= 1.0;
		let mut num5 = (val_x - num) as i32;
		let mut num6 = (val_x + num) as i32;
		let mut num7 = (val_y - num) as i32;
		let mut num8 = (val_y + num) as i32;
		if num5 < 1 {
			num5 = 1;
		}
		if num6 > max_x - 1 {
			num6 = max_x - 1;
		}
		if num7 < 1 {
			num7 = 1;
		}
		if num8 > max_y - 1 {
			num8 = max_y - 1;
		}
		for k in num5..num6 {
			for l in num7..num8 {
				if !world.tiles.in_world(k, l, 50) {
					num2 = 0.0;
				} else {
					if world.tiles.get(k - 10, l).is_some_and(|t| t.wall == 87) {
						num2 = 0.0;
					}
					if world.tiles.get(k + 10, l).is_some_and(|t| t.wall == 87) {
						num2 = 0.0;
					}
					if world.tiles.get(k, l - 10).is_some_and(|t| t.wall == 87) {
						num2 = 0.0;
					}
					if world.tiles.get(k, l + 10).is_some_and(|t| t.wall == 87) {
						num2 = 0.0;
					}
				}
				if f64::from(l) < world.main_world_surface
					&& world.tiles.get(k, l - 5).is_some_and(|t| t.wall == 0)
				{
					num2 = 0.0;
				}
				let num9 = (f64::from(k) - val_x).abs();
				let num10 = (f64::from(l) - val_y).abs();
				let num11 = (num9 * num9 + num10 * num10).sqrt();
				let first = num4 * 0.4 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.005);
				if num11 < first {
					if rng.next_range(0, 3) == 0 {
						world.tiles.get_mut(k, l).expect("tunnel is in world").liquid = u8::MAX;
					}
					let tile = world.tiles.get_mut(k, l).expect("tunnel is in world");
					tile.liquid_type = 2;
					tile.wall = HIVE_WALL;
					tile.active = false;
					world.tiles.set_half_brick(k, l, false);
					world.tiles.set_slope(k, l, 0);
				} else {
					let second =
						num4 * 0.75 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.005);
					if num11 < second {
						let tile = world.tiles.get_mut(k, l).expect("tunnel is in world");
						tile.liquid = 0;
						if tile.wall != HIVE_WALL && tile.wall != 244 {
							tile.active = true;
							world.tiles.set_half_brick(k, l, false);
							world.tiles.set_slope(k, l, 0);
							let tile = world.tiles.get_mut(k, l).expect("tunnel is in world");
							tile.tile_type = HIVE;
						}
					}
				}
				let third = num4 * 0.6 * (1.0 + f64::from(rng.next_range(-10, 11)) * 0.005);
				if num11 < third {
					world.tiles.get_mut(k, l).expect("tunnel is in world").wall = HIVE_WALL;
				}
			}
		}
		val_x += vel_x;
		val_y += vel_y;
		num2 -= 1.0;
		vel_y += f64::from(rng.next_range(-10, 11)) * 0.05;
		vel_x += f64::from(rng.next_range(-10, 11)) * 0.05;
	}
	(val_x, val_y)
}

fn hive_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	origin: (i32, i32),
	structures: &mut Structures,
) -> bool {
	if !structures.can_place(world, Rect::new(origin.0 - 50, origin.1 - 50, 100, 100), 0) {
		return false;
	}
	if hive_too_close_to_important_locations(world, origin.0, origin.1) {
		return false;
	}
	let (solid, mud_or_grass, grass) = scan_circle(world, origin.0, origin.1, 15);
	if f64::from(mud_or_grass) / f64::from(solid) < 0.75 || grass < 2 {
		return false;
	}

	let mut positions = Vec::new();
	let mut val_x = f64::from(origin.0);
	let mut val_y = f64::from(origin.1);
	let num2 = rng.next_range(2, 5);
	for _ in 0..num2 {
		let mut next_x = val_x;
		let mut next_y = val_y;
		let num3 = rng.next_range(2, 5);
		for _ in 0..num3 {
			// All tunnels in one cluster start from the same point.
			let (x, y) = create_hive_tunnel(world, rng, val_x as i32, val_y as i32);
			next_x = x;
			next_y = y;
		}
		val_x = next_x;
		val_y = next_y;
		positions.push((val_x as i32, val_y as i32));
	}

	frame_out_all_hive_contents(world, rng, origin, 50);

	for &(start_x, y) in &positions {
		let mut num4 = start_x;
		let mut num5 = 1;
		if rng.next_range(0, 2) == 0 {
			num5 = -1;
		}
		let mut flag = false;
		while world.tiles.in_world(num4, y, 10) && bad_spot_for_honey_fall(world, num4, y) {
			num4 += num5;
			if (num4 - start_x).abs() > 50 {
				flag = true;
				break;
			}
		}
		if !flag {
			num4 += num5;
			if !spot_actually_not_in_hive(world, num4, y) {
				create_blocked_honey_cube(world, num4, y);
				create_dent_for_honey_fall(world, num4, y, num5);
			}
		}
	}

	create_stand_for_larva(world, val_x, val_y);
	structures.add_protected(Rect::new(origin.0 - 50, origin.1 - 50, 100, 100), 5);
	true
}

fn set_tile(world: &mut World, x: i32, y: i32, tile_type: u16) {
	let tile = world.tiles.get_mut(x, y).expect("set tile is in world");
	tile.active = false;
	tile.tile_type = 0;
	tile.wall = 0;
	tile.liquid = 0;
	tile.liquid_type = 0;
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	let tile = world.tiles.get_mut(x, y).expect("set tile is in world");
	tile.active = true;
	tile.tile_type = tile_type;
	// `SetTile(..., setSelfFrames: true)` frames the tile and its neighbours;
	// types 59/229 are not frame-important, so framing changes no hashed state.
}

fn clear_tile(world: &mut World, x: i32, y: i32) {
	let tile = world.tiles.get_mut(x, y).expect("clear tile is in world");
	tile.active = false;
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_in_active(x, y, false);
}

fn set_honey_liquid(world: &mut World, x: i32, y: i32) {
	let tile = world.tiles.get_mut(x, y).expect("liquid tile is in world");
	tile.liquid_type = 2;
	tile.liquid = u8::MAX;
}

fn shutter_blotches(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	data: &mut Vec<(i32, i32)>,
	origin: (i32, i32),
) {
	let _ = rng.next_double();
	if rng.next_double() < 0.3 {
		let num = rng.next_range(1 - 2, 1);
		let num2 = rng.next_range(0, 2);
		let num3 = rng.next_range(1 - 2, 1);
		let num4 = rng.next_range(0, 2);
		for i in num..=num2 {
			for j in num3..=num4 {
				honey_patch_blotch_unit(world, data, origin, x + i, y + j);
			}
		}
	} else {
		honey_patch_blotch_unit(world, data, origin, x, y);
	}
}

fn honey_patch_blotch_unit(
	world: &mut World,
	data: &mut Vec<(i32, i32)>,
	origin: (i32, i32),
	x: i32,
	y: i32,
) {
	if !solid_or_sloped(world, x, y) {
		return;
	}
	clear_tile(world, x, y);
	if x >= origin.0 - 6 && x <= origin.0 + 6 && y >= origin.1 && y <= origin.1 + 3 {
		data.push((x - origin.0, y - origin.1));
		set_honey_liquid(world, x, y);
	}
}

fn honey_patch_place(
	world: &mut World,
	rng: &mut UnifiedRandom,
	origin: (i32, i32),
	structures: &mut Structures,
) -> bool {
	if active(world, origin.0, origin.1) && solid_tile(world, origin.0, origin.1) {
		return false;
	}
	let max_y = world.tiles.height;
	let mut result = None;
	for i in 0..80 {
		let y = origin.1 + i;
		if y >= max_y {
			break;
		}
		if world.tiles.in_world(origin.0, y, 10)
			&& active(world, origin.0, y)
			&& world
				.tiles
				.get(origin.0, y)
				.is_some_and(|tile| world.is_solid(tile.tile_type))
		{
			result = Some((origin.0, y));
			break;
		}
	}
	let Some((rx, mut ry)) = result else {
		return false;
	};
	ry += 2;
	let (solid, mud_or_grass, grass) = scan_circle(world, rx, ry, 15);
	if f64::from(mud_or_grass) / f64::from(solid) < 0.75 || grass < 2 {
		return false;
	}
	if count_solid_circle(world, rx, ry, 8) < 20 {
		return false;
	}
	if !structures.can_place(world, Rect::new(rx - 8, ry - 8, 16, 16), 0) {
		return false;
	}
	if honey_too_close_to_important_locations(world, rx, ry) {
		return false;
	}

	circle(rx, ry, 8, 8, &mut |x, y| {
		let distance = ((f64::from(x - rx)).powi(2) + (f64::from(y - ry)).powi(2)).sqrt();
		let threshold = (0.0f64).max(1.0f64.min(distance / 10.0));
		if rng.next_double() > threshold && solid_or_sloped(world, x, y) {
			set_tile(world, x, y, HONEY_BLOCK);
		}
	});

	let mut data: Vec<(i32, i32)> = Vec::new();
	circle(rx, ry, 4, 3, &mut |x, y| {
		shutter_blotches(world, rng, x, y, &mut data, (rx, ry));
	});

	let set: HashSet<(i32, i32)> = data.iter().copied().collect();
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
	let outline_origin_y = ry + 1;
	for &(dx, dy) in &data {
		let mut boundary = false;
		for &(ox, oy) in &offsets {
			if !set.contains(&(dx + ox, dy + oy)) {
				boundary = true;
				break;
			}
		}
		if !boundary {
			continue;
		}
		let x = dx + rx;
		let y = dy + outline_origin_y;
		if !active(world, x, y)
			&& x >= rx - 6
			&& x <= rx + 6
			&& y >= outline_origin_y + 1
			&& y <= outline_origin_y + 3
		{
			set_tile(world, x, y, MUD);
		}
	}

	for &(dx, dy) in &data {
		let base_x = dx + rx;
		let base_y = dy + ry;
		for i in -1..=1 {
			for j in -1..=1 {
				let x = base_x + i;
				let y = base_y + j;
				if y < ry {
					continue;
				}
				if solid_or_sloped(world, x, y) {
					continue;
				}
				if world.tiles.get(x, y).is_some_and(|tile| {
					tile.liquid > 0 && tile.liquid_type == 2
				}) {
					continue;
				}
				set_tile(world, x, y, HONEY_BLOCK);
			}
		}
	}

	structures.add_protected(Rect::new(rx - 8, ry - 8, 16, 16), 0);
	true
}

/// The `GenPassNameID.Beehives` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut structures = Structures::new();

	let num = f64::from(max_x) / 4200.0;
	let mut num2 = 1.0 + f64::from(rng.next_range((5.0 * num) as i32, (8.0 * num) as i32));
	let mut num3 = 10000;
	while num2 > 0.0 && num3 > 0 {
		num3 -= 1;
		let top = ((world.main_world_surface + world.main_rock_layer) as i32) >> 1;
		let origin = (
			rng.next_range(20, max_x - 20),
			rng.next_range(top, max_y - 300),
		);
		if hive_place(world, rng, origin, &mut structures) {
			num2 -= 1.0;
			let num6 = rng.next_range(0, 5);
			let mut num7 = 0;
			let mut num8 = 10000;
			while num7 < num6 && num8 > 0 {
				let num9 = rng.next_double() * 60.0 + 30.0;
				let num10 = rng.next_double() * 6.2831854820251465;
				let num11 = (num10.cos() * num9) as i32 + origin.0;
				let y = (num10.sin() * num9) as i32 + origin.1;
				num8 -= 1;
				if num11 > 50
					&& num11 < max_x - 50
					&& honey_patch_place(world, rng, (num11, y), &mut structures)
				{
					num7 += 1;
				}
			}
		}
	}
}
