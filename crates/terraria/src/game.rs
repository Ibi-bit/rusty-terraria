//! Minimal live runtime: one world, one player, one kind of NPC, fixed-step
//! input.
//!
//! This is the integration point between the verified slices. It owns the NPC
//! world state, tile edits, player physics and a tick counter. Items, lighting
//! and save/load still live outside.

use crate::math::Vec2;
use crate::mining::{pick_tile, HitTile};
use crate::npc::{self, Npc};
use crate::placement::place_tile;
use crate::player::{Input, PlayerBody};
use crate::world::{tile_traits, TileGrid};

pub struct Game {
    pub npc_world: npc::World,
    pub player: PlayerBody,
    pub hit_tiles: HitTile,
    ticks: u64,
}

impl Game {
    #[must_use]
    pub fn new(world: TileGrid, player: PlayerBody) -> Self {
        let mut npc_world = npc::World::new(world);
        spawn_blue_slime(&mut npc_world, &player);
        Self {
            npc_world,
            player,
            hit_tiles: HitTile::new(),
            ticks: 0,
        }
    }

    /// Advances one fixed simulation tick (normally 1/60 s).
    pub fn step(&mut self, input: Input) {
        self.npc_world.player_position = self.player.position;
        self.npc_world.player_velocity = self.player.velocity;
        self.npc_world.player_width = self.player.width;
        self.npc_world.player_height = self.player.height;
        self.npc_world.update_npcs();
        self.player.step_with_input(&self.npc_world.tiles, input);
        self.ticks += 1;
    }

    #[must_use]
    pub fn tiles(&self) -> &TileGrid {
        &self.npc_world.tiles
    }

    pub fn tiles_mut(&mut self) -> &mut TileGrid {
        &mut self.npc_world.tiles
    }

    pub fn mine(&mut self, x: i32, y: i32, pick_power: i32) {
        pick_tile(
            &mut self.npc_world.tiles,
            &mut self.hit_tiles,
            x,
            y,
            pick_power,
        );
    }

    pub fn place(&mut self, x: i32, y: i32, tile_type: u16) -> bool {
        place_tile(self.tiles_mut(), x, y, tile_type, false)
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

/// Spawns one Blue Slime ten tiles right of the player, standing on the first
/// solid tile below the player's feet.
fn spawn_blue_slime(npc_world: &mut npc::World, player: &PlayerBody) {
    let spawn_x = player.position.x + 10.0 * 16.0;
    let foot_y = player.position.y + player.height as f32;
    let column = ((spawn_x / 16.0) as i32).clamp(0, npc_world.tiles.width - 1);

    let mut ground_y = foot_y;
    let mut y = (foot_y / 16.0).floor() as i32;
    if y < 0 {
        y = 0;
    }
    while y < npc_world.tiles.height {
        if let Some(tile) = npc_world.tiles.get(column, y) {
            if tile.active && tile_traits::is_solid(tile.tile_type) {
                ground_y = y as f32 * 16.0;
                break;
            }
        }
        y += 1;
    }

    npc_world
        .npcs
        .push(Npc::blue_slime(Vec2::new(spawn_x, ground_y - 18.0)));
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
    fn jump_press_lifts_the_player() {
        let world = flat_world();
        let start = Vec2::new(16.0 * 4.0, 50.0 * 16.0 - 42.0);
        let mut game = Game::new(world, PlayerBody::new(start, Vec2::new(0.0, 0.0)));
        game.step(Input {
            jump: true,
            release_jump: true,
            ..Input::default()
        });
        assert!(
            game.player.position.y < start.y,
            "start {} end {} vel {}",
            start.y,
            game.player.position.y,
            game.player.velocity.y
        );
    }

    #[test]
    fn mine_removes_a_dirt_tile() {
        let world = flat_world();
        let player = PlayerBody::new(Vec2::new(16.0, 0.0), Vec2::new(0.0, 0.0));
        let mut game = Game::new(world, player);
        let tile = game.tiles().get(5, 50).unwrap();
        assert!(tile.active);
        game.mine(5, 50, 40);
        game.mine(5, 50, 40);
        game.mine(5, 50, 40);
        let tile: &Tile = game.tiles().get(5, 50).unwrap();
        assert!(!tile.active);
    }

    #[test]
    fn spawns_a_blue_slime_ten_tiles_right_on_the_ground() {
        let world = flat_world();
        let start = Vec2::new(16.0 * 4.0, 50.0 * 16.0 - 42.0);
        let game = Game::new(world, PlayerBody::new(start, Vec2::new(0.0, 0.0)));

        assert_eq!(game.npc_world.npcs.len(), 1);
        let slime = &game.npc_world.npcs[0];
        assert_eq!(slime.npc_type, crate::ids::npc::BLUE_SLIME);
        assert!(slime.active);
        assert!((slime.position.x - (start.x + 160.0)).abs() < 0.01);
        // Bottom rests on the top of the y = 50 floor.
        assert!((slime.position.y + slime.height as f32 - 50.0 * 16.0).abs() < 0.01);
    }
}
