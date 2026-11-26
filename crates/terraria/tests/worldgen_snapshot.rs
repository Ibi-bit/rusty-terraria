use std::fs;

use terraria::world::TileGrid;

#[test]
fn terrain_snapshot_matches_oracle() {
	let Ok(path) = std::env::var("ORACLE_WORLDGEN") else {
		return;
	};
	let grid = TileGrid::from_trtl(&fs::read(path).unwrap()).unwrap();
	assert_eq!(grid.width, 4200);
	assert_eq!(grid.height, 1200);
	assert_eq!(grid.tile_hash(), 0xf0e3_bf8e_fdd4_9545);
}
