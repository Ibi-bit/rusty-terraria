//! Pass 48: `JungleShrines`.
//!
//! Ports the inline `GenPassNameID.JungleShrines` callback and the type-4 arm
//! of `WorldGen.PlaceTile` that plants its torch. Only the normal-seed branches
//! are reachable: `Skyblock.denyAllGeneration` is false.
//!
//! The structure map starts empty: this pass-only branch has no earlier passes
//! to populate it, and only this pass's own protected rectangles can affect it.
//!
//! `shortcut: prior-pass protected structures are not reconstructed, upgrade
//! when the whole generation chain is ported.`

use super::World;
use crate::utilities::UnifiedRandom;

const JUNGLE_GRASS: u16 = 60;
const MUD: u16 = 59;
const TORCH: u16 = 4;

/// Tiles that make `StructureMap.CanPlace`'s default valid-tile array reject a
/// rectangle (`TileID.Sets.GeneralPlacementTiles`, which defaults to true).
const INVALID_PLACEMENT_TILES: [u16; 28] = [
	225, 41, 481, 43, 482, 44, 483, 226, 203, 112, 25, 70, 151, 21, 31, 696, 467, 12, 665, 639,
	138, 664, 711, 712, 713, 714, 715, 716,
];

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

/// `StructureMap`, reduced to the rectangles JungleShrines observes.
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

	fn add_protected(&mut self, area: Rect) {
		self.protected.push(area);
	}
}

fn active(world: &World, x: i32, y: i32) -> bool {
	world.tiles.get(x, y).is_some_and(|tile| tile.active)
}

fn tile_type_at(world: &World, x: i32, y: i32) -> u16 {
	world.tiles.get(x, y).map_or(0, |tile| tile.tile_type)
}

/// `GenVars.jungleHut` -> the wall its shrine interior gets.
fn shrine_wall(jungle_hut: u16) -> u16 {
	match jungle_hut {
		119 => 23,
		120 => 24,
		158 => 42,
		175 => 45,
		45 => 10,
		_ => 0,
	}
}

/// The type-4 arm of `WorldGen.PlaceTile` with `style = 3`.
///
/// The shrine interior always has a wall, so the wall check short-circuits the
/// neighbour-support branch. A liquid-filled tile rejects the torch.
fn place_torch(world: &mut World, x: i32, y: i32) -> bool {
	if !world.tiles.in_world(x, y, 0) {
		return false;
	}
	let tile = *world.tiles.get(x, y).expect("torch target is in world");
	if tile.liquid > 0 {
		return false;
	}
	let tile = world.tiles.get_mut(x, y).expect("torch target is in world");
	if !tile.active {
		// `tile.Clear(Tile | TilePaint | Slope)`; wall and liquid survive.
		tile.tile_type = 0;
	}
	if tile.wall > 0 {
		tile.active = true;
		tile.tile_type = TORCH;
		true
	} else {
		false
	}
}

/// The `GenPassNameID.JungleShrines` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
	let max_x = world.tiles.width;
	let max_y = world.tiles.height;
	let world_surface = world.main_world_surface;
	let rock_layer = world.main_rock_layer;
	let jungle_hut = world.gen.jungle_hut;

	let mut num = rng.next_range(40, max_x - 40);
	let mut num2 = rng.next_range(((world_surface + rock_layer) as i32) / 2, max_y - 400);
	let mut num3 = f64::from(rng.next_range(7, 12));
	num3 *= f64::from(max_x) / 4200.0;
	let mut num4 = 0;
	let mut structures = Structures::new();
	let mut i = 0;
	while f64::from(i) < num3 {
		let mut flag = true;
		while flag {
			num4 += 1;
			num = rng.next_range(40, max_x / 2 - 40);
			if !world.gen.dungeon_side_right {
				num += max_x / 2;
			}
			num2 = rng.next_range(((world_surface + rock_layer) as i32) / 2, max_y - 400);
			let num5 = rng.next_range(2, 4);
			let num6 = rng.next_range(2, 4);
			let area = Rect::new(num - num5 - 1, num2 - num6 - 1, num5 + 1, num6 + 1);

			if active(world, num, num2) && tile_type_at(world, num, num2) == JUNGLE_GRASS {
				let num7 = 30;
				flag = false;
				let mut j = num - num7;
				while j < num + num7 {
					let mut k = num2 - num7;
					while k < num2 + num7 {
						if active(world, j, k)
							&& matches!(tile_type_at(world, j, k), 225 | 229 | 226 | 119 | 120)
						{
							flag = true;
						}
						if world
							.tiles
							.get(j, k)
							.is_some_and(|tile| tile.wall == 86 || tile.wall == 87)
						{
							flag = true;
						}
						k += 3;
					}
					j += 3;
				}
				if !structures.can_place(world, area, 1) {
					flag = true;
				}
			}

			if !flag {
				let wall = shrine_wall(jungle_hut);
				for l in num - num5 - 1..=num + num5 + 1 {
					for m in num2 - num6 - 1..=num2 + num6 + 1 {
						let tile = world
							.tiles
							.get_mut(l, m)
							.expect("shrine border is in world");
						tile.active = true;
						tile.tile_type = jungle_hut;
						tile.liquid = 0;
						tile.liquid_type = 0;
					}
				}
				for n in num - num5..=num + num5 {
					for m in num2 - num6..=num2 + num6 {
						let tile = world
							.tiles
							.get_mut(n, m)
							.expect("shrine interior is in world");
						tile.active = false;
						tile.wall = wall;
					}
				}

				let mut flag2 = false;
				let mut num9 = 0;
				while !flag2 && num9 < 100 {
					num9 += 1;
					let num10 = rng.next_range(num - num5, num + num5 + 1);
					let num11 = rng.next_range(num2 - num6, num2 + num6 - 2);
					place_torch(world, num10, num11);
					if active(world, num10, num11) && tile_type_at(world, num10, num11) == TORCH {
						flag2 = true;
					}
				}

				for num12 in num - num5 - 1..=num + num5 + 1 {
					for num13 in num2 + num6 - 2..=num2 + num6 {
						world
							.tiles
							.get_mut(num12, num13)
							.expect("shrine floor is in world")
							.active = false;
					}
				}
				for num14 in num - num5 - 1..=num + num5 + 1 {
					for num15 in num2 + num6 - 2..=num2 + num6 - 1 {
						world
							.tiles
							.get_mut(num14, num15)
							.expect("shrine floor is in world")
							.active = false;
					}
				}
				for num16 in num - num5 - 1..=num + num5 + 1 {
					let mut num17 = 4;
					let mut num18 = num2 + num6 + 2;
					while !active(world, num16, num18) && num18 < max_y && num17 > 0 {
						let tile = world
							.tiles
							.get_mut(num16, num18)
							.expect("shrine pillar is in world");
						tile.active = true;
						tile.tile_type = MUD;
						num18 += 1;
						num17 -= 1;
					}
				}

				let mut num5 = num5;
				num5 -= rng.next_range(1, 3);
				let mut num19 = num2 - num6 - 2;
				while num5 > -1 {
					for num20 in num - num5 - 1..=num + num5 + 1 {
						let tile = world
							.tiles
							.get_mut(num20, num19)
							.expect("shrine roof is in world");
						tile.active = true;
						tile.tile_type = jungle_hut;
					}
					num5 -= rng.next_range(1, 3);
					num19 -= 1;
				}

				// `GenVars.JChestX/Y[numJChests]`, consumed by the later
				// ChestsInJungleShrines pass.
				let chest_index = world.gen.num_jungle_chests as usize;
				world.gen.jungle_chest_x[chest_index] = num;
				world.gen.jungle_chest_y[chest_index] = num2;
				world.gen.num_jungle_chests += 1;
				structures.add_protected(area);
				num4 = 0;
			} else if num4 > max_x * 10 {
				i += 1;
				num4 = 0;
				break;
			}
		}
		i += 1;
	}

	// `Main.tileSolid[137] = false` only affects later passes.
}

#[cfg(test)]
mod tests {
	use super::{place_torch, shrine_wall, Rect, Structures};
	use crate::worldgen;

	#[test]
	fn shrine_wall_maps_each_hut_style() {
		assert_eq!(shrine_wall(119), 23);
		assert_eq!(shrine_wall(120), 24);
		assert_eq!(shrine_wall(158), 42);
		assert_eq!(shrine_wall(175), 45);
		assert_eq!(shrine_wall(45), 10);
		assert_eq!(shrine_wall(0), 0);
	}

	#[test]
	fn torch_needs_a_wall_and_dry_tile() {
		let mut world = worldgen::generate_terrain(1_144_809_147, 4200, 1200);
		{
			let tile = world.tiles.get_mut(100, 100).unwrap();
			tile.active = false;
			tile.wall = 23;
			tile.liquid = 0;
		}
		assert!(place_torch(&mut world, 100, 100));
		let tile = world.tiles.get(100, 100).unwrap();
		assert!(tile.active);
		assert_eq!(tile.tile_type, 4);

		world.tiles.get_mut(100, 100).unwrap().wall = 0;
		world.tiles.get_mut(100, 100).unwrap().active = false;
		assert!(!place_torch(&mut world, 100, 100));

		world.tiles.get_mut(100, 100).unwrap().wall = 23;
		world.tiles.get_mut(100, 100).unwrap().liquid = 1;
		assert!(!place_torch(&mut world, 100, 100));
	}

	#[test]
	fn can_place_rejects_invalid_tiles_and_edges() {
		let mut world = worldgen::generate_terrain(1_144_809_147, 4200, 1200);
		let structures = Structures::new();
		let area = Rect::new(200, 200, 4, 4);
		assert!(structures.can_place(&world, area, 1));

		world.tiles.get_mut(199, 199).unwrap().active = true;
		world.tiles.get_mut(199, 199).unwrap().tile_type = 21;
		assert!(!structures.can_place(&world, area, 1));

		assert!(!structures.can_place(&world, Rect::new(0, 0, 4, 4), 1));
	}
}
