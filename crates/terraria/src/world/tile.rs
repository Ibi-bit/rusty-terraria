//! One world tile.
//!
//! Frame coordinates, slope and the other `Tile` fields are added with the
//! collision port; only the fields the oracle hash and lookup need live here.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile {
    pub active: bool,
    pub tile_type: u16,
    pub wall: u16,
    pub liquid: u8,
    /// `Tile.liquidType()`: 0 water, 1 lava, 2 honey, 3 shimmer. The oracle
    /// hash does not pack it, but `Liquid.QuickWater` branches on it.
    pub liquid_type: u8,
}
