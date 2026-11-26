//! Dirt-block placement from `WorldGen.PlaceTile`.
//!
//! This is the dry slice of `WorldGen.PlaceTile` used by the `-place`
//! oracle scenario: a dirt block is placed into one empty tile each tick.
//! Only the solid default-placement path and its empty-tile support check are
//! ported.
//!
//! shortcut: other tile types, torches/plants/multi-tile objects, player and
//! NPC overlap in `Collision.EmptyTile`, and the frame coordinates written by
//! `SquareTileFrame` are absent. Framing changes only `frameX`/`frameY`, which
//! the dump hash does not include, and this recording produces no tile-type
//! changes from it. Upgrade when another placement type is recorded or `Tile`
//! grows frame data.

use crate::ids::tile as tile_id;
use crate::world::TileGrid;

/// `WorldGen.PlaceTile(i, j, Type)` for `Type == Dirt`.
///
/// Returns whether the tile became active, matching the oracle's `result`.
/// `forced` mirrors the oracle's `forced` argument; the recording passes
/// `false`.
pub fn place_tile(world: &mut TileGrid, x: i32, y: i32, tile_type: u16, forced: bool) -> bool {
    if tile_type >= tile_id::COUNT || tile_type != tile_id::DIRT {
        return false;
    }
    let Some(tile) = world.get_mut(x, y) else {
        return false;
    };

    // `Collision.EmptyTile` also rejects active players and NPCs overlapping
    // the target. The placement scenario has neither on the target tile.
    let empty = !tile.active;
    if !(forced || empty) {
        return false;
    }

    if !tile.active {
        // `tile.Clear(Tile | TilePaint | Slope)`: wall and liquid survive.
        tile.tile_type = 0;
        tile.active = false;
    }

    // The default placement branch for a plain solid tile.
    tile.active = true;
    tile.tile_type = tile_type;

    // `SquareTileFrame` only rewrites frame coordinates in this slice.
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Tile;

    fn grid() -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&5i32.to_le_bytes());
        bytes.extend_from_slice(&5i32.to_le_bytes());
        for _ in 0..25 {
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.extend_from_slice(&0u16.to_le_bytes());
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
