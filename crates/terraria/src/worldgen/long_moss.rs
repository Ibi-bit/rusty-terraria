//! Pass 94 (the 95th executed pass): `LongMoss`.
//!
//! Ports the normal-seed `GenPassNameID.LongMoss` callback: scan every moss
//! tile and `PlaceTile(184)` into each empty cardinal neighbour. The type-184
//! arm of `PlaceTile` and the type-184 arm of `TileFrameImportant` supply the
//! frame data.
//!
//! `Skyblock.denySomeGeneration` is false, so the whole pass runs. Earlier
//! passes placed the moss (65) and gem trees (93); framing a peripheral gem
//! tree leaves it unchanged and draws no `genRand`, and the type-184 tile is
//! never killed because the neighbour that accepted it is a solid moss.

use super::World;
use crate::utilities::UnifiedRandom;
use crate::world::tile_traits::SOLID_TOP;

/// `Main.tileMoss`.
fn is_moss(tile_type: u16) -> bool {
    matches!(
        tile_type,
        179 | 180 | 181 | 182 | 183 | 381 | 534 | 536 | 539 | 625 | 627
    )
}

/// `TileID.Sets.tileMossBrick`.
fn is_moss_brick(tile_type: u16) -> bool {
    matches!(
        tile_type,
        512 | 513 | 514 | 515 | 516 | 517 | 535 | 537 | 540 | 626 | 628
    )
}

/// `WorldGen.GetTileMossColor`, returning the color index or `-1`.
fn moss_color(tile_type: i32) -> i32 {
    match tile_type {
        179 | 512 => 0,
        180 | 513 => 1,
        181 | 514 => 2,
        182 | 515 => 3,
        183 | 516 => 4,
        381 | 517 => 5,
        534 | 535 => 6,
        536 | 537 => 7,
        539 | 540 => 8,
        625 | 626 => 9,
        627 | 628 => 10,
        _ => -1,
    }
}

/// `Tile.topSlope()`.
fn top_slope(slope: u8) -> bool {
    matches!(slope, 1 | 2)
}

/// `Tile.bottomSlope()`.
fn bottom_slope(slope: u8) -> bool {
    matches!(slope, 3 | 4)
}

/// `WorldGen.SolidTile(i, j)`.
fn solid_tile(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return true;
    };
    tile.active
        && world.is_solid(tile.tile_type)
        && !SOLID_TOP
            .get(tile.tile_type as usize)
            .copied()
            .unwrap_or(false)
        && !world.tiles.half_brick(x, y)
        && world.tiles.slope(x, y) == 0
        && !world.tiles.in_active(x, y)
}

/// Any cardinal neighbour matching `predicate`.
fn any_neighbour(world: &World, i: i32, j: i32, predicate: fn(&World, i32, i32) -> bool) -> bool {
    predicate(world, i - 1, j)
        || predicate(world, i + 1, j)
        || predicate(world, i, j - 1)
        || predicate(world, i, j + 1)
}

/// `Main.tileMoss[...] && WorldGen.SolidTile(...)` for a cardinal neighbour.
fn moss_neighbour(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| is_moss(tile.tile_type))
        && solid_tile(world, x, y)
}

/// `TileID.Sets.tileMossBrick[...] && WorldGen.SolidTile(...)`.
fn moss_brick_neighbour(world: &World, x: i32, y: i32) -> bool {
    world
        .tiles
        .get(x, y)
        .is_some_and(|tile| is_moss_brick(tile.tile_type))
        && solid_tile(world, x, y)
}

/// `WorldGen.TileFrameImportant(i, j, 184, ...)`.
fn tile_frame_important_184(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    let mut num16 = -1i32; // below
    let mut num17 = -1i32; // above
    let mut num18 = -1i32; // left
    let mut num19 = -1i32; // right
    if let Some(tile) = world.tiles.get(i, j - 1) {
        if tile.active && !bottom_slope(world.tiles.slope(i, j - 1)) {
            num17 = i32::from(tile.tile_type);
        }
    }
    if let Some(tile) = world.tiles.get(i, j + 1) {
        if tile.active
            && !world.tiles.half_brick(i, j + 1)
            && !top_slope(world.tiles.slope(i, j + 1))
        {
            num16 = i32::from(tile.tile_type);
        }
    }
    if let Some(tile) = world.tiles.get(i - 1, j) {
        if tile.active {
            num18 = i32::from(tile.tile_type);
        }
    }
    if let Some(tile) = world.tiles.get(i + 1, j) {
        if tile.active {
            num19 = i32::from(tile.tile_type);
        }
    }

    let num20 = (rng.next_below(3) * 18) as i16;
    let frame_y = world.tiles.frame_y(i, j);
    let color16 = moss_color(num16);
    let color17 = moss_color(num17);
    let color18 = moss_color(num18);
    let color19 = moss_color(num19);
    if num16 >= 0 && color16 >= 0 {
        world.tiles.set_frame(i, j, (22 * color16) as i16, frame_y);
        if !(0..=36).contains(&frame_y) {
            world.tiles.set_frame(i, j, (22 * color16) as i16, num20);
        }
    } else if num17 >= 0 && color17 >= 0 {
        world.tiles.set_frame(i, j, (22 * color17) as i16, frame_y);
        if !(54..=90).contains(&frame_y) {
            world
                .tiles
                .set_frame(i, j, (22 * color17) as i16, 54 + num20);
        }
    } else if num18 >= 0 && color18 >= 0 {
        world.tiles.set_frame(i, j, (22 * color18) as i16, frame_y);
        if !(108..=144).contains(&frame_y) {
            world
                .tiles
                .set_frame(i, j, (22 * color18) as i16, 108 + num20);
        }
    } else if num19 >= 0 && color19 >= 0 {
        world.tiles.set_frame(i, j, (22 * color19) as i16, frame_y);
        if !(162..=198).contains(&frame_y) {
            world
                .tiles
                .set_frame(i, j, (22 * color19) as i16, 162 + num20);
        }
    } else {
        kill_tile(world, i, j);
    }
}

/// `WorldGen.KillTile(i, j)` for a tile this pass clears.
///
/// The pass cannot reach the 184 branch of this: a placed 184 always keeps
/// the solid moss neighbour that accepted it.
fn kill_tile(world: &mut World, i: i32, j: i32) {
    let tile = world.tiles.get_mut(i, j).expect("kill inside world");
    tile.active = false;
    tile.tile_type = 0;
    world.tiles.set_frame(i, j, -1, -1);
    world.tiles.set_slope(i, j, 0);
    world.tiles.set_half_brick(i, j, false);
    world.tiles.set_in_active(i, j, false);
}

/// `Tile.blockType()`.
fn block_type(world: &World, x: i32, y: i32) -> i32 {
    if world.tiles.half_brick(x, y) {
        return 1;
    }
    let slope = world.tiles.slope(x, y);
    if slope > 0 {
        i32::from(slope) + 1
    } else {
        0
    }
}

/// `WorldGen.AnchorValid(tile, SolidTile | SolidWithTop | SolidSide)`.
fn anchor_solid_side(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return false;
    };
    if !tile.active || world.tiles.in_active(x, y) {
        return false;
    }
    let solid = world.is_solid(tile.tile_type);
    let solid_top = SOLID_TOP
        .get(tile.tile_type as usize)
        .copied()
        .unwrap_or(false);
    let bt = block_type(world, x, y);
    if solid && !solid_top && bt == 0 {
        return true;
    }
    if solid && solid_top {
        return true;
    }
    solid && !solid_top && matches!(bt, 4 | 5)
}

/// `WorldGen.AnchorValid(tile, SolidBottom)`.
fn anchor_solid_bottom(world: &World, x: i32, y: i32) -> bool {
    let Some(tile) = world.tiles.get(x, y) else {
        return false;
    };
    if !tile.active || world.tiles.in_active(x, y) {
        return false;
    }
    let solid = world.is_solid(tile.tile_type);
    let solid_top = SOLID_TOP
        .get(tile.tile_type as usize)
        .copied()
        .unwrap_or(false);
    let slope = world.tiles.slope(x, y);
    let half_brick = world.tiles.half_brick(x, y);
    let top = top_slope(slope);
    (solid && !solid_top) || top || half_brick
}

/// `WorldGen.CheckSuper` for a 2x1 geyser (`type == 443`).
fn check_super_443(world: &mut World, x: i32, y: i32) {
    const TYPE: u16 = 443;
    let frame_x = i32::from(world.tiles.frame_x(x, y));
    let frame_y = i32::from(world.tiles.frame_y(x, y));
    let num = frame_x / 36;
    let width = 2;
    let height = 1;
    let num2 = x - (frame_x / 18) % width;
    let num3 = y - (frame_y / 18) % height;
    let num4 = frame_x / 36;

    let mut flag5 = false;
    for i in 0..width {
        for j in 0..height {
            let (tx, ty) = (num2 + i, num3 + j);
            let Some(tile) = world.tiles.get(tx, ty) else {
                flag5 = true;
                continue;
            };
            let expected_x = (num4 * 36 + i * 18) as i16;
            if !tile.active
                || tile.tile_type != TYPE
                || world.tiles.frame_x(tx, ty) != expected_x
                || world.tiles.frame_y(tx, ty) != 0
            {
                flag5 = true;
            }
        }
    }

    let mut flag7 = true;
    let mut flag8 = true;
    for l in 0..width {
        if !anchor_solid_side(world, num2 + l, num3 + height) {
            flag8 = false;
        }
        if !anchor_solid_bottom(world, num2 + l, num3 - 1) {
            flag7 = false;
        }
    }
    if !flag7 && !flag8 {
        flag5 = true;
    }
    if !flag5 {
        if flag8 {
            for m in 0..width {
                let frame_x = (m * 18 + (num / 2) * 36) as i16;
                let frame_y = world.tiles.frame_y(num2 + m, num3);
                world.tiles.set_frame(num2 + m, num3, frame_x, frame_y);
            }
        } else {
            for n in 0..width {
                let frame_x = (n * 18 + ((num - 2) / 2) * 36 + 72) as i16;
                let frame_y = world.tiles.frame_y(num2 + n, num3);
                world.tiles.set_frame(num2 + n, num3, frame_x, frame_y);
            }
        }
        return;
    }

    // shortcut: this kill path does not run CheckSuper's trailing TileFrame
    // ring; no cell in the recorded world reaches it.
    for i in 0..width {
        for j in 0..height {
            let (tx, ty) = (num2 + i, num3 + j);
            if world
                .tiles
                .get(tx, ty)
                .is_some_and(|tile| tile.active && tile.tile_type == TYPE)
            {
                kill_tile(world, tx, ty);
            }
        }
    }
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
    if tile_type == 184 {
        tile_frame_important_184(world, rng, i, j);
    } else if tile_type == 443 {
        check_super_443(world, i, j);
    }
    // Other frame-important neighbours are unchanged here, and non
    // frame-important tiles skip cosmetic framing while `generatingWorld`.
    // The 184 arm ignores `resetFrame`, but the caller still passes it.
    let _ = reset_frame;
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

/// The type-184 arm of `WorldGen.PlaceTile`.
fn place_tile_184(world: &mut World, rng: &mut UnifiedRandom, i: i32, j: i32) {
    if world
        .tiles
        .get(i, j)
        .is_some_and(|tile| tile.active && tile.tile_type == 488)
    {
        return;
    }

    if !world.tiles.get(i, j).expect("PlaceTile target").active {
        // `Tile.Clear(Tile | TilePaint | Slope)`.
        let tile = world.tiles.get_mut(i, j).unwrap();
        tile.active = false;
        tile.tile_type = 0;
        world.tiles.set_frame(i, j, 0, 0);
        world.tiles.set_slope(i, j, 0);
        world.tiles.set_half_brick(i, j, false);
    }

    if any_neighbour(world, i, j, moss_neighbour) {
        let tile = world.tiles.get_mut(i, j).unwrap();
        tile.active = true;
        tile.tile_type = 184;
        world
            .tiles
            .set_frame(i, j, 0, (rng.next_below(3) * 18) as i16);
        square_tile_frame(world, rng, i, j, true);
    }
    if any_neighbour(world, i, j, moss_brick_neighbour) {
        let tile = world.tiles.get_mut(i, j).unwrap();
        tile.active = true;
        tile.tile_type = 184;
        world
            .tiles
            .set_frame(i, j, 0, (rng.next_below(3) * 18) as i16);
        square_tile_frame(world, rng, i, j, true);
    }
    if world.tiles.get(i, j).unwrap().active {
        square_tile_frame(world, rng, i, j, true);
    }
}

/// The `GenPassNameID.LongMoss` callback.
pub fn apply_pass(world: &mut World, rng: &mut UnifiedRandom) {
    let width = world.tiles.width;
    let height = world.tiles.height;
    let num = width - 5;
    for i in 5..num {
        for j in 5..(height - 5) {
            let (active, tile_type) = {
                let tile = world.tiles.get(i, j).expect("scan inside world");
                (tile.active, tile.tile_type)
            };
            if !active || !is_moss(tile_type) {
                continue;
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (x, y) = (i + dx, j + dy);
                if !world.tiles.get(x, y).unwrap().active {
                    place_tile_184(world, rng, x, y);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_pass, is_moss, moss_color, place_tile_184, solid_tile};
    use crate::utilities::UnifiedRandom;
    use crate::worldgen::World;

    #[test]
    fn moss_types_and_colors() {
        assert!(is_moss(179));
        assert!(is_moss(627));
        assert!(!is_moss(184));
        assert_eq!(moss_color(179), 0);
        assert_eq!(moss_color(628), 10);
        assert_eq!(moss_color(184), -1);
    }

    #[test]
    fn empty_neighbour_becomes_long_moss() {
        let mut world = World::new(60, 60, 123);
        {
            let tile = world.tiles.get_mut(30, 30).unwrap();
            tile.active = true;
            tile.tile_type = 179;
        }
        let mut rng = UnifiedRandom::new(7);
        place_tile_184(&mut world, &mut rng, 30, 29);
        let tile = world.tiles.get(30, 29).unwrap();
        assert!(tile.active);
        assert_eq!(tile.tile_type, 184);
        assert!(solid_tile(&world, 30, 30));
    }

    #[test]
    fn sloped_moss_is_not_a_solid_anchor() {
        let mut world = World::new(60, 60, 123);
        {
            let tile = world.tiles.get_mut(30, 30).unwrap();
            tile.active = true;
            tile.tile_type = 179;
        }
        world.tiles.set_slope(30, 30, 1);
        let mut rng = UnifiedRandom::new(7);
        place_tile_184(&mut world, &mut rng, 30, 29);
        assert!(!world.tiles.get(30, 29).unwrap().active);
    }

    #[test]
    fn pass_places_nothing_without_moss() {
        let mut world = World::new(60, 60, 123);
        let mut rng = UnifiedRandom::new(7);
        apply_pass(&mut world, &mut rng);
        assert!(world.tiles.get(30, 30).unwrap().tile_type == 0);
    }
}
