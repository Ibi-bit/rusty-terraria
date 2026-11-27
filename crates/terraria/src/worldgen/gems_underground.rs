//! Pass 93 (the 94th executed pass): `ExposedGemsUnderground`.
//!
//! Ports the normal-seed `GenPassNameID.ExposedGemsUnderground` callback:
//! two `Main.maxTilesX`-long loops that `PlaceTile` gem trees (`178`) with
//! style `0`-`5` or `6`, plus the type-178 arm of `PlaceTile`/`TileFrame`.
//!
//! `Skyblock.denyAllGeneration` is false, so both loops run. The first loop's
//! candidates are always inside the world (`20 .. maxTilesX - 20`); the second
//! loop has no `InWorld` guard but its wider box stays inside too.
//!
//! `Main.tileSolid` has been mutated by earlier passes. At this point `56`,
//! `162`, `232`, `481`-`483` and `659` are non-solid and `484` follows
//! `World::solid_484`.

use super::World;
use crate::utilities::UnifiedRandom;

/// `Main.tileSolid[type]` as left by the passes before this one.
fn tile_solid(world: &World, tile_type: u16) -> bool {
    if tile_type == 484 {
        world.solid_484
    } else if matches!(tile_type, 56 | 162 | 232 | 481 | 482 | 483 | 659) {
        false
    } else {
        crate::world::tile_traits::is_solid(tile_type)
    }
}

/// `Main.wallDungeon`: walls `7`, `8`, `9` and `94`-`99`.
fn wall_dungeon(wall: u16) -> bool {
    matches!(wall, 7 | 8 | 9 | 94..=99)
}

/// `Tile.anyLava()`.
fn any_lava(tile: &crate::world::Tile) -> bool {
    tile.liquid > 0 && tile.liquid_type == 1
}

/// `TileID.Sets.Boulders`.
fn is_boulder(tile_type: u16) -> bool {
    matches!(
        tile_type,
        138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
    )
}

/// `TileID.Sets.Platforms`.
fn is_platform(tile_type: u16) -> bool {
    matches!(tile_type, 19 | 427 | 435 | 436 | 437 | 438 | 439)
}

/// `Main.tileSolidTop[type]`.
fn solid_top(tile_type: u16) -> bool {
    crate::world::tile_traits::SOLID_TOP
        .get(tile_type as usize)
        .copied()
        .unwrap_or(false)
}

/// `WorldGen.SolidTile`: a full solid block.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    let tile = world
        .tiles
        .get(x, y)
        .expect("solid-tile lookup stays inside the world");
    tile.active
        && tile_solid(world, tile.tile_type)
        && !solid_top(tile.tile_type)
        && !world.tiles.half_brick(x, y)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.in_active(x, y)
}

/// `Tile.topSlope()`.
fn top_slope(slope: u8) -> bool {
    matches!(slope, 1 | 2)
}

/// `Tile.bottomSlope()`.
fn bottom_slope(slope: u8) -> bool {
    matches!(slope, 3 | 4)
}

/// `Tile.leftSlope()`.
fn left_slope(slope: u8) -> bool {
    matches!(slope, 2 | 4)
}

/// `Tile.rightSlope()`.
fn right_slope(slope: u8) -> bool {
    matches!(slope, 1 | 3)
}

/// `TileObjectData.PlatformFrameWidth()`, a one-tile platform is 18 wide.
fn platform_proper_top_frame(frame_x: i16) -> bool {
    let num = i32::from(frame_x) / 18;
    if (num < 0 || num > 7) && (num < 12 || num > 16) {
        if num >= 25 {
            return num <= 26;
        }
        return false;
    }
    true
}

/// `WorldGen.SolidTileAllowTopSlope`.
fn solid_tile_allow_top_slope(world: &World, i: i32, j: i32) -> bool {
    let tile = world
        .tiles
        .get(i, j)
        .expect("anchor lookup stays inside the world");
    tile.active
        && (tile_solid(world, tile.tile_type) || tile.tile_type == 380)
        && ((!is_platform(tile.tile_type) && !bottom_slope(world.tiles.slope(i, j)))
            || (is_platform(tile.tile_type) && world.tiles.half_brick(i, j)))
        && !world.tiles.in_active(i, j)
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_tile_allow_bottom_slope(world: &World, i: i32, j: i32) -> bool {
    let tile = world
        .tiles
        .get(i, j)
        .expect("anchor lookup stays inside the world");
    tile.active
        && (tile_solid(world, tile.tile_type) || solid_top(tile.tile_type))
        && (!top_slope(world.tiles.slope(i, j))
            || (is_platform(tile.tile_type)
                && platform_proper_top_frame(world.tiles.frame_x(i, j))))
        && !world.tiles.half_brick(i, j)
        && !world.tiles.in_active(i, j)
}

/// `WorldGen.SolidTileAllowLeftSlope`.
fn solid_tile_allow_left_slope(world: &World, i: i32, j: i32) -> bool {
    let tile = world
        .tiles
        .get(i, j)
        .expect("anchor lookup stays inside the world");
    tile.active
        && tile_solid(world, tile.tile_type)
        && !world.tiles.half_brick(i, j)
        && !right_slope(world.tiles.slope(i, j))
        && !is_platform(tile.tile_type)
        && !world.tiles.in_active(i, j)
}

/// `WorldGen.SolidTileAllowRightSlope`.
fn solid_tile_allow_right_slope(world: &World, i: i32, j: i32) -> bool {
    let tile = world
        .tiles
        .get(i, j)
        .expect("anchor lookup stays inside the world");
    tile.active
        && tile_solid(world, tile.tile_type)
        && !world.tiles.half_brick(i, j)
        && !left_slope(world.tiles.slope(i, j))
        && !is_platform(tile.tile_type)
        && !world.tiles.in_active(i, j)
}

/// `WorldGen.ValidAnchorForMultiDirectionalTile`.
fn valid_anchor(world: &World, x: i32, y: i32, direction: u8) -> bool {
    let tile = world
        .tiles
        .get(x, y)
        .expect("anchor lookup stays inside the world");
    if !tile.active || is_boulder(tile.tile_type) || tile.tile_type == 10 {
        return false;
    }
    match direction {
        0 => solid_tile_allow_top_slope(world, x, y),
        1 => solid_tile_allow_bottom_slope(world, x, y),
        2 => solid_tile_allow_left_slope(world, x, y),
        3 => solid_tile_allow_right_slope(world, x, y),
        _ => false,
    }
}

/// `WorldGen.CheckAndAdjustMultiDirectionalTile`, returning the frame
/// direction instead of the C# `out` parameter.
fn check_and_adjust_multi_directional(world: &World, i: i32, j: i32) -> Option<u8> {
    if !world.tiles.in_world(i, j, 2) {
        return None;
    }
    let mut num = -1i32; // bottom
    let mut num2 = -1i32; // top
    let mut num3 = -1i32; // left
    let mut num4 = -1i32; // right
    if valid_anchor(world, i, j - 1, 0) {
        num2 = i32::from(world.tiles.get(i, j - 1).unwrap().tile_type);
    }
    if valid_anchor(world, i, j + 1, 1) {
        num = i32::from(world.tiles.get(i, j + 1).unwrap().tile_type);
    }
    if valid_anchor(world, i - 1, j, 2) {
        num3 = i32::from(world.tiles.get(i - 1, j).unwrap().tile_type);
    }
    if valid_anchor(world, i + 1, j, 3) {
        num4 = i32::from(world.tiles.get(i + 1, j).unwrap().tile_type);
    }
    if num >= 0 && tile_solid(world, num as u16) && !solid_top(num as u16) {
        return Some(0);
    }
    if num3 >= 0 && tile_solid(world, num3 as u16) && !solid_top(num3 as u16) {
        return Some(2);
    }
    if num4 >= 0 && tile_solid(world, num4 as u16) && !solid_top(num4 as u16) {
        return Some(3);
    }
    if num2 >= 0 && tile_solid(world, num2 as u16) && !solid_top(num2 as u16) {
        return Some(1);
    }
    None
}

/// `WorldGen.KillTile(i, j)` for a gem tree that lost its anchor during
/// generation: no drops, then the normal clear and reframe.
fn kill_tile_178(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    world.tiles.get_mut(i, j).expect("kill inside world").active = false;
    world.tiles.set_half_brick(i, j, false);
    world.tiles.set_frame(i, j, -1, -1);
    world.tiles.set_in_active(i, j, false);
    world.tiles.get_mut(i, j).unwrap().tile_type = 0;
    square_tile_frame(world, rng, i, j, true);
}

/// `WorldGen.TileFrame(i, j, resetFrame)` for the tiles this pass touches.
fn tile_frame(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, reset_frame: bool) {
    let width = world.tiles.width;
    let height = world.tiles.height;
    if i <= 5 || j <= 5 || i >= width - 5 || j >= height - 5 {
        return;
    }
    if !world
        .tiles
        .get(i, j)
        .expect("tile frame inside world")
        .active
    {
        world.tiles.set_half_brick(i, j, false);
        world.tiles.set_slope(i, j, 0);
        return;
    }
    let tile_type = world.tiles.get(i, j).unwrap().tile_type;
    if tile_type == 178 {
        tile_frame_important_178(world, rng, i, j, reset_frame);
    }
    // Non-frame-important tiles skip cosmetic framing while `generatingWorld`.
}

/// The `case 178` arm of `WorldGen.TileFrameImportant`.
fn tile_frame_important_178(
    world: &mut World,
    rng: &mut UnifiedRandom,
    i: i32,
    j: i32,
    reset_frame: bool,
) {
    let frame_y = world.tiles.frame_y(i, j);
    let Some(direction) = check_and_adjust_multi_directional(world, i, j) else {
        kill_tile_178(world, rng, i, j);
        return;
    };
    let num21 = if reset_frame {
        rng.next_below(3) * 18
    } else {
        i32::from(frame_y) % 54
    };
    let num22 = match direction {
        0 if frame_y < 0 || frame_y > 36 => Some(0),
        1 if frame_y < 54 || frame_y > 90 => Some(54),
        2 if frame_y < 108 || frame_y > 144 => Some(108),
        3 if frame_y < 162 || frame_y > 198 => Some(162),
        _ => None,
    };
    if let Some(base) = num22 {
        let frame_x = world.tiles.frame_x(i, j);
        world.tiles.set_frame(i, j, frame_x, (base + num21) as i16);
    }
}

/// `WorldGen.SquareTileFrame(i, j, resetFrame)`.
fn square_tile_frame(
    world: &mut World,
    rng: &mut UnifiedRandom,
    i: i32,
    j: i32,
    reset_frame: bool,
) {
    tile_frame(world, rng, i - 1, j - 1, false);
    tile_frame(world, rng, i - 1, j, false);
    tile_frame(world, rng, i - 1, j + 1, false);
    tile_frame(world, rng, i, j - 1, false);
    tile_frame(world, rng, i, j, reset_frame);
    tile_frame(world, rng, i, j + 1, false);
    tile_frame(world, rng, i + 1, j - 1, false);
    tile_frame(world, rng, i + 1, j, false);
    tile_frame(world, rng, i + 1, j + 1, false);
}

/// The type-178 arm of `WorldGen.PlaceTile`, including the final framing.
fn place_tile_178(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32, style: i16) {
    {
        let tile = world
            .tiles
            .get(i, j)
            .expect("PlaceTile target inside world");
        if tile.active && tile.tile_type == 488 {
            return;
        }
    }
    // `!tile.active()`: `Clear(Tile | TilePaint | Slope)`.
    let active = world.tiles.get(i, j).unwrap().active;
    if !active {
        let tile = world.tiles.get_mut(i, j).unwrap();
        tile.active = false;
        tile.tile_type = 0;
        world.tiles.set_frame(i, j, 0, 0);
        world.tiles.set_slope(i, j, 0);
        world.tiles.set_half_brick(i, j, false);
    }

    if check_and_adjust_multi_directional(world, i, j).is_some() {
        let tile = world.tiles.get_mut(i, j).unwrap();
        tile.active = true;
        tile.tile_type = 178;
        let frame_y = (rng.next_below(3) * 18) as i16;
        world.tiles.set_frame(i, j, style * 18, frame_y);
        square_tile_frame(world, rng, i, j, true);
    }
    if world.tiles.get(i, j).unwrap().active {
        square_tile_frame(world, rng, i, j, true);
    }
}

/// The `GenPassNameID.ExposedGemsUnderground` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let max_x = world.tiles.width;
    let max_y = world.tiles.height;
    let rock_layer = world.main_rock_layer as i32;
    let world_surface = world.main_world_surface as i32;

    for _ in 0..max_x {
        let x = rng.next_range(20, max_x - 20);
        let y = rng.next_range(rock_layer, max_y - 300);
        let (active, lava, wall) = {
            let tile = world.tiles.get(x, y).expect("gem candidate inside world");
            (tile.active, any_lava(tile), tile.wall)
        };
        if !active && !lava && !wall_dungeon(wall) && wall != 27 {
            let num3 = rng.next_below(12);
            let style = match num3 {
                0..=2 => 0,
                3..=5 => 1,
                6 | 7 => 2,
                8 | 9 => 3,
                10 => 4,
                _ => 5,
            };
            place_tile_178(world, rng, x, y, style);
        }
    }

    for _ in 0..max_x {
        let x = rng.next_range(20, max_x - 20);
        let y = rng.next_range(world_surface, max_y - 300);
        let (active, lava, wall) = {
            let tile = world.tiles.get(x, y).expect("gem candidate inside world");
            (tile.active, any_lava(tile), tile.wall)
        };
        if !active && !lava && (wall == 216 || wall == 187) {
            let num7 = rng.next_range(1, 4);
            let num8 = rng.next_range(1, 4);
            let num9 = rng.next_range(1, 4);
            let num10 = rng.next_range(1, 4);
            for k in x - num7..x + num8 {
                for l in y - num9..y + num10 {
                    let active = world.tiles.get(k, l).expect("gem box inside world").active;
                    if !active {
                        place_tile_178(world, rng, k, l, 6);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{kill_tile_178, place_tile_178};
    use crate::utilities::UnifiedRandom;
    use crate::worldgen::World;

    fn stone_anchor(world: &mut World, x: i32, y: i32) {
        let tile = world.tiles.get_mut(x, y).unwrap();
        tile.active = true;
        tile.tile_type = 1;
    }

    #[test]
    fn no_anchor_leaves_the_cell_empty() {
        let mut world = World::new(60, 60, 123);
        let mut rng = UnifiedRandom::new(3);

        place_tile_178(&mut world, &mut rng, 30, 30, 2);

        assert!(!world.tiles.get(30, 30).unwrap().active);
    }

    #[test]
    fn stone_below_plants_a_gem_tree() {
        let mut world = World::new(60, 60, 123);
        stone_anchor(&mut world, 30, 31);
        let mut rng = UnifiedRandom::new(3);

        place_tile_178(&mut world, &mut rng, 30, 30, 2);

        let tile = world.tiles.get(30, 30).unwrap();
        assert!(tile.active);
        assert_eq!(tile.tile_type, 178);
        assert_eq!(world.tiles.frame_x(30, 30), 36);
        assert!((0..=36).contains(&world.tiles.frame_y(30, 30)));
    }

    #[test]
    fn losing_the_anchor_kills_the_gem_tree() {
        let mut world = World::new(60, 60, 123);
        stone_anchor(&mut world, 30, 31);
        let mut rng = UnifiedRandom::new(3);
        place_tile_178(&mut world, &mut rng, 30, 30, 2);
        assert!(world.tiles.get(30, 30).unwrap().active);

        world.tiles.get_mut(30, 31).unwrap().active = false;
        kill_tile_178(&mut world, &mut rng, 30, 30);

        let tile = world.tiles.get(30, 30).unwrap();
        assert!(!tile.active);
        assert_eq!(tile.tile_type, 0);
        assert_eq!(world.tiles.frame_x(30, 30), -1);
    }

    #[test]
    fn dungeon_and_lava_candidates_are_rejected() {
        assert!(super::wall_dungeon(7));
        assert!(super::wall_dungeon(94));
        assert!(!super::wall_dungeon(27));
        let mut tile = crate::world::Tile::default();
        tile.liquid = 1;
        tile.liquid_type = 1;
        assert!(super::any_lava(&tile));
        tile.liquid_type = 0;
        assert!(!super::any_lava(&tile));
    }

    #[test]
    fn earlier_overrides_are_non_solid() {
        let world = World::new(10, 10, 123);
        assert!(!super::tile_solid(&world, 162));
        assert!(!super::tile_solid(&world, 232));
        assert!(super::tile_solid(&world, 1));
    }
}
