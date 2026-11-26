//! Prints the FNV tile hash of a TRTL snapshot.
//!
//! Usage: cargo run -p terraria --example tile_hash -- /tmp/wg8-a.trtl

fn main() {
	let path = std::env::args().nth(1).expect("usage: tile_hash <file.trtl>");
	let bytes = std::fs::read(&path).expect("read snapshot");
	let grid = terraria::world::TileGrid::from_trtl(&bytes).expect("parse TRTL");
	println!("{:016x}", grid.tile_hash());
}
