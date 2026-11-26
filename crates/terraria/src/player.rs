//! Minimal player body: horizontal movement, jumping, gravity and tile
//! collision.
//!
//! This is the dry slice of `Player.Update` used by the oracle harness: per
//! tick it applies the control bits, runs `HorizontalMovement` and
//! `JumpMovement`, adds gravity, then `DryCollision` moves the body and
//! resolves it against solid tiles. Slopes, platforms, half bricks, mounts,
//! wings and step-up/down are absent.
//!
//! shortcut: solidity is the small `Main.tileSolid` subset in `is_solid`, and
//! tiles are full-size blocks with `frameY == 0`; upgrade when `Tile` carries
//! slopes, half bricks, frame data and actuation. The `DryCollision` substep
//! path is skipped because the direct path applies while speed stays under
//! `min(16, width - 0.5, height - 0.5) == 16`.

use crate::world::{tile_traits, TileGrid};

/// `Player.defaultGravity`.
const GRAVITY: f32 = 0.4;
/// `Player.Update` sets `maxFallSpeed = 10f` then adds `0.01f`.
const MAX_FALL_SPEED: f32 = 10.0 + 0.01;
/// `Player.jumpSpeed`.
const JUMP_SPEED: f32 = 5.01;
/// `Player.jumpHeight`.
const JUMP_HEIGHT: i32 = 15;
/// `Player.originalRunSpeed`; `maxRunSpeed` and `accRunSpeed` reset to it.
const MAX_RUN_SPEED: f32 = 3.0;
/// `Player.runAcceleration`.
const RUN_ACCELERATION: f32 = 0.08;
/// `Player.runSlowdown`.
const RUN_SLOWDOWN: f32 = 0.2;
/// `Player.gravDir` is 1 for this slice.
const GRAV_DIR: i32 = 1;
/// Tile size in pixels.
const TILE: i32 = 16;

/// A two-dimensional `f32` vector, matching XNA's `Vector2` field layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// One harness frame of controls.
///
/// `release_jump` mirrors `OracleHarness.Apply`, which writes
/// `player.releaseJump = !controlJump` before `Player.Update`. In live play
/// the latch lives only inside `Player`, but the recorded scenario includes
/// this override, so the input carries it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub up: bool,
    pub down: bool,
    pub release_jump: bool,
}

impl Input {
    #[must_use]
    pub fn new(left: bool, right: bool, jump: bool, up: bool, down: bool) -> Self {
        Self {
            left,
            right,
            jump,
            up,
            down,
            release_jump: !jump,
        }
    }
}

/// The part of `Player` that moves through the world.
#[derive(Clone, Debug)]
pub struct PlayerBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub width: i32,
    pub height: i32,
    pub direction: i32,
    pub jump: i32,
    release_jump: bool,
}

impl PlayerBody {
    #[must_use]
    pub fn new(position: Vec2, velocity: Vec2) -> Self {
        Self {
            position,
            velocity,
            // `Player.ResetEffects`: width = 20, height = 42.
            width: 20,
            height: 42,
            // `Player.direction` and `Player.jump` start at 1 and 0.
            direction: 1,
            jump: 0,
            release_jump: true,
        }
    }

    /// One oracle `Player.Update` tick with no input.
    pub fn step(&mut self, world: &TileGrid) {
        self.step_with_input(world, Input::new(false, false, false, false, false));
    }

    /// One oracle `Player.Update` tick with harness controls.
    pub fn step_with_input(&mut self, world: &TileGrid, input: Input) {
        // `OracleHarness.Apply` writes the release latches before `Update`.
        self.release_jump = input.release_jump;

        self.horizontal_movement(input);
        self.jump_movement(input);

        self.velocity.y += GRAVITY;
        if self.velocity.y > MAX_FALL_SPEED {
            self.velocity.y = MAX_FALL_SPEED;
        }

        // `DryCollision` takes its direct path while speed stays under 16 px.
        let collision = tile_collision(
            world,
            self.position,
            self.velocity,
            self.width,
            self.height,
            input.down,
        );
        self.velocity = collision.velocity;
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        if collision.up && GRAV_DIR == 1 {
            self.velocity.y = 0.01;
            self.jump = 0;
        }
    }

    /// `Player.HorizontalMovement` with no wind, mounts, dashes or items.
    fn horizontal_movement(&mut self, input: Input) {
        let turn = i32::from(input.right) - i32::from(input.left);
        if turn != 0 {
            // `ChangeDir`: pulley is off, so only the facing changes.
            self.direction = turn;
        }

        // Branches 3 and 4 are unreachable while `accRunSpeed == maxRunSpeed`.
        if input.left && self.velocity.x > -MAX_RUN_SPEED {
            if self.velocity.x > RUN_SLOWDOWN {
                self.velocity.x -= RUN_SLOWDOWN;
            }
            self.velocity.x -= RUN_ACCELERATION;
        } else if input.right && self.velocity.x < MAX_RUN_SPEED {
            if self.velocity.x < -RUN_SLOWDOWN {
                self.velocity.x += RUN_SLOWDOWN;
            }
            self.velocity.x += RUN_ACCELERATION;
        } else if self.velocity.y == 0.0 {
            if self.velocity.x > RUN_SLOWDOWN {
                self.velocity.x -= RUN_SLOWDOWN;
            } else if self.velocity.x < -RUN_SLOWDOWN {
                self.velocity.x += RUN_SLOWDOWN;
            } else {
                self.velocity.x = 0.0;
            }
        } else if !PORTAL_PHYSICS_ENABLED {
            // The oracle compares in `double` here.
            if f64::from(self.velocity.x) > f64::from(RUN_SLOWDOWN) * 0.5 {
                self.velocity.x -= RUN_SLOWDOWN * 0.5;
            } else if f64::from(self.velocity.x) < f64::from(-RUN_SLOWDOWN) * 0.5 {
                self.velocity.x += RUN_SLOWDOWN * 0.5;
            } else {
                self.velocity.x = 0.0;
            }
        }
    }

    /// `Player.JumpMovement` for a player with no mount, wings or swim gear.
    fn jump_movement(&mut self, input: Input) {
        if input.jump {
            if self.jump > 0 {
                if self.velocity.y == 0.0 {
                    self.jump = 0;
                } else {
                    self.velocity.y = -JUMP_SPEED * GRAV_DIR as f32;
                    self.jump -= 1;
                }
            } else if self.velocity.y == 0.0 && self.release_jump {
                self.velocity.y = -JUMP_SPEED * GRAV_DIR as f32;
                self.jump = JUMP_HEIGHT;
            }
            self.release_jump = false;
        } else {
            self.jump = 0;
            self.release_jump = true;
        }
    }
}

/// `Player.PortalPhysicsEnabled` (`Main.netMode == 2`).
const PORTAL_PHYSICS_ENABLED: bool = false;

/// Result of `Collision.TileCollision` that the player reads back.
struct Collision {
    velocity: Vec2,
    up: bool,
}

/// `Collision.TileCollision` for full solid tiles and full-size platforms.
fn tile_collision(
    world: &TileGrid,
    position: Vec2,
    velocity: Vec2,
    width: i32,
    height: i32,
    fall_through: bool,
) -> Collision {
    let mut result = velocity;
    let mut up = false;
    let target = Vec2::new(position.x + velocity.x, position.y + velocity.y);

    let start_x = ((position.x / TILE as f32) as i32 - 1).clamp(0, world.width - 1);
    let end_x = (((position.x + width as f32) / TILE as f32) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / TILE as f32) as i32 - 1).clamp(0, world.height - 40);
    let end_y =
        (((position.y + height as f32) / TILE as f32) as i32 + 2).clamp(0, world.height - 40);

    // `num` is a left/right hit column, `num3`/`num4` the last vertical hit.
    let mut num = -1;
    let mut num2 = -1;
    let mut num3 = -1;
    let mut num4 = -1;
    let mut floor_y = (end_y + 3) as f32 * TILE as f32;

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            if !tile.active {
                continue;
            }

            let solid_top = tile_traits::SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false);
            // `tileSolidTop[type] && frameY == 0` makes platforms collidable.
            let solid = tile_traits::is_solid(tile.tile_type) || solid_top;
            if !solid {
                continue;
            }

            let tile_x = (x * TILE) as f32;
            let tile_y = (y * TILE) as f32;
            // `halfBrick()` is absent, so the tile is the full 16 px.
            let tile_height = TILE as f32;
            if !(target.x + width as f32 > tile_x
                && target.x < tile_x + TILE as f32
                && target.y + height as f32 > tile_y
                && target.y < tile_y + tile_height)
            {
                continue;
            }

            if position.y + height as f32 <= tile_y {
                // Landing from above. `fall2` is false, so the platform guard
                // reduces to this.
                if (!(solid_top && fall_through) || velocity.y > 1.0) && floor_y > tile_y {
                    num3 = x;
                    num4 = y;
                    if num3 != num {
                        result.y = tile_y - (position.y + height as f32);
                        floor_y = tile_y;
                    }
                }
            } else if position.x + width as f32 <= tile_x && !solid_top {
                // Moving right into the tile's left face.
                num = x;
                num2 = y;
                if num2 != num4 {
                    result.x = tile_x - (position.x + width as f32);
                }
                if num3 == num {
                    result.y = velocity.y;
                }
            } else if position.x >= tile_x + TILE as f32 && !solid_top {
                // Moving left into the tile's right face.
                num = x;
                num2 = y;
                if num2 != num4 {
                    result.x = tile_x + TILE as f32 - position.x;
                }
                if num3 == num {
                    result.y = velocity.y;
                }
            } else if position.y >= tile_y + tile_height && !solid_top {
                // Hitting the tile from below.
                up = true;
                num3 = x;
                num4 = y;
                result.y = tile_y + tile_height - position.y + 0.01;
                if num4 == num2 {
                    result.x = velocity.x;
                }
            }
        }
    }

    Collision {
        velocity: result,
        up,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a TRTL fixture with one solid row at `floor_y`.
    fn grid(width: i32, height: i32, floor_y: i32) -> TileGrid {
        grid_with(width, height, floor_y, &[])
    }

    /// Builds a TRTL fixture with a floor row and extra solid `(x, y)` tiles.
    fn grid_with(width: i32, height: i32, floor_y: i32, walls: &[(i32, i32)]) -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for x in 0..width {
            for y in 0..height {
                let active = y == floor_y || walls.contains(&(x, y));
                bytes.extend_from_slice(&1u16.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(active));
            }
        }
        TileGrid::from_trtl(&bytes).expect("valid test grid")
    }

    #[test]
    fn falls_and_lands_on_a_solid_row() {
        let world = grid(4, 100, 50);
        let mut body = PlayerBody::new(Vec2::ZERO, Vec2::ZERO);
        for _ in 0..100 {
            body.step(&world);
        }

        assert_eq!(body.position.y, 50.0 * TILE as f32 - body.height as f32);
        assert_eq!(body.velocity.y, 0.0);
    }

    #[test]
    fn a_fresh_jump_press_lifts_the_body() {
        let world = grid(4, 100, 50);
        let mut body = PlayerBody::new(Vec2::new(32.0, 758.0), Vec2::ZERO);
        // A live first press still has last tick's release latch set.
        let input = Input {
            jump: true,
            release_jump: true,
            ..Input::default()
        };
        body.step_with_input(&world, input);

        assert_eq!(body.velocity.y, -JUMP_SPEED + GRAVITY);
        assert_eq!(body.jump, JUMP_HEIGHT);
        assert!(body.position.y < 758.0);
    }

    #[test]
    fn holding_jump_without_a_release_does_not_jump() {
        // The harness sets `releaseJump = !controlJump`, so the first held
        // tick sees no release and cannot start a jump.
        let world = grid(4, 100, 50);
        let mut body = PlayerBody::new(Vec2::new(32.0, 758.0), Vec2::ZERO);
        body.step_with_input(&world, Input::new(false, false, true, false, false));

        assert_eq!(body.position.y, 758.0);
        assert_eq!(body.velocity.y, 0.0);
        assert_eq!(body.jump, 0);
    }

    #[test]
    fn walking_left_stops_at_a_wall() {
        let world = grid_with(8, 100, 50, &[(5, 47), (5, 48), (5, 49)]);
        let mut body = PlayerBody::new(Vec2::new(97.0, 758.0), Vec2::new(-3.0, 0.0));
        body.step_with_input(&world, Input::new(true, false, false, false, false));

        assert_eq!(body.position.x, 96.0);
        assert_eq!(body.velocity.x, -1.0);
        assert_eq!(body.position.y, 758.0);
    }

    #[test]
    fn walking_right_stops_at_a_wall() {
        let world = grid_with(8, 100, 50, &[(5, 47), (5, 48), (5, 49)]);
        let mut body = PlayerBody::new(Vec2::new(58.0, 758.0), Vec2::new(3.0, 0.0));
        body.step_with_input(&world, Input::new(false, true, false, false, false));

        assert_eq!(body.position.x, 60.0);
        assert_eq!(body.velocity.x, 2.0);
        assert_eq!(body.position.y, 758.0);
    }

    #[test]
    fn a_rising_body_bumps_its_head() {
        let world = grid_with(8, 100, 50, &[(3, 40)]);
        let collision = tile_collision(
            &world,
            Vec2::new(48.0, 658.0),
            Vec2::new(0.0, -4.0),
            20,
            42,
            false,
        );

        assert!(collision.up);
        // Ceiling tile bottom (40 * 16 + 16) minus the body top, plus 0.01.
        assert_eq!(collision.velocity.y, 656.0 - 658.0 + 0.01);
        assert_eq!(collision.velocity.x, 0.0);
    }
}
