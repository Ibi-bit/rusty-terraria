//! World tile data.
//!
//! Tiles are the collision and hashing substrate of the world. Storage matches
//! the oracle: `Main.tile[x, y]` is x-major, and the hash walks x outside y.

pub mod tile;
pub mod tile_grid;

pub use tile::Tile;
pub use tile_grid::{TileGrid, TrtlError};

pub mod seed;
