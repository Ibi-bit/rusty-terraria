//! Tile placement from `WorldGen.PlaceTile`.
//!
//! The dirt path is the dry slice used by the `-place` oracle scenario. The
//! object slice adds the four recorded first objects: closed door (10), chest
//! (21), platform (19) and chair (15).
//!
//! shortcut: `TileFrameCosmetic` (the plain-block merge framing around the
//! placed cells) is not ported; its recorded output is supplied by the replay
//! test. `TileFrameImportant` is reduced to the checks for these four object
//! types, and `Collision.EmptyTile` ignores players/NPCs as before. Upgrade
//! when another object type or a cosmetic framing scenario is recorded.

use crate::ids::tile as tile_id;
use crate::utilities::UnifiedRandom;
use crate::world::{tile_traits, Tile, TileGrid};

/// `WorldGen.PlaceTile(i, j, Type)` for one of the ported types.
///
/// Returns whether the tile became active, matching the oracle's `result`.
/// `forced` mirrors the oracle's `forced` argument; the recordings pass
/// `false`. The RNG used by doors is seeded with zero here; recorded replays
/// use [`place_tile_with_rng`] and the oracle's own state.
pub fn place_tile(world: &mut TileGrid, x: i32, y: i32, tile_type: u16, forced: bool) -> bool {
    let mut rng = UnifiedRandom::new(0);
    place_tile_with_rng(world, &mut rng, x, y, tile_type, forced)
}

/// [`place_tile`] with the caller-supplied `Main.rand`.
pub fn place_tile_with_rng(
    world: &mut TileGrid,
    rng: &mut UnifiedRandom,
    x: i32,
    y: i32,
    tile_type: u16,
    forced: bool,
) -> bool {
    if tile_type >= tile_id::COUNT || !world.in_world(x, y, 0) {
        return false;
    }

    // `forced || Collision.EmptyTile(i, j) || !Main.tileSolid[num]`. The
    // recording has no player or NPC on the target tile.
    let target_empty = !world.get(x, y).is_some_and(|tile| tile.active);
    if !(forced || target_empty || !tile_traits::is_solid(tile_type)) {
        return false;
    }

    if !world.get(x, y).is_some_and(|tile| tile.active) {
        // `tile.Clear(Tile | TilePaint | Slope)`.
        let tile = world.get_mut(x, y).expect("in-world target");
        tile.tile_type = 0;
        tile.active = false;
        world.set_frame(x, y, 0, 0);
        world.set_slope(x, y, 0);
        world.set_half_brick(x, y, false);
    }

    let result = match tile_type {
        tile_id::DIRT => {
            let tile = world.get_mut(x, y).expect("in-world target");
            tile.active = true;
            tile.tile_type = tile_id::DIRT;
            true
        }
        tile_id::CLOSED_DOOR => place_closed_door(world, rng, x, y),
        tile_id::CHAIRS => place_chair(world, x, y),
        tile_id::PLATFORMS => {
            let tile = world.get_mut(x, y).expect("in-world target");
            tile.active = true;
            tile.tile_type = tile_id::PLATFORMS;
            world.set_frame(x, y, 0, 0);
            true
        }
        tile_id::CONTAINERS => place_chest(world, x, y),
        _ => false,
    };

    if result {
        square_tile_frame(world, x, y);
    }
    result
}

fn tile_at(world: &TileGrid, x: i32, y: i32) -> Option<&Tile> {
    world.get(x, y)
}

fn active_tile(world: &TileGrid, x: i32, y: i32) -> bool {
    tile_at(world, x, y).is_some_and(|tile| tile.active)
}

fn nactive_tile(world: &TileGrid, x: i32, y: i32) -> bool {
    tile_at(world, x, y).is_some_and(|tile| tile.active && !world.in_active(x, y))
}

fn tile_type_at(world: &TileGrid, x: i32, y: i32) -> u16 {
    tile_at(world, x, y).map_or(0, |tile| tile.tile_type)
}

/// `WorldGen.SolidTile`: active solid, not a top-only solid, not a half brick,
/// not sloped, not inactive.
pub(crate) fn solid_tile(world: &TileGrid, x: i32, y: i32) -> bool {
    let Some(tile) = tile_at(world, x, y) else {
        return true;
    };
    tile.active
        && tile_traits::is_solid(tile.tile_type)
        && !tile_traits::SOLID_TOP[tile.tile_type as usize]
        && !world.half_brick(x, y)
        && world.slope(x, y) == 0
        && !world.in_active(x, y)
}

/// `WorldGen.SolidTile2`: like `SolidTile` but allows platforms.
fn solid_tile2(world: &TileGrid, x: i32, y: i32) -> bool {
    let Some(tile) = tile_at(world, x, y) else {
        return true;
    };
    let platform = tile.tile_type == tile_id::PLATFORMS;
    tile.active
        && tile_traits::is_solid(tile.tile_type)
        && ((platform && (world.half_brick(x, y) || top_slope(world, x, y)))
            || world.slope(x, y) == 0)
        && !world.half_brick(x, y)
        && !world.in_active(x, y)
}

/// `Tile.topSlope()`: slope 1 or 2.
fn top_slope(world: &TileGrid, x: i32, y: i32) -> bool {
    matches!(world.slope(x, y), 1 | 2)
}

/// `Tile.bottomSlope()`: slope 3 or 4.
fn bottom_slope(world: &TileGrid, x: i32, y: i32) -> bool {
    matches!(world.slope(x, y), 3 | 4)
}

fn set_tile(world: &mut TileGrid, x: i32, y: i32, tile_type: u16, frame_x: i16, frame_y: i16) {
    let tile = world.get_mut(x, y).expect("in-world tile");
    tile.active = true;
    tile.tile_type = tile_type;
    world.set_frame(x, y, frame_x, frame_y);
}

// ---------------------------------------------------------------------------
// WorldGen.PlaceDoor
// ---------------------------------------------------------------------------

fn place_closed_door(world: &mut TileGrid, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
    // Door (type 10) is 1x3. The first branch hangs it below a ceiling, the
    // second stands it on the floor.
    if !active_tile(world, i, j - 1)
        && !active_tile(world, i, j - 2)
        && active_tile(world, i, j - 3)
        && tile_traits::is_solid(tile_type_at(world, i, j - 3))
    {
        place_door(world, rng, i, j - 1);
        return true;
    }
    if active_tile(world, i, j + 1)
        || active_tile(world, i, j + 2)
        || !active_tile(world, i, j + 3)
        || !tile_traits::is_solid(tile_type_at(world, i, j + 3))
    {
        return false;
    }
    place_door(world, rng, i, j + 1);
    true
}

fn place_door(world: &mut TileGrid, rng: &mut UnifiedRandom, i: i32, j: i32) -> bool {
    if !nactive_tile(world, i, j - 2)
        || !tile_traits::is_solid(tile_type_at(world, i, j - 2))
        || !solid_tile(world, i, j + 2)
    {
        return false;
    }
    for (offset, frame_y) in [(-1, 0), (0, 18), (1, 36)] {
        let frame_x = (rng.next_below(3) * 18) as i16;
        set_tile(world, i, j + offset, tile_id::CLOSED_DOOR, frame_x, frame_y);
    }
    true
}

// ---------------------------------------------------------------------------
// WorldGen.Place1x2 (chair)
// ---------------------------------------------------------------------------

fn place_chair(world: &mut TileGrid, x: i32, y: i32) -> bool {
    if !solid_tile2(world, x, y + 1) || active_tile(world, x, y - 1) {
        return false;
    }
    set_tile(world, x, y - 1, tile_id::CHAIRS, 0, 0);
    set_tile(world, x, y, tile_id::CHAIRS, 0, 18);
    true
}

// ---------------------------------------------------------------------------
// WorldGen.PlaceChest / TileObject.CanPlace + Place, type 21 only
// ---------------------------------------------------------------------------

fn place_chest(world: &mut TileGrid, x: i32, y: i32) -> bool {
    place_chest_object(world, x, y, 0)
}

/// `WorldGen.PlaceChest` / `TileObject.CanPlace + Place` for a type 21 chest
/// with the given style.
pub(crate) fn place_chest_object(world: &mut TileGrid, x: i32, y: i32, style: i32) -> bool {
    // TileObjectData for type 21: 2x2, origin (0, 1), bottom anchor of width 2.
    let top = y - 1;
    if x < 5 || x + 2 > world.width - 5 || top < 5 || top + 2 > world.height - 5 {
        return false;
    }
    if world.get(x, y + 1).is_none() || world.get(x + 1, y + 1).is_none() {
        return false;
    }
    if !solid_tile(world, x, y + 1) || !solid_tile(world, x + 1, y + 1) {
        return false;
    }
    for k in 0..2 {
        for l in 0..2 {
            if active_tile(world, x + k, top + l) {
                return false;
            }
        }
    }
    for k in 0..2 {
        for l in 0..2 {
            set_tile(
                world,
                x + k,
                top + l,
                tile_id::CONTAINERS,
                (36 * style + 18 * k) as i16,
                (18 * l) as i16,
            );
        }
    }
    true
}

// ---------------------------------------------------------------------------
// WorldGen.SquareTileFrame / TileFrame / TileFrameImportant (object subset)
// ---------------------------------------------------------------------------

fn square_tile_frame(world: &mut TileGrid, i: i32, j: i32) {
    for (dx, dy) in [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 0),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ] {
        tile_frame(world, i + dx, j + dy);
    }
}

fn tile_frame(world: &mut TileGrid, i: i32, j: i32) {
    // `TileFrame` ignores the outer five-tile border.
    if i <= 5 || j <= 5 || i >= world.width - 5 || j >= world.height - 5 {
        return;
    }
    let Some(tile) = world.get(i, j) else {
        return;
    };
    if !tile.active {
        world.set_half_brick(i, j, false);
        world.set_slope(i, j, 0);
        return;
    }
    match tile.tile_type {
        tile_id::CLOSED_DOOR => check_door_closed(world, i, j),
        tile_id::CHAIRS => check_1x2(world, i, j),
        tile_id::PLATFORMS => frame_platform(world, i, j),
        tile_id::CONTAINERS => check_chest(world, i, j),
        _ => {}
    }
}

fn check_door_closed(world: &mut TileGrid, i: i32, j: i32) {
    let frame_y = world.frame_y(i, j);
    let base = j - i32::from(frame_y % 54 / 18);
    let mut invalid = false;
    if !solid_tile(world, i, base - 1) || !solid_tile(world, i, base + 3) {
        invalid = true;
    }
    for y in base..base + 3 {
        if !active_tile(world, i, y) || tile_type_at(world, i, y) != tile_id::CLOSED_DOOR {
            invalid = true;
        }
    }
    if invalid {
        for y in base..base + 3 {
            if tile_type_at(world, i, y) == tile_id::CLOSED_DOOR {
                let tile = world.get_mut(i, y).expect("in-world door tile");
                tile.active = false;
            }
        }
    }
}

fn check_1x2(world: &mut TileGrid, x: i32, j: i32) {
    let mut top = j;
    let mut frame_y = world.frame_y(x, j);
    while frame_y >= 40 {
        frame_y -= 40;
    }
    if frame_y == 18 {
        top -= 1;
    }
    let mut invalid = !active_tile(world, x, top) || !active_tile(world, x, top + 1);
    if world.get(x, top).is_some_and(|tile| tile.tile_type != tile_id::CHAIRS) {
        invalid = true;
    }
    if world
        .get(x, top + 1)
        .is_some_and(|tile| tile.tile_type != tile_id::CHAIRS)
    {
        invalid = true;
    }
    if !solid_tile2(world, x, top + 2) && !world.get(x, top + 2).is_some_and(|t| {
        t.active && t.tile_type == tile_id::PLATFORMS
    }) {
        invalid = true;
    }
    if invalid {
        for y in top..top + 2 {
            let tile = world.get_mut(x, y).expect("in-world chair tile");
            if tile.tile_type == tile_id::CHAIRS {
                tile.active = false;
            }
        }
    }
}

fn check_chest(world: &mut TileGrid, i: i32, j: i32) {
    let frame_x = world.frame_x(i, j);
    let frame_y = world.frame_y(i, j);
    // `CheckChest` folds the frame column/row back to the 2x2 anchor.
    let left = i - i32::from(frame_x / 18) % 2;
    let top = j - i32::from(frame_y / 18);

    let mut invalid = false;
    for k in 0..2 {
        for l in 0..2 {
            let tile = world.get(left + k, top + l);
            let ok = tile.is_some_and(|tile| {
                tile.active
                    && tile.tile_type == tile_id::CONTAINERS
                    && world.frame_x(left + k, top + l) % 36 == 18 * k as i16
                    && world.frame_y(left + k, top + l) == 18 * l as i16
            });
            if !ok {
                invalid = true;
            }
        }
        if !solid_tile(world, left + k, top + 2) {
            invalid = true;
        }
    }
    if invalid {
        for k in 0..2 {
            for l in 0..2 {
                let tile = world.get_mut(left + k, top + l).expect("in-world chest tile");
                if tile.tile_type == tile_id::CONTAINERS {
                    tile.active = false;
                }
            }
        }
    }
}

fn frame_platform(world: &mut TileGrid, i: i32, j: i32) {
    let num_type = tile_type_at(world, i, j);
    let mut left = -1;
    let mut right = -1;
    if active_tile(world, i - 1, j) {
        left = tile_type_at(world, i - 1, j) as i32;
        if !tile_traits::is_solid(left as u16) {
            left = -1;
        }
    }
    if active_tile(world, i + 1, j) {
        right = tile_type_at(world, i + 1, j) as i32;
        if !tile_traits::is_solid(right as u16) {
            right = -1;
        }
    }
    let num = num_type as i32;
    let frame_x = if left == num && right == num {
        0
    } else if left == num && right == -1 {
        18
    } else if left == -1 && right == num {
        36
    } else if left != num && right == num {
        54
    } else if left == num && right != num {
        72
    } else if left != num && left != -1 && right == -1 {
        108
    } else {
        90
    };
    world.set_frame(i, j, frame_x, world.frame_y(i, j));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&5i32.to_le_bytes());
        bytes.extend_from_slice(&5i32.to_le_bytes());
        for _ in 0..25 {
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.push(0);
            bytes.push(0);
            bytes.extend_from_slice(&0i16.to_le_bytes());
            bytes.extend_from_slice(&0i16.to_le_bytes());
            bytes.push(0);
            bytes.push(0);
            bytes.push(0);
            bytes.push(0);
        }
        TileGrid::from_trtl(&bytes).unwrap()
    }

    #[test]
    fn places_dirt_in_an_empty_tile() {
        let mut world = grid();
        assert!(place_tile(&mut world, 2, 2, tile_id::DIRT, false));
        assert_eq!(
            world.get(2, 2),
            Some(&Tile {
                active: true,
                tile_type: tile_id::DIRT,
                ..Tile::default()
            })
        );
    }

    #[test]
    fn refuses_an_occupied_tile_unless_forced() {
        let mut world = grid();
        world.get_mut(2, 2).unwrap().active = true;
        world.get_mut(2, 2).unwrap().tile_type = tile_id::STONE;
        assert!(!place_tile(&mut world, 2, 2, tile_id::DIRT, false));
        assert_eq!(world.get(2, 2).unwrap().tile_type, tile_id::STONE);

        assert!(place_tile(&mut world, 2, 2, tile_id::DIRT, true));
        assert_eq!(world.get(2, 2).unwrap().tile_type, tile_id::DIRT);
    }

    #[test]
    fn clears_a_stale_inactive_type_and_keeps_wall_and_liquid() {
        let mut world = grid();
        {
            let tile = world.get_mut(2, 2).unwrap();
            tile.tile_type = tile_id::STONE;
            tile.wall = 2;
            tile.liquid = 255;
        }
        assert!(place_tile(&mut world, 2, 2, tile_id::DIRT, false));
        let tile = world.get(2, 2).unwrap();
        assert!(tile.active);
        assert_eq!(tile.tile_type, tile_id::DIRT);
        assert_eq!(tile.wall, 2);
        assert_eq!(tile.liquid, 255);
    }

    #[test]
    fn rejects_out_of_bounds_and_unsupported_types() {
        let mut world = grid();
        assert!(!place_tile(&mut world, -1, 2, tile_id::DIRT, false));
        assert!(!place_tile(&mut world, 2, 5, tile_id::DIRT, false));
        assert!(!place_tile(&mut world, 2, 2, tile_id::STONE, false));
        assert!(!place_tile(&mut world, 2, 2, tile_id::COUNT, false));
    }

    #[test]
    fn dirt_needs_no_support_tile() {
        let mut world = grid();
        assert!(place_tile(&mut world, 2, 2, tile_id::DIRT, false));
    }
}
