//! Pass 76: `Traps` (recorded as `/tmp/wg77-v2-a.trtl`).
//!
//! Ports the normal-seed branch of `GenPassNameID.Traps`, `WorldGen.placeTrap`
//! and `WorldGen.PlaceSandTrap`, plus the `PlaceTile`/`KillTile` paths they
//! reach. `noTrapsWorldGen`, `getGoodWorldGen`, `starGame`, `skyblockWorldGen`,
//! `remixWorldGen`, `drunkWorldGen`, `notTheBees`, `tenthAnniversaryWorldGen`,
//! `dontStarveWorldGen` and `SecretSeed.actuallyNoTrapsForRealIMeanIt` are off.
//!
//! `Main.tileSolid[379]` is false for the whole pass. Wire and actuator bits do
//! not appear in the TRTL hash; wires placed by this pass are tracked so the
//! sand-trap wire guard matches (pre-existing wires are assumed absent).

use super::World;
use crate::utilities::UnifiedRandom;

const PRESSURE_PLATE: u16 = 135;
const EXPLOSIVES: u16 = 137;
const BOULDER: u16 = 138;
const SAND: u16 = 53;
const HARDENED_SAND: u16 = 397;
const SANDSTONE: u16 = 396;
const EXPLOSIVES_TILE: u16 = 141;
const GEYSER_TRAP: u16 = 443;
const BOULDER_PET: u16 = 716;

/// `WorldGen.beachDistance`.
const BEACH_DISTANCE: i32 = 380;
/// `Main.UnderworldLayer`.
fn underworld_layer(world: &World) -> i32 {
	world.tiles.height - 200
}

/// `Main.tileSolid` at the start of `Traps`: earlier passes left these types
/// non-solid (and `Traps` clears 379 itself).
fn is_solid(world: &World, tile_type: u16) -> bool {
	match tile_type {
		56 | 162 | 190 | 192 | 225 | 232 | 379 | 484 | 659 => false,
		_ => world.is_solid(tile_type),
	}
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
	matches!(
		tile_type,
		138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
	)
}

/// `TileID.Sets.BasicChest`.
fn basic_chest(tile_type: u16) -> bool {
	matches!(tile_type, 21 | 467)
}

/// `TileID.Sets.BasicChestFake`.
fn basic_chest_fake(tile_type: u16) -> bool {
	matches!(tile_type, 441 | 468)
}

/// `TileID.Sets.Paintings`.
fn painting(tile_type: u16) -> bool {
	matches!(tile_type, 240 | 241 | 242 | 245 | 246)
}

/// `TileID.Sets.Ore`.
fn ore(tile_type: u16) -> bool {
	matches!(
		tile_type,
		7 | 166
			| 6
			| 167
			| 9
			| 168
			| 8
			| 169
			| 22
			| 204
			| 37
			| 58
			| 107
			| 221
			| 108
			| 222
			| 111
			| 223
			| 211
	)
}

/// `Main.tileTable`.
fn table(tile_type: u16) -> bool {
	matches!(tile_type, 19)
}

/// `Main.tileSolidTop`.
fn solid_top(tile_type: u16) -> bool {
	crate::world::tile_traits::SOLID_TOP
		.get(tile_type as usize)
		.copied()
		.unwrap_or(false)
}

/// `TileID.Sets.Platforms`.
fn platform(tile_type: u16) -> bool {
	matches!(tile_type, 19 | 427 | 435..=439)
}

/// `WorldGen.InWorld`.
fn in_world(world: &World, x: i32, y: i32, pad: i32) -> bool {
	world.tiles.in_world(x, y, pad)
}

/// `WorldGen.SolidTile`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	tile.active
		&& is_solid(world, tile.tile_type)
		&& !solid_top(tile.tile_type)
		&& !world.tiles.half_brick(x, y)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.SolidTile2`.
fn solid_tile2(world: &World, x: i32, y: i32) -> bool {
	let Some(tile) = world.tiles.get(x, y) else {
		return false;
	};
	tile.active
		&& is_solid(world, tile.tile_type)
		&& world.tiles.slope(x, y) == 0
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.PlatformProperTopFrame`.
fn platform_proper_top_frame(frame_x: i16) -> bool {
	let num = i32::from(frame_x) / 18;
	(0..=7).contains(&num) || (12..=16).contains(&num) || (25..=26).contains(&num)
}

/// `Tile.topSlope()`.
fn top_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 1 | 2)
}

/// `Tile.bottomSlope()`.
fn bottom_slope(world: &World, x: i32, y: i32) -> bool {
	matches!(world.tiles.slope(x, y), 3 | 4)
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, x: i32, y: i32) -> bool {
	if !in_world(world, x, y, 0) {
		return true;
	}
	let Some(tile) = world.tiles.get(x, y) else {
		return true;
	};
	tile.active
		&& (is_solid(world, tile.tile_type) || solid_top(tile.tile_type))
		&& (!top_slope(world, x, y)
			|| (platform(tile.tile_type) && platform_proper_top_frame(world.tiles.frame_x(x, y))))
		&& !world.tiles.half_brick(x, y)
		&& !world.tiles.in_active(x, y)
}

/// `WorldGen.InWorld(x, y, 3)`.
fn place_trap_can_continue(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.wall != 350)
}

/// `WorldGen.oceanDepths`.
fn ocean_depths(world: &World, x: i32, y: i32) -> bool {
	let ocean_level = (world.main_world_surface + world.main_rock_layer) / 2.0 + 40.0;
	if f64::from(y) > ocean_level {
		return false;
	}
	x < BEACH_DISTANCE || x > world.tiles.width - BEACH_DISTANCE
}

/// `WorldGen.IsTileNearby`.
fn is_tile_nearby(world: &World, x: i32, y: i32, tile_type: u16, distance: i32) -> bool {
	let step = if tile_type == 235 { 3 } else { 1 };
	let mut i = x - distance;
	while i <= x + distance {
		for j in y - distance..=y + distance {
			if in_world(world, i, j, 0)
				&& world
					.tiles
					.get(i, j)
					.is_some_and(|tile| tile.active && tile.tile_type == tile_type)
			{
				return true;
			}
		}
		i += step;
	}
	false
}

/// `WorldGen.AreAnyTilesInSetNearby` with `TileID.Sets.Boulders`.
fn boulders_nearby(world: &World, x: i32, y: i32, distance: i32) -> bool {
	for i in x - distance..=x + distance {
		for j in y - distance..=y + distance {
			if in_world(world, i, j, 0)
				&& world
					.tiles
					.get(i, j)
					.is_some_and(|tile| tile.active && is_boulder(tile.tile_type))
			{
				return true;
			}
		}
	}
	false
}

/// `Main.wallDungeon`.
fn wall_dungeon(wall: u16) -> bool {
	matches!(wall, 7 | 8 | 9 | 94 | 95 | 96 | 97 | 98 | 99)
}

/// `WorldGen.closeEnoughToDungeonToSpawnGhoulder`.
fn close_enough_to_dungeon(world: &World, x: i32, y: i32) -> bool {
	let half = world.tiles.width / 2;
	if !world.gen.dungeon_side_right && x > half {
		return false;
	}
	if world.gen.dungeon_side_right && x < half {
		return false;
	}
	let num = 1000;
	let mut i = x - num;
	while i <= x + num {
		let mut j = y - num;
		while j <= y + num {
			if in_world(world, i, j, 0)
				&& world
					.tiles
					.get(i, j)
					.is_some_and(|tile| wall_dungeon(tile.wall))
			{
				return true;
			}
			j += 10;
		}
		i += 10;
	}
	false
}

/// `WorldGen.closeEnoughToSpidersToSpawnSpiderBoulder`.
fn close_enough_to_spiders(world: &World, x: i32, y: i32) -> bool {
	let num = 80;
	let mut i = x - num;
	while i <= x + num {
		let mut j = y - num;
		while j <= y + num {
			if in_world(world, i, j, 0) && world.tiles.get(i, j).is_some_and(|tile| tile.wall == 62)
			{
				return true;
			}
			j += 3;
		}
		i += 3;
	}
	false
}

/// `WorldGen.closeEnoughToLavaToSpawnLavaBoulder`.
fn close_enough_to_lava(world: &World, x: i32, y: i32) -> bool {
	let num = 60;
	let mut i = x - num;
	while i <= x + num {
		let mut j = y - num;
		while j <= y + num {
			if in_world(world, i, j, 0)
				&& world
					.tiles
					.get(i, j)
					.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 1)
			{
				return true;
			}
			j += 3;
		}
		i += 3;
	}
	false
}

/// `WorldGen.CanGeneratePressurePlateAt`.
fn can_generate_pressure_plate_at(world: &World, x: i32, y: i32) -> bool {
	if !in_world(world, x, y, 3) {
		return false;
	}
	if !solid_tile_allow_bottom_slope(world, x, y + 1) {
		return false;
	}
	let Some(tile) = world.tiles.get(x, y + 1) else {
		return false;
	};
	if is_boulder(tile.tile_type) {
		return false;
	}
	if tile.wall == 350 {
		return false;
	}
	true
}

/// `WorldGen.Place1x1` for type 135.
fn place_1x1(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
	if !in_world(world, x, y, 2) {
		return;
	}
	if solid_tile2(world, x, y + 1) && !world.tiles.get(x, y).is_some_and(|tile| tile.active) {
		let tile = world.tiles.get_mut(x, y).expect("place1x1 target");
		tile.active = true;
		tile.tile_type = tile_type;
		world
			.tiles
			.set_frame(x, y, world.tiles.frame_x(x, y), (style * 18) as i16);
	}
}

/// `WorldGen.Place2x2`.
fn place_2x2(world: &mut World, x: i32, y: i32, tile_type: u16, style: i32) {
	let width = world.tiles.width;
	let height = world.tiles.height;
	if x < 5 || x > width - 5 || y < 5 || y > height - 5 {
		return;
	}
	for i in x - 1..x + 1 {
		for j in y - 1..y + 1 {
			if world.tiles.get(i, j).is_some_and(|tile| tile.active) {
				return;
			}
		}
		let Some(below) = world.tiles.get(i, y + 1) else {
			return;
		};
		if !below.active
			|| world.tiles.in_active(i, y + 1)
			|| (!solid_tile2(world, i, y + 1) && !table(below.tile_type))
		{
			return;
		}
	}
	let left = x - 1;
	let top = y - 1;
	for k in 0..2 {
		for l in 0..2 {
			let tx = left + k;
			let ty = top + l;
			if let Some(tile) = world.tiles.get_mut(tx, ty) {
				tile.active = true;
				tile.tile_type = tile_type;
			}
			world
				.tiles
				.set_frame(tx, ty, (k * 18) as i16, (style * 36 + l * 18) as i16);
		}
	}
}

/// `WorldGen.Check1x1` for types 135/141.
fn check_1x1(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32, tile_type: u16) {
	if !solid_tile_allow_bottom_slope(world, x, y + 1) {
		kill_tile(world, rng, x, y);
		return;
	}
	if tile_type == 624 {
		return;
	}
	if world
		.tiles
		.get(x, y + 1)
		.is_some_and(|tile| is_boulder(tile.tile_type))
	{
		kill_tile(world, rng, x, y);
	}
}

/// `WorldGen.Check2x2` for boulders.
fn check_2x2(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, tile_type: u16) {
	let Some(tile) = world.tiles.get(i, j).copied() else {
		return;
	};
	let mut flag = false;
	let mut num = 0;
	let mut num2 = -(i32::from(world.tiles.frame_x(i, j)) / 18);
	if num2 < -1 {
		num2 += 2;
		num = 36;
	}
	let left = num2 + i;
	let num3 = 36;
	let mut num4 = i32::from(world.tiles.frame_y(i, j));
	let mut num5 = 0;
	while num4 >= num3 {
		num4 -= num3;
		num5 += 1;
	}
	let top = j - num4 / 18;
	for k in left..left + 2 {
		for l in top..top + 2 {
			let ok = world.tiles.get(k, l).is_some_and(|t| {
				t.active
					&& t.tile_type == tile_type
					&& i32::from(world.tiles.frame_x(k, l)) == (k - left) * 18 + num
					&& i32::from(world.tiles.frame_y(k, l)) == (l - top) * 18 + num5 * num3
			});
			if !ok {
				flag = true;
			}
		}
	}
	if is_boulder(tile_type) {
		let above_left = world.tiles.get(left, top - 1).map_or(0, |t| t.tile_type);
		let above_right = world
			.tiles
			.get(left + 1, top - 1)
			.map_or(0, |t| t.tile_type);
		if !basic_chest(above_left)
			&& !basic_chest(above_right)
			&& above_left != 88
			&& above_right != 88
			&& !basic_chest_fake(above_left)
			&& !basic_chest_fake(above_right)
			&& above_left != 470
			&& above_right != 470
			&& above_left != 475
			&& above_right != 475
			&& !solid_tile_allow_bottom_slope(world, left, top + 2)
			&& !solid_tile_allow_bottom_slope(world, left + 1, top + 2)
		{
			flag = true;
		}
	}
	if !flag {
		return;
	}
	for num12 in left..left + 2 {
		for num13 in top..top + 2 {
			if world
				.tiles
				.get(num12, num13)
				.is_some_and(|t| t.active && t.tile_type == tile_type)
			{
				kill_tile(world, rng, num12, num13);
			}
		}
	}
}

/// `WorldGen.CheckSuper` for a 2x1 sand trap (`type == 443`).
fn check_super(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, tile_type: u16) {
	let Some(tile) = world.tiles.get(i, j).copied() else {
		return;
	};
	if !tile.active || tile.tile_type != tile_type {
		return;
	}
	let width = 2;
	let frame_x = i32::from(world.tiles.frame_x(i, j));
	let left = i - frame_x % 36 / 18;
	let style = frame_x / 36;
	let mut flag = false;
	for k in 0..width {
		let ok = world.tiles.get(left + k, j).is_some_and(|t| {
			t.active
				&& t.tile_type == tile_type
				&& i32::from(world.tiles.frame_x(left + k, j)) == 18 * k + 36 * style
				&& world.tiles.frame_y(left + k, j) == 0
		});
		if !ok {
			flag = true;
		}
		if !solid_tile(world, left + k, j + 1) {
			flag = true;
		}
	}
	if !flag {
		return;
	}
	for k in 0..width {
		if world
			.tiles
			.get(left + k, j)
			.is_some_and(|t| t.active && t.tile_type == tile_type)
		{
			kill_tile(world, rng, left + k, j);
		}
	}
}

/// `WorldGen.TileFrame` for the frame-important tiles this pass touches.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	if i <= 5 || j <= 5 || i >= world.tiles.width - 5 || j >= world.tiles.height - 5 {
		return;
	}
	let Some(tile) = world.tiles.get(i, j).copied() else {
		return;
	};
	if !tile.active {
		world.tiles.set_half_brick(i, j, false);
		world.tiles.set_slope(i, j, 0);
		return;
	}
	match tile.tile_type {
		PRESSURE_PLATE | EXPLOSIVES_TILE => check_1x1(world, rng, i, j, tile.tile_type),
		138 | 664 | 711 | 712 | 713 | 714 | 715 | 716 => {
			check_2x2(world, rng, i, j, tile.tile_type);
		}
		GEYSER_TRAP => check_super(world, rng, i, j, tile.tile_type),
		_ => {}
	}
}

/// `WorldGen.SquareTileFrame`.
fn square_tile_frame(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
	tile_frame(world, rng, i - 1, j - 1);
	tile_frame(world, rng, i - 1, j);
	tile_frame(world, rng, i - 1, j + 1);
	tile_frame(world, rng, i, j - 1);
	tile_frame(world, rng, i, j);
	tile_frame(world, rng, i, j + 1);
	tile_frame(world, rng, i + 1, j - 1);
	tile_frame(world, rng, i + 1, j);
	tile_frame(world, rng, i + 1, j + 1);
}

/// `WorldGen.KillTile_GetTileDustAmount` with `fail == false`.
fn dust_amount(tile_type: u16) -> i32 {
	match tile_type {
		654 | 630 | 631 => 0,
		231 => 6,
		481..=483 => 3,
		541 => 1,
		549 => 2,
		125
		| 138
		| 172
		| 287
		| 300..=308
		| 354
		| 355
		| 373
		| 374
		| 375
		| 376
		| 461
		| 484
		| 499
		| 564
		| 565
		| 593
		| 594
		| 617
		| 664
		| 665
		| 699
		| 709
		| 711..=716 => 0,
		534 | 536 | 539 | 625 | 627 => 5,
		184 => 5,
		_ => 10,
	}
}

/// The `genRand` draws inside `WorldGen.KillTile_MakeTileDust`.
fn dust_draw(world: &World, rng: &mut UnifiedRandom, x: i32, y: i32, tile_type: u16) {
	match tile_type {
		583..=589 => {
			rng.next_below(10);
		}
		633 => {
			rng.next_below(6);
		}
		634 => {
			rng.next_below(10);
			rng.next_below(12);
		}
		641 | 370 | 171 | 204 | 478 | 2 | 477 | 243 | 244 | 58 | 76 | 77 | 684 | 37 | 32 | 23
		| 24 | 661 | 27 | 34 | 42 | 109 | 492 => {
			rng.next_below(2);
		}
		352 | 231 | 238 => {
			rng.next_below(3);
		}
		25 | 31 | 696 => {
			if !(matches!(tile_type, 31 | 696) && world.tiles.frame_x(x, y) >= 36) {
				rng.next_below(2);
			}
		}
		26 | 695 => {
			if world.tiles.frame_x(x, y) < 54 {
				rng.next_below(2);
			}
		}
		385 => {
			rng.next_range(68, 71);
		}
		35 => {
			if world.tiles.frame_x(x, y) < 36 {
				rng.next_below(2);
			}
		}
		254 => {
			let frame_x = i32::from(world.tiles.frame_x(x, y));
			if frame_x < 72 {
			} else if frame_x < 108 {
				rng.next_below(3);
			} else if frame_x < 144 {
				rng.next_below(2);
			} else {
				rng.next_below(4);
			}
		}
		314 => {
			rng.next_range(-2, 3);
			rng.next_range(-2, 3);
			rng.next_range(0, 51);
		}
		_ => {}
	}
}

/// `WorldGen.KillTile` during world generation (no items, no effects).
fn kill_tile(world: &mut World, rng: &mut UnifiedRandom, x: i32, y: i32) {
	let Some(tile) = world.tiles.get(x, y).copied() else {
		return;
	};
	if !tile.active {
		return;
	}
	let old_type = tile.tile_type;
	let frame_x = world.tiles.frame_x(x, y);
	let frame_y = world.tiles.frame_y(x, y);
	let amount = dust_amount(tile.tile_type);
	for _ in 0..amount {
		dust_draw(world, rng, x, y, tile.tile_type);
	}
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
		tile.tile_type = 0;
	}
	world.tiles.set_half_brick(x, y, false);
	world.tiles.set_frame(x, y, -1, -1);
	world.tiles.set_in_active(x, y, false);
	// `TileFrame` runs `CheckOrb` for these 2x2 objects and destroys the
	// partner half once one half is gone.
	if matches!(old_type, 12 | 28 | 31 | 639 | 696) {
		let left = x - i32::from(frame_x.rem_euclid(36) / 18 != 0);
		let top = y - i32::from(frame_y.rem_euclid(36) / 18 != 0);
		for dx in 0..2 {
			for dy in 0..2 {
				let (nx, ny) = (left + dx, top + dy);
				if (nx, ny) != (x, y)
					&& world
						.tiles
						.get(nx, ny)
						.is_some_and(|t| t.active && t.tile_type == old_type)
				{
					kill_tile(world, rng, nx, ny);
				}
			}
		}
	} else if old_type == 187 {
		for dx in -4..=4 {
			for dy in -4..=4 {
				let (nx, ny) = (x + dx, y + dy);
				if (nx, ny) != (x, y)
					&& world
						.tiles
						.get(nx, ny)
						.is_some_and(|t| t.active && t.tile_type == old_type)
				{
					kill_tile(world, rng, nx, ny);
				}
			}
		}
	}
	for dx in -1..=1 {
		for dy in -1..=1 {
			check_stalactite(world, rng, x + dx, y + dy);
			if world
				.tiles
				.get(x + dx, y + dy)
				.is_some_and(|t| t.active && t.tile_type == 28)
			{
				check_pot(world, rng, x + dx, y + dy);
			}
			if world
				.tiles
				.get(x + dx, y + dy)
				.is_some_and(|t| t.active && t.tile_type == 484)
			{
				check_rolling_cactus(world, rng, x + dx, y + dy, 484);
			}
		}
	}
	square_tile_frame(world, rng, x, y);
}

/// `WorldGen.Check2x2` for the rolling-cactus form.
fn check_rolling_cactus(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	j: i32,
	tile_type: u16,
) {
	let Some(tile) = world.tiles.get(x, j) else {
		return;
	};
	if !tile.active || tile.tile_type != tile_type {
		return;
	}
	let fx = i32::from(world.tiles.frame_x(x, j));
	let mut num2 = fx / 18 * -1;
	let mut num = 0;
	if num2 < -1 {
		num2 += 2;
		num = 36;
	}
	let origin_x = num2 + x;
	let frame_y = i32::from(world.tiles.frame_y(x, j));
	let mut num4 = frame_y;
	let mut num5 = 0;
	while num4 >= 36 {
		num4 -= 36;
		num5 += 1;
	}
	let origin_y = j - num4 / 18;
	let mut invalid = false;
	for k in origin_x..origin_x + 2 {
		for l in origin_y..origin_y + 2 {
			let valid = world.tiles.get(k, l).is_some_and(|t| {
				t.active
					&& t.tile_type == tile_type
					&& i32::from(world.tiles.frame_x(k, l)) == (k - origin_x) * 18 + num
					&& i32::from(world.tiles.frame_y(k, l)) == (l - origin_y) * 18 + num5 * 36
			});
			if !valid {
				invalid = true;
			}
		}
		let below = world.tiles.get(k, origin_y + 2);
		let supported =
			below.is_some_and(|t| t.active && (is_solid(world, t.tile_type) || table(t.tile_type)));
		if !supported || world.tiles.half_brick(k, origin_y + 2) {
			invalid = true;
		}
	}
	if invalid {
		for k in origin_x..origin_x + 2 {
			for l in origin_y..origin_y + 2 {
				if world
					.tiles
					.get(k, l)
					.is_some_and(|t| t.active && t.tile_type == tile_type)
				{
					kill_tile(world, rng, k, l);
				}
			}
		}
	}
}

/// `WorldGen.CheckPot` for ordinary pots.
fn check_pot(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
	let Some(tile) = world.tiles.get(x, j) else {
		return;
	};
	if !tile.active || tile.tile_type != 28 {
		return;
	}
	let mut num = i32::from(world.tiles.frame_x(x, j)) / 18;
	while num > 1 {
		num -= 2;
	}
	let origin_x = x - num;
	let mut num3 = i32::from(world.tiles.frame_y(x, j)) / 18;
	let mut num4 = 0;
	while num3 > 1 {
		num3 -= 2;
		num4 += 1;
	}
	let origin_y = j - num3;
	let mut invalid = false;
	for k in origin_x..origin_x + 2 {
		for l in origin_y..origin_y + 2 {
			let Some(t) = world.tiles.get(k, l) else {
				invalid = true;
				continue;
			};
			let mut num5 = i32::from(world.tiles.frame_x(k, l)) / 18;
			while num5 > 1 {
				num5 -= 2;
			}
			if !t.active
				|| t.tile_type != 28
				|| num5 != k - origin_x
				|| i32::from(world.tiles.frame_y(k, l)) != (l - origin_y) * 18 + num4 * 36
			{
				invalid = true;
			}
		}
		if !solid_tile2(world, k, origin_y + 2) {
			invalid = true;
		}
	}
	if invalid {
		for k in origin_x..origin_x + 2 {
			for l in origin_y..origin_y + 2 {
				if world
					.tiles
					.get(k, l)
					.is_some_and(|t| t.active && t.tile_type == 28)
				{
					kill_tile(world, rng, k, l);
				}
			}
		}
	}
}

/// `WorldGen.CheckStalactite` for the two-tile forms this pass can disturb.
fn check_stalactite(world: &mut World, rng: &mut UnifiedRandom, x: i32, j: i32) {
	let Some(tile) = world.tiles.get(x, j) else {
		return;
	};
	if !tile.active || tile.tile_type != 165 {
		return;
	}
	let frame_y = world.tiles.frame_y(x, j);
	if frame_y == 72 {
		let supported = world
			.tiles
			.get(x, j - 1)
			.is_some_and(|t| t.active && is_solid(world, t.tile_type));
		if !supported {
			kill_tile(world, rng, x, j);
		}
		return;
	}
	if frame_y == 90 {
		let supported = world
			.tiles
			.get(x, j + 1)
			.is_some_and(|t| t.active && is_solid(world, t.tile_type));
		if !supported {
			kill_tile(world, rng, x, j);
		}
		return;
	}
	let base = if frame_y == 54 { j - 1 } else { j };
	if frame_y != 36 && frame_y != 54 {
		return;
	}
	let Some(lower) = world.tiles.get(x, base) else {
		return;
	};
	let Some(upper) = world.tiles.get(x, base + 1) else {
		return;
	};
	let supported = world
		.tiles
		.get(x, base + 2)
		.is_some_and(|t| t.active && is_solid(world, t.tile_type));
	let valid = supported
		&& lower.active
		&& upper.active
		&& lower.tile_type == upper.tile_type
		&& world.tiles.frame_x(x, base) == world.tiles.frame_x(x, base + 1);
	if !valid {
		if world
			.tiles
			.get(x, base)
			.is_some_and(|t| t.active && t.tile_type == 165)
		{
			kill_tile(world, rng, x, base);
		}
		if world
			.tiles
			.get(x, base + 1)
			.is_some_and(|t| t.active && t.tile_type == 165)
		{
			kill_tile(world, rng, x, base + 1);
		}
	}
}

/// `WorldGen.PlaceTile` for the types this pass places.
fn place_tile(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x: i32,
	y: i32,
	tile_type: u16,
	forced: bool,
	style: i32,
) -> bool {
	if !in_world(world, x, y, 0) {
		return false;
	}
	let target = *world.tiles.get(x, y).expect("PlaceTile target");
	if target.active && target.tile_type == 488 {
		return false;
	}
	let empty = !target.active;
	if !(forced || empty || !is_solid(world, tile_type)) {
		return false;
	}
	if !target.active {
		let tile = world.tiles.get_mut(x, y).expect("PlaceTile target");
		tile.tile_type = 0;
		tile.active = false;
		world.tiles.set_frame(x, y, 0, 0);
		world.tiles.set_slope(x, y, 0);
		world.tiles.set_half_brick(x, y, false);
	} else if !crate::placement::is_frame_important(target.tile_type) {
		world.tiles.set_half_brick(x, y, false);
		world.tiles.set_frame(x, y, 0, 0);
	}
	match tile_type {
		PRESSURE_PLATE => {
			place_1x1(world, x, y, tile_type, style);
			square_tile_frame(world, rng, x, y);
		}
		EXPLOSIVES => {
			let tile = world.tiles.get_mut(x, y).expect("PlaceTile target");
			tile.active = true;
			tile.tile_type = tile_type;
			world.tiles.set_frame(x, y, 0, (18 * style) as i16);
			square_tile_frame(world, rng, x, y);
		}
		138 | 664 | 711 | 712 | 713 | 714 | 715 | 716 => {
			place_2x2(world, x, y, tile_type, 0);
			square_tile_frame(world, rng, x, y);
		}
		_ => {
			let tile = world.tiles.get_mut(x, y).expect("PlaceTile target");
			tile.active = true;
			tile.tile_type = tile_type;
		}
	}
	world
		.tiles
		.get(x, y)
		.is_some_and(|tile| tile.active && tile.tile_type == tile_type)
}

/// `WorldGen.PlaceSandTrap`.
fn place_sand_trap(
	world: &mut World,
	rng: &mut UnifiedRandom,
	i: i32,
	j: i32,
	wires: &mut std::collections::HashSet<(i32, i32)>,
) -> bool {
	let num = 6;
	let num2 = 4;
	let num3 = 25;
	let mut k = j;
	while !world.tiles.get(i, k).is_some_and(|tile| tile.active) && k < underworld_layer(world) {
		k += 1;
	}
	if k >= underworld_layer(world) {
		return false;
	}
	let support = *world.tiles.get(i, k).expect("sand trap support");
	if !is_solid(world, support.tile_type) || world.tiles.half_brick(i, k) || top_slope(world, i, k)
	{
		return false;
	}
	if !matches!(support.tile_type, SAND | HARDENED_SAND | SANDSTONE)
		|| (support.wall != 216 && support.wall != 187)
	{
		return false;
	}
	k -= 1;
	let mut num4 = -1;
	let num5 = rng.next_range(6, 12);
	let num6 = rng.next_range(6, 14);
	for l in i - num3..=i + num3 {
		for m in k - num3..k + num3 {
			if wires.contains(&(l, m)) {
				return false;
			}
			let Some(tile) = world.tiles.get(l, m) else {
				continue;
			};
			if basic_chest(tile.tile_type)
				|| painting(tile.tile_type)
				|| matches!(tile.tile_type, 10 | 19 | 15 | 219 | 314)
			{
				return false;
			}
		}
	}
	for n in i - 2..=i + 2 {
		for num7 in k + 1..=k + 3 {
			let Some(tile) = world.tiles.get(n, num7) else {
				return false;
			};
			if !tile.active || !is_solid(world, tile.tile_type) {
				return false;
			}
		}
	}
	if world
		.tiles
		.get(i, k + 1)
		.is_some_and(|tile| tile.tile_type == 162)
	{
		return false;
	}
	for num8 in (k - 29..=k).rev() {
		if world.tiles.get(i, num8).is_some_and(|tile| tile.active) {
			if world
				.tiles
				.get(i, num8)
				.is_some_and(|tile| tile.tile_type == SANDSTONE)
			{
				num4 = num8;
				break;
			}
			return false;
		}
	}
	if num4 <= -1 {
		return false;
	}
	if k - num4 < num6 + num2 {
		return false;
	}
	let mut num9 = 0;
	let num10 = (k + num4) / 2;
	for num11 in i - num5..=i + num5 {
		if world
			.tiles
			.get(num11, num10)
			.is_some_and(|tile| tile.active && is_solid(world, tile.tile_type))
		{
			return false;
		}
		for num12 in num4 - num6..=num4 {
			if let Some(tile) = world.tiles.get(num11, num12) {
				if tile.active {
					if ore(tile.tile_type) || tile.tile_type == 404 {
						return false;
					}
					if is_solid(world, tile.tile_type) {
						num9 += 1;
					}
				}
			}
		}
	}
	let num13 = f64::from((num5 * 2 + 1) * (num6 + 1)) * 0.75;
	if f64::from(num9) < num13 {
		return false;
	}
	for num14 in i - num5 - 1..=i + num5 + 1 {
		for num15 in num4 - num6..=num4 {
			let flag = world
				.tiles
				.get(num14, num15)
				.is_some_and(|tile| tile.active && is_solid(world, tile.tile_type));
			if num15 == num4 {
				world.tiles.set_slope(num14, num15, 0);
				world.tiles.set_half_brick(num14, num15, false);
				if !flag {
					let tile = world.tiles.get_mut(num14, num15).expect("sand trap cell");
					tile.active = true;
					tile.tile_type = SANDSTONE;
				}
			} else if num15 == num4 - num6 {
				clear_tile(world, num14, num15);
				let above_solid = world
					.tiles
					.get(num14, num15 - 1)
					.is_some_and(|t| t.active && is_solid(world, t.tile_type));
				let tile = world.tiles.get_mut(num14, num15).expect("sand trap cell");
				tile.active = true;
				tile.tile_type = if flag && above_solid {
					HARDENED_SAND
				} else {
					SANDSTONE
				};
			} else if num14 == i - num5 - 1 || num14 == i + num5 + 1 {
				if !flag {
					clear_tile(world, num14, num15);
					let tile = world.tiles.get_mut(num14, num15).expect("sand trap cell");
					tile.active = true;
					tile.tile_type = SANDSTONE;
				} else {
					world.tiles.set_slope(num14, num15, 0);
					world.tiles.set_half_brick(num14, num15, false);
				}
			} else {
				clear_tile(world, num14, num15);
				let tile = world.tiles.get_mut(num14, num15).expect("sand trap cell");
				tile.active = true;
				tile.tile_type = SAND;
			}
		}
	}
	let mut num16 = (f64::from(num4) - f64::from(num6) * 0.666) as i32;
	while f64::from(num16) <= f64::from(num4) - f64::from(num6) * 0.333 {
		let left = i - num5 - 2;
		if f64::from(num16) < f64::from(num4) - f64::from(num6) * 0.4 {
			if bottom_slope(world, left, num16) {
				world.tiles.set_slope(left, num16, 0);
			}
		} else if f64::from(num16) > f64::from(num4) - f64::from(num6) * 0.6 {
			if top_slope(world, left, num16) {
				world.tiles.set_slope(left, num16, 0);
			}
			world.tiles.set_half_brick(left, num16, false);
		} else {
			world.tiles.set_half_brick(left, num16, false);
			world.tiles.set_slope(left, num16, 0);
		}
		if !world
			.tiles
			.get(left, num16)
			.is_some_and(|tile| tile.active && is_solid(world, tile.tile_type))
		{
			let tile = world.tiles.get_mut(left, num16).expect("sand trap edge");
			tile.active = true;
			tile.tile_type = SANDSTONE;
		}
		let right = i + num5 + 2;
		if !world
			.tiles
			.get(right, num16)
			.is_some_and(|tile| tile.active && is_solid(world, tile.tile_type))
		{
			let tile = world.tiles.get_mut(right, num16).expect("sand trap edge");
			tile.active = true;
			tile.tile_type = SANDSTONE;
		}
		num16 += 1;
	}
	for num17 in num4 - num6..=num4 {
		for x in [i - num5 - 2, i - num5 - 1, i - num5 + 1, i - num5 + 2] {
			world.tiles.set_slope(x, num17, 0);
			world.tiles.set_half_brick(x, num17, false);
		}
	}
	for num18 in i - num5 - 1..i + num5 + 1 {
		let num19 = k - num6 - 1;
		if bottom_slope(world, num18, num19) {
			world.tiles.set_slope(num18, num19, 0);
		}
		world.tiles.set_half_brick(num18, num19, false);
	}
	for x in [i - 2, i - 1, i + 1, i + 2] {
		kill_tile(world, rng, x, k);
	}
	place_tile(world, rng, i, k, PRESSURE_PLATE, false, 7);
	for num20 in i - num5..=i + num5 {
		let mut num21 = k;
		let left = f64::from(i) - f64::from(num5) * 0.8;
		let right = f64::from(i) + f64::from(num5) * 0.8;
		if f64::from(num20) < left || f64::from(num20) > right {
			num21 = k - 3;
		} else if f64::from(num20) < f64::from(i) - f64::from(num5) * 0.6
			|| f64::from(num20) > f64::from(i) + f64::from(num5) * 0.6
		{
			num21 = k - 2;
		} else if f64::from(num20) < f64::from(i) - f64::from(num5) * 0.4
			|| f64::from(num20) > f64::from(i) + f64::from(num5) * 0.4
		{
			num21 = k - 1;
		}
		for num22 in num4..=k {
			if num20 == i && num22 <= k {
				wires.insert((i, num22));
			}
			if world
				.tiles
				.get(num20, num22)
				.is_some_and(|tile| tile.active && is_solid(world, tile.tile_type))
			{
				if num22 < num4 + num - 4 {
					wires.insert((num20, num22));
				} else if num22 < num21 {
					kill_tile(world, rng, num20, num22);
				}
			}
		}
	}
	true
}

/// `Tile.ClearTile()`: keeps type and frame data.
fn clear_tile(world: &mut World, x: i32, y: i32) {
	world.tiles.set_slope(x, y, 0);
	world.tiles.set_half_brick(x, y, false);
	if let Some(tile) = world.tiles.get_mut(x, y) {
		tile.active = false;
	}
	world.tiles.set_in_active(x, y, false);
}

/// The `GenPassNameID.Traps` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let mut boulder_pets_placed = 0;
	let mut wires = std::collections::HashSet::new();

	let mut num = f64::from(max_x) * 0.05;
	let num2 = 1150;
	let mut i = 0;
	while f64::from(i) < num {
		for j in 0..num2 {
			let mut num5 = rng.next_range(200, max_x - 200);
			let mut num6 = rng.next_range(world.main_world_surface as i32, max_y - 210);
			while ocean_depths(world, num5, num6) {
				num5 = rng.next_range(200, max_x - 200);
				num6 = rng.next_range(world.main_world_surface as i32, max_y - 210);
			}
			if world
				.tiles
				.get(num5, num6)
				.is_some_and(|tile| tile.wall == 0)
				&& place_trap(world, rng, num5, num6, &mut boulder_pets_placed)
			{
				break;
			}
		}
		i += 1;
	}

	num = f64::from(max_x) * 0.003;
	let mut l = 0;
	while f64::from(l) < num {
		for _ in 0..20000 {
			let num7 = rng.next_range(
				(f64::from(max_x) * 0.15) as i32,
				(f64::from(max_x) * 0.85) as i32,
			);
			let num8 = rng.next_range(world.main_world_surface as i32 + 20, max_y - 210);
			if world
				.tiles
				.get(num7, num8)
				.is_some_and(|tile| tile.wall == 187)
				&& place_sand_trap(world, rng, num7, num8, &mut wires)
			{
				break;
			}
		}
		l += 1;
	}
}

/// `WorldGen.placeTrap` for the normal-seed branch.
fn place_trap(
	world: &mut World,
	rng: &mut UnifiedRandom,
	x2: i32,
	y2: i32,
	boulder_pets_placed: &mut i32,
) -> bool {
	let mut tile_type = -1;
	if !place_trap_can_continue(world, x2, y2) {
		return false;
	}
	let shimmer_distance = ((f64::from(x2) - world.gen.shimmer_x).powi(2)
		+ (f64::from(y2) - world.gen.shimmer_y).powi(2))
	.sqrt();
	if shimmer_distance < 100.0 {
		return false;
	}
	let mut flag = false;
	let mut flag2 = false;
	let mut num = y2;
	while !solid_tile(world, x2, num) {
		num += 1;
		if num > world.tiles.height - 10 {
			return false;
		}
		if !place_trap_can_continue(world, x2, num) {
			return false;
		}
		if num >= world.tiles.height - 300 {
			flag2 = true;
		}
	}
	num -= 1;
	if is_tile_nearby(world, x2, num, 70, 20) {
		return false;
	}
	let anchor = *world.tiles.get(x2, num).expect("placeTrap anchor");
	if anchor.wall == 87 || anchor.wall == 350 {
		return false;
	}
	if anchor.liquid > 0 && anchor.liquid_type == 1 {
		flag = true;
	}

	if tile_type == -1 && rng.next_below(20) == 0 {
		tile_type = 2;
	} else if tile_type == -1 && num > world.gen.lava_line + 30 && rng.next_below(6) != 0 {
		tile_type = 3;
	} else if tile_type == -1 {
		tile_type = rng.next_below(2);
	}
	if !in_world(world, x2, num, 3) {
		return false;
	}
	if flag && tile_type != 3 {
		return false;
	}
	if flag2 && tile_type != 3 {
		return false;
	}
	for (dx, dy) in [
		(0, 0),
		(-1, 0),
		(1, 0),
		(0, -1),
		(-1, -1),
		(1, -1),
		(0, -2),
		(-1, -2),
		(1, -2),
	] {
		if world
			.tiles
			.get(x2 + dx, num + dy)
			.is_some_and(|tile| tile.active && !world.tiles.in_active(x2 + dx, num + dy))
		{
			return false;
		}
	}
	if world
		.tiles
		.get(x2, num + 1)
		.is_some_and(|tile| tile.active && (tile.tile_type == 48 || tile.tile_type == 232))
	{
		return false;
	}
	if !can_generate_pressure_plate_at(world, x2, num) {
		return false;
	}
	if tile_type == 1 {
		for i in x2 - 3..=x2 + 3 {
			for j in num - 3..=num + 3 {
				if world
					.tiles
					.get(i, j)
					.is_some_and(|tile| tile.active && matches!(tile.tile_type, 147 | 161))
				{
					tile_type = 0;
				}
			}
		}
	}

	match tile_type {
		0 => {
			let mut num11 = num - rng.next_below(3);
			let mut num10 = x2;
			while !solid_tile(world, num10, num11)
				&& !world
					.tiles
					.get(num10, num11)
					.is_some_and(|tile| tile.active && matches!(tile.tile_type, 481 | 482 | 483))
			{
				num10 -= 1;
				if num10 < 0 || !place_trap_can_continue(world, num10, num11) {
					return false;
				}
			}
			let num12 = num10;
			num10 = x2;
			while !solid_tile(world, num10, num11)
				&& !world
					.tiles
					.get(num10, num11)
					.is_some_and(|tile| tile.active && matches!(tile.tile_type, 481 | 482 | 483))
			{
				num10 += 1;
				if num10 >= world.tiles.width || !place_trap_can_continue(world, num10, num11) {
					return false;
				}
			}
			let num13 = num10;
			let num14 = x2 - num12;
			let num15 = num13 - x2;
			let mut flag3 = false;
			let mut flag4 = false;
			if num14 > 5 && num14 < 50 {
				flag3 = true;
			}
			if num15 > 5 && num15 < 50 {
				flag4 = true;
			}
			if flag3 && !solid_tile(world, num12, num11 + 1) {
				flag3 = false;
			}
			if flag4 && !solid_tile(world, num13, num11 + 1) {
				flag4 = false;
			}
			if flag3
				&& ((world
					.tiles
					.get(num12, num11)
					.is_some_and(|tile| tile.active && matches!(tile.tile_type, 10 | 48)))
					|| world
						.tiles
						.get(num12, num11 + 1)
						.is_some_and(|tile| tile.active && matches!(tile.tile_type, 10 | 48)))
			{
				flag3 = false;
			}
			if flag4
				&& ((world
					.tiles
					.get(num13, num11)
					.is_some_and(|tile| tile.active && matches!(tile.tile_type, 10 | 48)))
					|| world
						.tiles
						.get(num13, num11 + 1)
						.is_some_and(|tile| tile.active && matches!(tile.tile_type, 10 | 48)))
			{
				flag4 = false;
			}
			let mut num16 = 0;
			if flag3 && flag4 {
				num16 = 1;
				num10 = num12;
				if rng.next_below(2) == 0 {
					num10 = num13;
					num16 = -1;
				}
			} else if flag4 {
				num10 = num13;
				num16 = -1;
			} else {
				if !flag3 {
					return false;
				}
				num10 = num12;
				num16 = 1;
			}
			if world
				.tiles
				.get(num10, num11)
				.is_some_and(|tile| tile.tile_type == 190)
			{
				return false;
			}
			if world
				.tiles
				.get(num10, num11)
				.is_some_and(|tile| tile.wall == 350)
			{
				return false;
			}
			if world.tiles.get(x2, num).is_some_and(|tile| tile.wall > 0) {
				place_tile(world, rng, x2, num, PRESSURE_PLATE, true, 2);
			} else {
				let style = rng.next_range(2, 4);
				place_tile(world, rng, x2, num, PRESSURE_PLATE, true, style);
			}
			kill_tile(world, rng, num10, num11);
			place_tile(world, rng, num10, num11, EXPLOSIVES, true, 0);
			if num16 == 1 {
				let fx = world.tiles.frame_x(num10, num11) + 18;
				let fy = world.tiles.frame_y(num10, num11);
				world.tiles.set_frame(num10, num11, fx, fy);
			}
			let mut num18 = x2;
			let mut num19 = num;
			while num18 != num10 || num19 != num11 {
				if num18 > num10 {
					num18 -= 1;
				}
				if num18 < num10 {
					num18 += 1;
				}
				if num19 > num11 {
					num19 -= 1;
				}
				if num19 < num11 {
					num19 += 1;
				}
			}
			true
		}
		1 => {
			let mut num20 = match world.tiles.width {
				w if w <= 4200 => 2,
				w if w <= 6400 => 4,
				_ => 6,
			};
			let mut num21 = x2 + rng.next_range(-1, 2);
			let mut num22 = num - 8;
			let mut flag5 = true;
			while flag5 {
				let mut flag6 = true;
				let mut num23 = 0;
				for num24 in num21 - 2..=num21 + 3 {
					for num25 in num22..=num22 + 3 {
						if !solid_tile(world, num24, num25) {
							flag6 = false;
						}
						if !place_trap_can_continue(world, num24, num25) {
							return false;
						}
						if let Some(tile2) = world.tiles.get(num24, num25) {
							if tile2.active {
								if tile2.tile_type == 226
									|| matches!(tile2.tile_type, 41 | 43 | 44 | 677 | 678 | 679)
								{
									return false;
								}
								if world.tiles.in_active(num24, num25)
									|| is_boulder(tile2.tile_type)
								{
									return false;
								}
								if matches!(tile2.tile_type, 0 | 1 | 59) {
									num23 += 1;
								}
							}
						}
					}
				}
				num22 -= 1;
				if f64::from(num22) < world.main_world_surface {
					return false;
				}
				if flag6 && num23 > 2 {
					flag5 = false;
				}
			}
			if num - num22 <= 5 || num - num22 >= 40 {
				return false;
			}
			if is_tile_nearby(world, num21, num22, 21, 4)
				|| is_tile_nearby(world, num21, num22, 467, 4)
			{
				return false;
			}
			if boulders_nearby(world, num21, num22, 10) {
				return false;
			}
			for num26 in num21..=num21 + 1 {
				for num27 in num22..=num {
					if world
						.tiles
						.get(num26, num27)
						.is_some_and(|tile| tile.tile_type != 379)
					{
						kill_tile(world, rng, num26, num27);
					}
				}
			}
			for num28 in num21 - 2..=num21 + 3 {
				for num29 in num22 - 2..=num22 + 3 {
					if solid_tile(world, num28, num29) {
						if let Some(tile) = world.tiles.get_mut(num28, num29) {
							tile.tile_type = 1;
						}
					}
				}
			}
			place_tile(world, rng, x2, num, PRESSURE_PLATE, true, 7);
			place_tile(world, rng, num21, num22 + 2, 1, false, 0);
			place_tile(world, rng, num21 + 1, num22 + 2, 1, false, 0);
			let mut num30 = BOULDER;
			let max_value = 7;
			let max_value2 = 2;
			let max_value3 = 3;
			let max_value4 = 6;
			if rng.next_below(max_value2) == 0 && close_enough_to_spiders(world, num21, num22) {
				num30 = 714;
			} else if rng.next_below(max_value4) == 0
				&& close_enough_to_dungeon(world, num21, num22)
			{
				num30 = 715;
			} else if rng.next_below(max_value3) == 0 && close_enough_to_lava(world, num21, num22) {
				num30 = 713;
			} else if rng.next_below(25) == 0 {
				num30 = 711;
			} else if rng.next_below(20) == 0 {
				num30 = 664;
			}
			if num30 == BOULDER && *boulder_pets_placed < num20 {
				*boulder_pets_placed += 1;
				num30 = BOULDER_PET;
			}
			place_tile(world, rng, num21 + 1, num22 + 1, num30, false, 0);
			num22 += 2;
			for num31 in 0..2 {
				for num32 in 0..3 {
					let num33 = num21 + num31;
					let num34 = num22 + num32;
					place_tile(world, rng, num33, num34, 1, false, 0);
				}
			}
			true
		}
		2 => {
			let num4 = rng.next_range(4, 7);
			let mut num5 = x2 + rng.next_range(-1, 2);
			let mut num6 = num;
			for _ in 0..num4 {
				num6 += 1;
				if !in_world(world, num5, num6, 5)
					|| !solid_tile(world, num5, num6)
					|| !place_trap_can_continue(world, num5, num6)
				{
					return false;
				}
			}
			for n in num5 - 2..=num5 + 2 {
				for num7 in num6 - 2..=num6 + 2 {
					if !in_world(world, n, num7, 0)
						|| !solid_tile(world, n, num7)
						|| !place_trap_can_continue(world, n, num7)
					{
						return false;
					}
				}
			}
			kill_tile(world, rng, num5, num6);
			if let Some(tile) = world.tiles.get_mut(num5, num6) {
				tile.active = true;
				tile.tile_type = EXPLOSIVES_TILE;
			}
			world
				.tiles
				.set_frame(num5, num6, 0, (18 * rng.next_below(2)) as i16);
			let style = rng.next_range(2, 4);
			place_tile(world, rng, x2, num, PRESSURE_PLATE, true, style);
			// C# `case 2` falls through the switch to `return false`.
			false
		}
		3 => {
			if world.tiles.get(x2 + 1, num).is_some_and(|tile| tile.active) {
				return false;
			}
			if world
				.tiles
				.get(x2, num)
				.is_some_and(|tile| tile.liquid > 0 && tile.liquid_type != 1)
			{
				return false;
			}
			if !place_trap_can_continue(world, x2, num) {
				return false;
			}
			for k in x2..=x2 + 1 {
				let num2 = num + 1;
				if !in_world(world, k, num2, 5)
					|| !solid_tile(world, k, num2)
					|| !place_trap_can_continue(world, k, num2)
				{
					return false;
				}
			}
			let num3 = rng.next_below(2);
			for l in 0..2 {
				let tile = world.tiles.get_mut(x2 + l, num).expect("sand trap");
				tile.active = true;
				tile.tile_type = GEYSER_TRAP;
				world
					.tiles
					.set_frame(x2 + l, num, (18 * l + 36 * num3) as i16, 0);
			}
			true
		}
		_ => false,
	}
}
