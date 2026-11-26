//! Minimal live runtime: one world, one player, fixed-step input.
//!
//! This is the integration point between the verified slices. It intentionally
//! owns only what the first playable build needs: tile edits, player physics
//! and a tick counter. NPCs, items, lighting and save/load still live outside.

use crate::math::Vec2;
use crate::mining::{pick_tile, HitTile};
use crate::placement::place_tile;
use crate::player::{Input, PlayerBody};
use crate::world::TileGrid;

pub struct Game {
    pub world: TileGrid,
    pub player: PlayerBody,
    pub hit_tiles: HitTile,
    ticks: u64,
}

impl Game {
    #[must_use]
    pub fn new(world: TileGrid, player: PlayerBody) -> Self {
        Self {
            world,
            player,
            hit_tiles: HitTile::new(),
            ticks: 0,
        }
    }

    /// Advances one fixed simulation tick (normally 1/60 s).
    pub fn step(&mut self, input: Input) {
        self.player.step_with_input(&self.world, input);
        self.ticks += 1;
    }

    pub fn mine(&mut self, x: i32, y: i32, pick_power: i32) {
        pick_tile(&mut self.world, &mut self.hit_tiles, x, y, pick_power);
    }

    pub fn place(&mut self, x: i32, y: i32, tile_type: u16) -> bool {
        place_tile(&mut self.world, x, y, tile_type, false)
    }

    #[must_use]
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    #[must_use]
    pub fn player_center(&self) -> Vec2 {
        Vec2::new(
            self.player.position.x + self.player.width as f32 / 2.0,
            self.player.position.y + self.player.height as f32 / 2.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{tile_traits, Tile};

    fn flat_world() -> TileGrid {
        let mut world = TileGrid::new(40, 100);
        for x in 0..40 {
            let tile = world.get_mut(x, 50).unwrap();
            tile.active = true;
            tile.tile_type = 0;
        }
        world
    }

    #[test]
    fn step_lands_and_counts_ticks() {
        let world = flat_world();
        // Top-left of a 20x42 body standing on the y=50 floor.
        let start = Vec2::new(16.0 * 4.0, 50.0 * 16.0 - 42.0);
        let mut game = Game::new(world, PlayerBody::new(start, Vec2::new(0.0, 0.0)));
        for _ in 0..120 {
            game.step(Input::default());
        }
        assert_eq!(game.ticks(), 120);
        assert!(tile_traits::is_solid(0));
        assert!(
            (game.player.position.y - start.y).abs() < 0.01,
            "start {} end {} vel {}",
            start.y,
            game.player.position.y,
            game.player.velocity.y
        );
        assert_eq!(game.player.velocity.y, 0.0);
    }

    #[test]
    fn right_input_moves_the_player() {
        let world = flat_world();
        let start = Vec2::new(16.0 * 4.0, 50.0 * 16.0 - 42.0);
        let mut game = Game::new(world, PlayerBody::new(start, Vec2::new(0.0, 0.0)));
        for _ in 0..30 {
            game.step(Input::new(false, true, false, false, false));
        }
        assert!(game.player.position.x > start.x + 1.0);
        assert!(game.player.velocity.x > 0.0);
    }

    #[test]
    fn mine_removes_a_dirt_tile() {
        let world = flat_world();
        let player = PlayerBody::new(Vec2::new(16.0, 0.0), Vec2::new(0.0, 0.0));
        let mut game = Game::new(world, player);
        let tile = game.world.get(5, 50).unwrap();
        assert!(tile.active);
        game.mine(5, 50, 40);
        game.mine(5, 50, 40);
        game.mine(5, 50, 40);
        let tile: &Tile = game.world.get(5, 50).unwrap();
        assert!(!tile.active);
    }
}
