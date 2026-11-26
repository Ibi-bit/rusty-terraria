//! World tile data.
//!
//! Tiles are the collision and hashing substrate of the world. Storage matches
//! the oracle: `Main.tile[x, y]` is x-major, and the hash walks x outside y.

pub mod tile;
pub mod tile_grid;

pub use tile::Tile;
pub use tile_grid::{TileGrid, TrtlError};

pub mod seed;

pub mod tile_traits;

#[cfg(test)]
mod tests {
	use super::tile_traits;

	#[test]
	fn matches_oracle_collision_flags() {
		assert!(tile_traits::is_solid(0)); // dirt
		assert!(tile_traits::is_solid(1)); // stone
		assert!(!tile_traits::is_solid(4)); // torch
		assert!(tile_traits::SOLID_TOP[19]); // platform
		assert!(!tile_traits::SOLID[19]);
	}
}
