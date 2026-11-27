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

/// `Main.tileFrameImportant` true indices (generated from `Main.cs`).
pub(crate) const FRAME_IMPORTANT_TILES: [u16; 412] = [
    3, 4, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 24, 26, 27, 28, 29, 31, 33, 34, 35,
    36, 42, 49, 50, 55, 61, 71, 72, 73, 74, 77, 78, 79, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90,
    91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 110, 113, 114, 125,
    126, 128, 129, 132, 133, 134, 135, 136, 137, 138, 139, 141, 142, 143, 144, 149, 165, 171,
    172, 173, 174, 178, 184, 185, 186, 187, 201, 207, 209, 210, 212, 215, 216, 217, 218, 219,
    220, 227, 228, 231, 233, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247,
    254, 269, 270, 271, 275, 276, 277, 278, 279, 280, 281, 282, 283, 285, 286, 287, 288, 289,
    290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307,
    308, 309, 310, 314, 316, 317, 318, 319, 320, 323, 324, 334, 335, 337, 338, 339, 349, 354,
    355, 356, 358, 359, 360, 361, 362, 363, 364, 372, 373, 374, 375, 376, 377, 378, 380, 386,
    387, 388, 389, 390, 391, 392, 393, 394, 395, 405, 406, 410, 411, 412, 413, 414, 419, 420,
    423, 424, 425, 427, 428, 429, 435, 436, 437, 438, 439, 440, 441, 442, 443, 444, 445, 452,
    453, 454, 455, 456, 457, 461, 462, 463, 464, 465, 466, 467, 468, 469, 470, 471, 475, 476,
    480, 484, 485, 486, 487, 488, 489, 490, 491, 493, 494, 497, 499, 505, 506, 509, 510, 511,
    518, 519, 520, 521, 522, 523, 524, 525, 526, 527, 529, 530, 531, 532, 533, 538, 542, 543,
    544, 545, 547, 548, 549, 550, 551, 552, 553, 554, 555, 556, 558, 559, 560, 564, 565, 567,
    568, 569, 570, 571, 572, 573, 579, 580, 581, 582, 583, 584, 585, 586, 587, 588, 589, 590,
    591, 592, 593, 594, 595, 596, 597, 598, 599, 600, 601, 602, 603, 604, 605, 606, 607, 608,
    609, 610, 611, 612, 613, 614, 615, 616, 617, 619, 620, 621, 622, 623, 624, 629, 630, 631,
    632, 634, 637, 639, 640, 642, 643, 644, 645, 646, 647, 648, 649, 650, 651, 652, 653, 654,
    656, 657, 658, 660, 663, 664, 665, 693, 694, 695, 696, 698, 699, 700, 701, 702, 703, 704,
    705, 706, 707, 709, 710, 711, 712, 713, 714, 715, 716, 720, 721, 723, 724, 725, 726, 733,
    751, 752, 753,
];

/// `Main.tileCut` true indices (generated from `Main.cs`).
pub(crate) const CUT_TILES: [u16; 41] = [
    3, 24, 28, 32, 51, 52, 61, 62, 69, 71, 73, 74, 82, 83, 84, 110, 113, 115, 184, 201, 205,
    231, 236, 254, 352, 382, 444, 454, 484, 485, 518, 519, 528, 529, 549, 636, 637, 638, 654,
    655, 711,
];

pub(crate) fn is_frame_important(tile_type: u16) -> bool {
    FRAME_IMPORTANT_TILES.binary_search(&tile_type).is_ok()
}

pub(crate) fn is_cut(tile_type: u16) -> bool {
    CUT_TILES.binary_search(&tile_type).is_ok()
}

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

/// The `PlaceTile` path used by the `Statues` pass: type 105/349 via
/// `Place2xX`, type 135 via `Place1x1`, plus the common clear and half-brick
/// reset.
pub fn place_tile_with_style_and_rng(
    world: &mut TileGrid,
    rng: &mut UnifiedRandom,
    x: i32,
    y: i32,
    tile_type: u16,
    style: i32,
    forced: bool,
) -> bool {
    if tile_type as usize >= tile_traits::TILE_COUNT || !world.in_world(x, y, 0) {
        return false;
    }

    let target_active = world.get(x, y).is_some_and(|tile| tile.active);
    if !(forced || !target_active || !tile_traits::is_solid(tile_type)) {
        return false;
    }

    if !target_active {
        // `tile.Clear(Tile | TilePaint | Slope)`.
        let tile = world.get_mut(x, y).expect("in-world target");
        tile.tile_type = 0;
        tile.active = false;
        world.set_frame(x, y, 0, 0);
        world.set_slope(x, y, 0);
        world.set_half_brick(x, y, false);
    } else if (!target_active || !is_frame_important(world.get(x, y).expect("target").tile_type))
        && resets_half_brick_placement_attempt(tile_type)
    {
        world.set_half_brick(x, y, false);
        world.set_frame(x, y, 0, 0);
    }

    match tile_type {
        tile_id::STATUES | tile_id::MUSHROOM_STATUE => {
            place_2x_x(world, x, y, tile_type, style);
            square_tile_frame(world, x, y);
        }
        135 => {
            place_1x1(world, x, y, tile_type, style);
            square_tile_frame(world, x, y);
        }
        _ => return false,
    }

    let result = world.get(x, y).is_some_and(|tile| tile.active);
    if result {
        square_tile_frame(world, x, y);
    }
    result
}

/// `TileID.Sets.ResetsHalfBrickPlacementAttempt`: defaults true and excludes
/// these types.
fn resets_half_brick_placement_attempt(tile_type: u16) -> bool {
    !matches!(
        tile_type,
        2 | 23 | 661 | 60 | 70 | 199 | 662 | 109 | 477 | 492 | 179 | 512 | 180 | 513 | 181
            | 514 | 182 | 515 | 183 | 516 | 381 | 517 | 534 | 535 | 536 | 537 | 539 | 540 | 625
            | 626 | 627 | 628 | 633
    )
}

/// `WorldGen.SolidTile2`: active solid, unsloped, not a half brick, not
/// inactive. A missing tile counts as solid.
pub(crate) fn solid_tile2_exact(world: &TileGrid, x: i32, y: i32) -> bool {
    match tile_at(world, x, y) {
        None => true,
        Some(tile) => {
            tile.active
                && statue_generation_solid(tile.tile_type)
                && world.slope(x, y) == 0
                && !world.half_brick(x, y)
                && !world.in_active(x, y)
        }
    }
}

/// `Main.tileSolid` at the `Statues` pass. Earlier passes leave these types
/// non-solid (`Waterfalls`, `FragileIce`, `LifeCrystals`, `Reset`), and the
/// rolling cactus has been cleared by the desert passes.
fn statue_generation_solid(tile_type: u16) -> bool {
    !matches!(
        tile_type,
        162 | 190 | 192 | 225 | 226 | 481 | 482 | 483 | 484 | 659
    ) && tile_traits::is_solid(tile_type)
}

/// `WorldGen.SolidTileAllowBottomSlope`.
fn solid_allow_bottom_slope(world: &TileGrid, x: i32, y: i32) -> bool {
    if !world.in_world(x, y, 0) {
        return true;
    }
    let Some(tile) = tile_at(world, x, y) else {
        return true;
    };
    tile.active
        && (statue_generation_solid(tile.tile_type)
            || tile_traits::SOLID_TOP[tile.tile_type as usize])
        && (!top_slope(world, x, y)
            || (is_platform(tile.tile_type) && platform_proper_top_frame(world.frame_x(x, y))))
        && !world.half_brick(x, y)
        && !world.in_active(x, y)
}

fn is_platform(tile_type: u16) -> bool {
    tile_type == tile_id::PLATFORMS || tile_type == 427 || (435..=439).contains(&tile_type)
}

/// `WorldGen.PlatformProperTopFrame`.
fn platform_proper_top_frame(frame_x: i16) -> bool {
    let num = i32::from(frame_x) / 18;
    (0..=7).contains(&num) || (12..=16).contains(&num) || (25..=26).contains(&num)
}

/// `WorldGen.Place2xX`.
fn place_2x_x(world: &mut TileGrid, x: i32, y: i32, mut tile_type: u16, mut style: i32) {
    let mut frame_x = style * 36;
    let mut frame_y = 0;
    let num3 = if tile_type == 105 {
        if style == 34 {
            tile_type = tile_id::MUSHROOM_STATUE;
            style = 0;
            frame_x = 0;
        }
        let num4 = style / 55;
        frame_x -= 1980 * num4;
        frame_y += 54 * num4;
        3
    } else if tile_type == 104 {
        5
    } else if tile_type == 207 {
        4
    } else {
        3
    };

    let mut empty = true;
    for i in y - num3 + 1..=y {
        if world.get(x, i).is_some_and(|tile| tile.active)
            || world.get(x + 1, i).is_some_and(|tile| tile.active)
        {
            empty = false;
        }
    }
    if empty
        && solid_tile2_exact(world, x, y + 1)
        && solid_tile2_exact(world, x + 1, y + 1)
    {
        for j in 0..num3 {
            let ty = y - num3 + 1 + j;
            if let Some(tile) = world.get_mut(x, ty) {
                tile.active = true;
                tile.tile_type = tile_type;
                world.set_frame(x, ty, frame_x as i16, (frame_y + j * 18) as i16);
            }
            if let Some(tile) = world.get_mut(x + 1, ty) {
                tile.active = true;
                tile.tile_type = tile_type;
                world.set_frame(
                    x + 1,
                    ty,
                    (frame_x + 18) as i16,
                    (frame_y + j * 18) as i16,
                );
            }
        }
    }
}

/// `WorldGen.Place1x1` for type 135.
fn place_1x1(world: &mut TileGrid, x: i32, y: i32, tile_type: u16, style: i32) {
    if !world.in_world(x, y, 2) {
        return;
    }
    if solid_tile2_exact(world, x, y + 1) && !world.get(x, y).is_some_and(|tile| tile.active) {
        if let Some(tile) = world.get_mut(x, y) {
            tile.active = true;
            tile.tile_type = tile_type;
        }
        world.set_frame(x, y, world.frame_x(x, y), (style * 18) as i16);
    }
}

/// `WorldGen.KillTile`'s durable effect on one cell.
fn kill_tile(world: &mut TileGrid, x: i32, y: i32) {
    if let Some(tile) = world.get_mut(x, y) {
        tile.active = false;
        tile.tile_type = 0;
    }
    world.set_half_brick(x, y, false);
    world.set_frame(x, y, -1, -1);
    world.set_slope(x, y, 0);
    world.set_in_active(x, y, false);
}

/// `WorldGen.Check2xX` for types 105 and 349 (both 2 wide by 3 tall).
fn check_2x_x(world: &mut TileGrid, i: i32, j: i32, tile_type: u16) {
    let mut left = i;
    let mut column = i32::from(world.frame_x(i, j));
    while column >= 36 {
        column -= 36;
    }
    if column == 18 {
        left -= 1;
    }
    let height = 3;
    let mut row = i32::from(world.frame_y(left, j)) / 18;
    let mut frame_offset = 0;
    while row >= height {
        row -= height;
        frame_offset += height * 18;
    }
    let top = j - row;
    let frame_x = i32::from(world.frame_x(left, j));
    let mut invalid = false;
    for k in 0..height {
        let ok_left = world.get(left, top + k).is_some_and(|tile| {
            tile.active
                && tile.tile_type == tile_type
                && i32::from(world.frame_y(left, top + k)) == k * 18 + frame_offset
                && i32::from(world.frame_x(left, top + k)) == frame_x
        });
        let ok_right = world.get(left + 1, top + k).is_some_and(|tile| {
            tile.active
                && tile.tile_type == tile_type
                && i32::from(world.frame_y(left + 1, top + k)) == k * 18 + frame_offset
                && i32::from(world.frame_x(left + 1, top + k)) == frame_x + 18
        });
        if !ok_left || !ok_right {
            invalid = true;
        }
    }
    if !solid_allow_bottom_slope(world, left, top + height)
        || !solid_allow_bottom_slope(world, left + 1, top + height)
    {
        invalid = true;
    }
    if invalid {
        for k in 0..height {
            for x in [left, left + 1] {
                if world.get(x, top + k).is_some_and(|tile| {
                    tile.active && tile.tile_type == tile_type
                }) {
                    kill_tile(world, x, top + k);
                }
            }
        }
    }
}

/// `WorldGen.Check1x1` for type 135.
fn check_1x1(world: &mut TileGrid, x: i32, y: i32, tile_type: u16) {
    if !solid_allow_bottom_slope(world, x, y + 1) {
        kill_tile(world, x, y);
        return;
    }
    if tile_type == 624 {
        return;
    }
    if world
        .get(x, y + 1)
        .is_some_and(|tile| boulders(tile.tile_type))
    {
        kill_tile(world, x, y);
    }
}

fn boulders(tile_type: u16) -> bool {
    matches!(
        tile_type,
        138 | 484 | 664 | 665 | 711 | 712 | 713 | 714 | 715 | 716
    )
}

/// `WorldGen.Check2x2` for type 484 (rolling cactus).
fn check_2x2(world: &mut TileGrid, i: i32, j: i32, tile_type: u16) {
    let mut left = i32::from(world.frame_x(i, j)) / 18 * -1;
    let mut frame_offset = 0;
    if left < -1 {
        left += 2;
        frame_offset = 36;
    }
    left += i;
    let mut row = i32::from(world.frame_y(i, j));
    let mut row_offset = 0;
    while row >= 36 {
        row -= 36;
        row_offset += 1;
    }
    let top = j - row / 18;
    let mut invalid = false;
    for x in left..left + 2 {
        for y in top..top + 2 {
            let ok = world.get(x, y).is_some_and(|tile| {
                tile.active
                    && tile.tile_type == tile_type
                    && i32::from(world.frame_x(x, y)) == (x - left) * 18 + frame_offset
                    && i32::from(world.frame_y(x, y)) == (y - top) * 18 + row_offset * 36
            });
            if !ok {
                invalid = true;
            }
        }
    }
    if boulders(tile_type)
        && !solid_allow_bottom_slope(world, left, top + 2)
        && !solid_allow_bottom_slope(world, left + 1, top + 2)
    {
        invalid = true;
    }
    if invalid {
        for x in left..left + 2 {
            for y in top..top + 2 {
                if world
                    .get(x, y)
                    .is_some_and(|tile| tile.active && tile.tile_type == tile_type)
                {
                    kill_tile(world, x, y);
                }
            }
        }
    }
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
        tile_id::STATUES | tile_id::MUSHROOM_STATUE => {
            check_2x_x(world, i, j, tile.tile_type);
        }
        135 => check_1x1(world, i, j, tile.tile_type),
        484 => check_2x2(world, i, j, tile.tile_type),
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
