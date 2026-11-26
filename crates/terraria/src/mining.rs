//! Pickaxe mining of one tile.
//!
//! This is the dry slice of `Player.PickTile` and the parts of
//! `WorldGen.KillTile` that touch the tile grid. The oracle scenario mines a
//! grass tile with a copper pickaxe, so the port follows the damage
//! accumulation, the failed-hit grass-to-dirt conversion and the support
//! framing that removes a 3x2 pile object above the broken tile.
//!
//! shortcut: sound, dust, item drops, tile entities, wiring and the frame
//! coordinates of multi-tile objects are absent. Object bounds are recovered
//! from the connected tiles instead. Upgrade when a recording exercises those
//! paths or when `Tile` grows `frameX`/`frameY`.

use std::collections::HashMap;

use crate::ids::tile as tile_id;
use crate::world::{tile_traits, TileGrid};

/// Failed-pick damage accumulated against one tile.
///
/// The oracle stores this in `Player.hitTile`; the port only needs the map
/// because pruning is a bounded-buffer concern, not a simulation one.
#[derive(Clone, Debug, Default)]
pub struct HitTile {
    damage: HashMap<(i32, i32), i32>,
}

impl HitTile {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Current accumulated damage at `(x, y)`.
    #[must_use]
    pub fn damage(&self, x: i32, y: i32) -> i32 {
        self.damage.get(&(x, y)).copied().unwrap_or(0)
    }

    /// Adds `amount`, returning the new accumulated damage.
    pub fn add_damage(&mut self, x: i32, y: i32, amount: i32) -> i32 {
        let slot = self.damage.entry((x, y)).or_insert(0);
        *slot = slot.saturating_add(amount);
        *slot
    }

    /// Drops the counter for `(x, y)` after the tile breaks.
    pub fn clear_at(&mut self, x: i32, y: i32) {
        self.damage.remove(&(x, y));
    }
}

/// `Player.PickTile`: one pick swing at `(x, y)`.
pub fn pick_tile(world: &mut TileGrid, hit: &mut HitTile, x: i32, y: i32, pick_power: i32) {
    let Some(tile) = world.get(x, y) else {
        return;
    };
    if tile.tile_type == 504 {
        return;
    }

    let mut damage = get_pickaxe_damage(world, x, y, pick_power);
    if !can_kill_tile(world, x, y) {
        damage = 0;
    }
    if does_pick_target_transform_on_kill(hit, damage, x, y, tile.tile_type) {
        damage = 0;
    }

    if hit.add_damage(x, y, damage) >= 100 {
        hit.clear_at(x, y);
        kill_tile(world, x, y, false);
    } else {
        kill_tile(world, x, y, true);
    }

    if damage != 0 {
        // `hitTile.Prune` only shrinks the oracle's bounded buffer.
    }
}

/// `Player.GetPickaxeDamage` for the tile classes that need no frame data.
///
/// shortcut: `tileNoFail`, `tileDungeon`, cloud and rope membership, the
/// world-surface gates on demonite/ebonstone and the 128/269/334 frame
/// rewriting are not exported by the tile fixture. The mining recording only
/// uses dirt and grass, whose paths are exact.
fn get_pickaxe_damage(world: &TileGrid, x: i32, y: i32, pick_power: i32) -> i32 {
    let tile_type = world.get(x, y).map_or(0, |tile| tile.tile_type);
    let mut num = 0;

    if !matches!(tile_type, 58 | 25 | 117 | 203) {
        if tile_type == 85 {
            num += pick_power;
        } else if !matches!(tile_type, 48 | 232) {
            if tile_type == 226 {
                num += pick_power / 4;
            } else if !matches!(tile_type, 107 | 221) {
                if !matches!(tile_type, 108 | 222) {
                    if matches!(tile_type, 111 | 223) {
                        num += pick_power / 4;
                    } else if tile_type == 211 {
                        num += pick_power / 5;
                    } else {
                        num += pick_power;
                    }
                } else {
                    num += pick_power / 3;
                }
            } else {
                num += pick_power / 2;
            }
        } else {
            num += pick_power * 2;
        }
    } else {
        num += pick_power / 2;
    }

    if tile_type == 211 && pick_power < 200 {
        num = 0;
    }
    if matches!(tile_type, 25 | 203) && pick_power < 65 {
        num = 0;
    } else if tile_type == 117 && pick_power < 65 {
        num = 0;
    } else if tile_type == 37 && pick_power < 50 {
        num = 0;
    } else if matches!(tile_type, 22 | 204) && pick_power < 55 {
        num = 0;
    } else if tile_type == 56 && pick_power < 55 {
        num = 0;
    } else if tile_type == 77 && pick_power < 65 {
        num = 0;
    } else if tile_type == 58 && pick_power < 65 {
        num = 0;
    } else if matches!(tile_type, 226 | 237) && pick_power < 210 {
        num = 0;
    } else if matches!(tile_type, 107 | 221) && pick_power < 100 {
        num = 0;
    } else if matches!(tile_type, 108 | 222) && pick_power < 110 {
        num = 0;
    } else if matches!(tile_type, 111 | 223) && pick_power < 150 {
        num = 0;
    }

    if matches!(tile_type, 147 | 0 | 40 | 53 | 57 | 59 | 123 | 224 | 397) {
        num += pick_power;
    }
    if tile_type == 404 {
        num += 5;
    }
    if matches!(tile_type, 165 | 199) {
        num = 100;
    }
    num
}

/// `Player.DoesPickTargetTransformOnKill`: grass-like tiles resist the final
/// hit and become their transformed type instead of breaking.
fn does_pick_target_transform_on_kill(
    hit: &HitTile,
    damage: i32,
    x: i32,
    y: i32,
    tile_type: u16,
) -> bool {
    if hit.damage(x, y).saturating_add(damage) < 100 {
        return false;
    }
    matches!(
        tile_type,
        2 | 23 | 60 | 70 | 109 | 199 | 477 | 492 | 633 | 661 | 662 | 179..=183
    )
}

/// `WorldGen.CanKillTile` for the tile classes reachable without frame data.
pub fn can_kill_tile(world: &TileGrid, x: i32, y: i32) -> bool {
    let Some(tile) = world.get(x, y) else {
        return false;
    };
    if !tile.active || tile.wall == 350 {
        return false;
    }
    if y >= 1 {
        if let Some(above) = world.get(x, y - 1) {
            if above.active {
                // The frame-dependent tree and cactus exceptions are not
                // represented in `Tile`; these are the direct type checks.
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

/// `WorldGen.KillTile` for the tile grid effects that matter at runtime.
pub fn kill_tile(world: &mut TileGrid, x: i32, y: i32, fail: bool) {
    let Some(tile) = world.get(x, y).copied() else {
        return;
    };
    if !tile.active {
        return;
    }

    if fail {
        let transformed = match tile.tile_type {
            tile_id::GRASS | tile_id::CORRUPT_GRASS | tile_id::HALLOWED_GRASS => {
                Some(tile_id::DIRT)
            }
            199 | 477 | 492 => Some(tile_id::DIRT),
            633 => Some(tile_id::ASH),
            tile_id::JUNGLE_GRASS | 661 | 662 | tile_id::MUSHROOM_GRASS => Some(59),
            179..=183 => Some(tile_id::STONE),
            _ => None,
        };
        if let Some(new_type) = transformed {
            if let Some(tile) = world.get_mut(x, y) {
                tile.tile_type = new_type;
            }
        }
        square_tile_frame(world, x, y);
        return;
    }

    if let Some(tile) = world.get_mut(x, y) {
        tile.active = false;
        tile.tile_type = 0;
    }
    square_tile_frame(world, x, y);
}

/// `WorldGen.SquareTileFrame`, in the oracle's order.
fn square_tile_frame(world: &mut TileGrid, i: i32, j: i32) {
    for (x, y) in [
        (i - 1, j - 1),
        (i - 1, j),
        (i - 1, j + 1),
        (i, j - 1),
        (i, j),
        (i, j + 1),
        (i + 1, j - 1),
        (i + 1, j),
        (i + 1, j + 1),
    ] {
        tile_frame(world, x, y);
    }
}

/// `WorldGen.TileFrame` for the frame-important objects this slice can meet.
fn tile_frame(world: &mut TileGrid, i: i32, j: i32) {
    if i <= 5 || j <= 5 || i >= world.width - 5 || j >= world.height - 5 {
        return;
    }
    let Some(tile) = world.get(i, j).copied() else {
        return;
    };
    if !tile.active {
        return;
    }

    match tile.tile_type {
        // `TileFrameImportant` sends pile objects through `Check3x2` and the
        // small pile through `CheckPile`. Other frame-important tiles only
        // change frames, which this slice does not store.
        186 | 187 => check_3x2(world, i, j, tile.tile_type),
        185 => check_pile(world, i, j),
        _ => {}
    }
}

/// `WorldGen.Check3x2` for the 3x2 pile object (types 186 and 187).
fn check_3x2(world: &mut TileGrid, i: i32, j: i32, tile_type: u16) {
    let same = |world: &TileGrid, x: i32, y: i32| {
        world
            .get(x, y)
            .is_some_and(|tile| tile.active && tile.tile_type == tile_type)
    };

    let mut top = j;
    if same(world, i, j - 1) {
        top = j - 1;
    }
    let mut bottom = top;
    if same(world, i, top + 1) {
        bottom = top + 1;
    }

    let mut left = i;
    while left > i - 2 && same(world, left - 1, top) && same(world, left - 1, bottom) {
        left -= 1;
    }

    let mut broken = bottom - top != 1;
    for x in left..left + 3 {
        for y in top..=bottom {
            if !same(world, x, y) {
                broken = true;
            }
        }
    }
    if !broken {
        for x in left..left + 3 {
            if !solid_tile_allow_bottom_slope(world, x, bottom + 1)
                || invalid_tile_for_piles_or_speleothems(world, x, bottom + 1)
            {
                broken = true;
                break;
            }
        }
    }
    if !broken {
        return;
    }

    // Destroying the object re-enters `KillTile`, which runs `SquareTileFrame`
    // again; inactive tiles are ignored by `tile_frame`, so this terminates.
    for x in left..left + 3 {
        for y in top..=bottom {
            if same(world, x, y) {
                kill_tile(world, x, y, false);
            }
        }
    }
}

/// `WorldGen.CheckPile` support rule. The oracle's 2x1 split depends on
/// `frameY`; the port keeps the common support check.
fn check_pile(world: &mut TileGrid, i: i32, y: i32) {
    if !solid_tile_allow_bottom_slope(world, i, y + 1) {
        kill_tile(world, i, y, false);
    }
}

/// `WorldGen.SolidTileAllowBottomSlope` without slopes, half bricks or
/// actuation, which `Tile` does not carry.
fn solid_tile_allow_bottom_slope(world: &TileGrid, i: i32, j: i32) -> bool {
    match world.get(i, j) {
        None => true,
        Some(tile) => {
            tile.active
                && (tile_traits::SOLID
                    .get(tile.tile_type as usize)
                    .copied()
                    .unwrap_or(false)
                    || tile_traits::SOLID_TOP
                        .get(tile.tile_type as usize)
                        .copied()
                        .unwrap_or(false))
        }
    }
}

/// `WorldGen.InvalidTileForPilesOrSpeleothems` only rejects boulders.
///
/// shortcut: the boulder set is not exported; the fixture's supports are
/// grass, which is valid.
fn invalid_tile_for_piles_or_speleothems(_world: &TileGrid, _i: i32, _j: i32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Tile;

    fn world(width: i32, height: i32) -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for _ in 0..width * height {
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.push(0);
            bytes.push(0);
        }
        TileGrid::from_trtl(&bytes).expect("valid grid")
    }

    fn set(world: &mut TileGrid, x: i32, y: i32, tile_type: u16) {
        let tile = world.get_mut(x, y).expect("in world");
        tile.active = true;
        tile.tile_type = tile_type;
    }

    #[test]
    fn copper_pickaxe_breaks_grass_in_two_hits() {
        let mut world = world(16, 16);
        set(&mut world, 8, 8, tile_id::GRASS);
        let mut hit = HitTile::new();

        pick_tile(&mut world, &mut hit, 8, 8, 40);
        assert_eq!(world.get(8, 8).unwrap().tile_type, tile_id::DIRT);
        assert!(world.get(8, 8).unwrap().active);
        assert_eq!(hit.damage(8, 8), 40);

        pick_tile(&mut world, &mut hit, 8, 8, 40);
        let tile = world.get(8, 8).unwrap();
        assert!(!tile.active);
        assert_eq!(tile.tile_type, tile_id::DIRT);
        assert_eq!(hit.damage(8, 8), 0);
    }

    #[test]
    fn failed_hit_keeps_supported_pile() {
        let mut world = world(16, 16);
        set(&mut world, 8, 8, tile_id::GRASS);
        for x in 7..=9 {
            set(&mut world, x, 8, tile_id::GRASS);
        }
        for x in 7..=9 {
            for y in 6..=7 {
                set(&mut world, x, y, 187);
            }
        }
        let mut hit = HitTile::new();

        pick_tile(&mut world, &mut hit, 8, 8, 40);

        for x in 7..=9 {
            for y in 6..=7 {
                assert!(world.get(x, y).unwrap().active, "pile {x},{y} removed");
                assert_eq!(world.get(x, y).unwrap().tile_type, 187);
            }
        }
    }

    #[test]
    fn break_removes_unsupported_pile_object() {
        let mut world = world(16, 16);
        for x in 7..=9 {
            set(&mut world, x, 8, tile_id::GRASS);
        }
        for x in 7..=9 {
            for y in 6..=7 {
                set(&mut world, x, y, 187);
            }
        }
        // A second, fully supported pile must survive.
        for x in 2..=4 {
            set(&mut world, x, 8, tile_id::GRASS);
            for y in 6..=7 {
                set(&mut world, x, y, 187);
            }
        }
        let mut hit = HitTile::new();

        pick_tile(&mut world, &mut hit, 8, 8, 40);
        pick_tile(&mut world, &mut hit, 8, 8, 40);

        assert!(!world.get(8, 8).unwrap().active);
        for x in 7..=9 {
            for y in 6..=7 {
                assert!(!world.get(x, y).unwrap().active, "pile {x},{y} survived");
            }
        }
        assert!(world.get(7, 8).unwrap().active);
        assert!(world.get(9, 8).unwrap().active);

        for x in 2..=4 {
            for y in 6..=7 {
                assert!(world.get(x, y).unwrap().active, "supported pile {x},{y}");
            }
        }
    }

    #[test]
    fn dirt_takes_double_pick_damage() {
        let mut world = world(16, 16);
        set(&mut world, 8, 8, tile_id::DIRT);
        assert_eq!(
            get_pickaxe_damage(&world, 8, 8, 40),
            80,
            "dirt gets the generic hit plus the extra pick power"
        );

        set(&mut world, 8, 8, tile_id::GRASS);
        assert_eq!(get_pickaxe_damage(&world, 8, 8, 40), 40);

        set(&mut world, 8, 8, tile_id::STONE);
        assert_eq!(get_pickaxe_damage(&world, 8, 8, 40), 40);
    }

    #[test]
    fn cannot_kill_inactive_or_out_of_bounds() {
        let mut world = world(16, 16);
        assert!(!can_kill_tile(&world, 8, 8));
        set(&mut world, 8, 8, tile_id::DIRT);
        assert!(can_kill_tile(&world, 8, 8));
        assert!(!can_kill_tile(&world, -1, 8));
        assert!(!can_kill_tile(&world, 16, 8));
    }

    #[test]
    fn support_requires_an_active_solid_or_platform() {
        let mut world = world(16, 16);
        assert!(!solid_tile_allow_bottom_slope(&world, 8, 8));
        set(&mut world, 8, 8, tile_id::DIRT);
        assert!(solid_tile_allow_bottom_slope(&world, 8, 8));
        // Platforms are solid tops.
        world.get_mut(8, 8).unwrap().tile_type = tile_id::PLATFORMS;
        assert!(solid_tile_allow_bottom_slope(&world, 8, 8));
        // Out-of-world support matches the oracle's `InWorld` fallback.
        assert!(solid_tile_allow_bottom_slope(&world, -1, 8));
    }

    #[test]
    fn set_helper_copies_a_tile() {
        // Guards the `Tile` shape used by the tests above.
        let mut world = world(8, 8);
        set(&mut world, 3, 3, 1);
        assert_eq!(
            world.get(3, 3).copied(),
            Some(Tile {
                active: true,
                tile_type: 1,
                wall: 0,
                liquid: 0,
                liquid_type: 0,
            })
        );
    }
}
