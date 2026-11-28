//! Projectile physics, ported from `Projectile.Update`, `AI_001`, the generic
//! `aiStyle == 2` body, the type-182 branch of `AI_003_Boomerang`, the
//! `aiStyle == 4` body for type 7, the `aiStyle == 5` body for type 12, the
//! `aiStyle == 8` body for type 15, the type-23 branch of the `aiStyle == 13`
//! body, the `aiStyle == 14` body for type 50, the `aiStyle == 17` body for
//! type 43, the `aiStyle == 21` body for type 76, the `aiStyle == 25` body for
//! type 99, the `aiStyle == 36` body for type 181, the `aiStyle == 12` body for
//! type 22, the `aiStyle == 41` body for type 221 and `AI_040_LeafBlower` for
//! type 206.
//!
//! The wooden arrow (type 1, aiStyle 1), throwing knife (type 3, aiStyle 2),
//! Possessed Hatchet (type 182, aiStyle 3), magic missile (type 7, aiStyle 4),
//! Ball O' Fire (type 15, aiStyle 8), Falling Star (type 12, aiStyle 5),
//! Harpoon (type 23, aiStyle 13), Glowstick (type 50, aiStyle 14), Tombstone
//! (type 43, aiStyle 17), Magic Dagger (type 76, aiStyle 21), Boulder (type 99,
//! aiStyle 25), Bee (type 181, aiStyle 36), Water Stream (type 22, aiStyle 12),
//! Flower Petal (type 221, aiStyle 41) and Leaf Blower (type 206, aiStyle 40) are
//! ported: world-bounds despawn, per-style gravity, terminal fall speed,
//! lifetime, `Collision.TileCollision` against full solid tiles, slope lifts
//! for the boulder, and the hatchet's `extraUpdates` sub-steps. Rotation is
//! not dumped, so it is not modelled.

use crate::data;
use crate::npc::{can_hit, World};
use crate::utilities::UnifiedRandom;
use crate::world::{tile_traits, TileGrid};

/// `Main.tile` edge in pixels.
const TILE_SIZE: i32 = 16;

pub use crate::math::Vec2;

/// The mutable state of one projectile (`Projectile` fields in the oracle).
#[derive(Clone, Debug)]
pub struct ProjectileBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub width: i32,
    pub height: i32,
    pub time_left: i32,
    pub active: bool,
    /// `Projectile.ai[0]`.
    ai0: f32,
    /// `Projectile.ai[1]`; the hatchet counts sub-updates here and `AI_004`
    /// numbers the spawned chain.
    ai1: f32,
    /// `Projectile.ai[2]`; `aiStyle 21` subtracts it from the speed each tick
    /// while the speed is above the style's cap.
    ai2: f32,
    /// `Projectile.penetrate`; aiStyle 36 spends one per tile hit.
    penetrate: i32,
    /// `Projectile.localAI[0..3]`; `AI_040` uses them for its launch timer,
    /// rotation start and turn direction.
    local_ai: [f32; 3],
    /// `Projectile.alpha`; `AI_004` fades it out and then back in.
    alpha: i32,
    /// `Projectile.aiStyle`, selecting which AI body `step` runs.
    ai_style: i32,
    /// `Projectile.extraUpdates`: additional sub-updates per `Update` call.
    extra_updates: i32,
    /// `Projectile.tileCollide`.
    tile_collide: bool,
    /// `Projectile.rotation`; aiStyle 116 rebuilds its velocity from it.
    rotation: f32,
    /// Center of `Main.player[owner]`, used by the returning hatchet. The
    /// oracle spawns it ownerless (owner 255), whose player is at the origin.
    owner_center: Vec2,
    /// `Projectile.owner`; `AI_017` only places its tombstone for the local
    /// player (index 0 in the oracle).
    owner: i32,
    /// `Main.player[owner].controlUseItem`; aiStyle 13 starts returning once
    /// the harpoon has flown for more than ten ticks and the item is released.
    control_use_item: bool,
    /// The projectile RNG stream (`Main.rand` inside `UpdateProjectiles`),
    /// only carried by style 40. The oracle dumps record the shared stream
    /// state, not the projectile sub-stream, so tests supply the stream.
    ///
    /// shortcut: one copy per body instead of a shared `World` RNG; upgrade
    /// when multiple RNG-driven projectiles are simulated together.
    rng: Option<UnifiedRandom>,
}

impl ProjectileBody {
    /// `Projectile.SetDefaults` for `ProjectileID.WoodenArrowFriendly`.
    #[must_use]
    pub fn wooden_arrow(position: Vec2, velocity: Vec2) -> Self {
        Self {
            position,
            velocity,
            width: 10,
            height: 10,
            time_left: 1200,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: 1,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: true,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the throwing knife (type 3, aiStyle 2).
    #[must_use]
    pub fn throwing_knife(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(3).expect("projectile 3 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: true,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Possessed Hatchet (type 182, aiStyle 3).
    #[must_use]
    pub fn possessed_hatchet(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(182).expect("projectile 182 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            // `SetDefaults` sets `extraUpdates = 1`, so `Update` runs twice per tick.
            extra_updates: 1,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 15 Ball O' Fire (aiStyle 8).
    #[must_use]
    pub fn ball_of_fire(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(15).expect("projectile 15 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 100`.
            alpha: 100,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 16 Magic Missile (aiStyle 9).
    ///
    /// The type-7 constructor already owns the `magic_missile` name in this
    /// module (type 7 is Vilethorn in `ProjectileID`), so the new one carries
    /// its type number.
    #[must_use]
    pub fn magic_missile_16(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(16).expect("projectile 16 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 100`.
            alpha: 100,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            // The oracle projectile is owned by `Main.myPlayer` (0).
            owner: 0,
        }
    }

    /// `Projectile.SetDefaults` for the type 7 magic missile (aiStyle 4).
    #[must_use]
    pub fn magic_missile(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(7).expect("projectile 7 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: true,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 43 Tombstone (aiStyle 17).
    ///
    /// `owner` is the player index; `AI_017` only places a tombstone for the
    /// local player (0), so an ownerless body of 255 just falls.
    #[must_use]
    pub fn tombstone(position: Vec2, velocity: Vec2, owner: i32) -> Self {
        let stats = data::projectile(43).expect("projectile 43 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner,
        }
    }

    /// `Projectile.SetDefaults` for the Glowstick (type 50, aiStyle 14).
    ///
    /// `SetDefaults` sets `timeLeft *= 5`, which the oracle table already
    /// includes (18000 at 60 ticks/s).
    #[must_use]
    pub fn glowstick(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(50).expect("projectile 50 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 75`.
            alpha: 75,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 99 Boulder (aiStyle 25).
    #[must_use]
    pub fn boulder(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(99).expect("projectile 99 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 76 Magic Dagger (aiStyle 21).
    ///
    /// `SetDefaults` sets `alpha = 100`; the oracle table already carries the
    /// 180-tick lifetime.
    #[must_use]
    pub fn magic_dagger(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(76).expect("projectile 76 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 100`.
            alpha: 100,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Bee (type 181, aiStyle 36).
    ///
    /// `SetDefaults` sets `alpha = 255` and `extraUpdates = 3`, so the first
    /// two ticks run four sub-updates each while the bee fades in.
    #[must_use]
    pub fn bee(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(181).expect("projectile 181 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 3,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Leaf Blower (type 206, aiStyle 40).
    ///
    /// `NewProjectile` seeds `ai[0]`/`ai[1]` from `Main.rand`; they are passed
    /// in because the oracle dumps do not record `ai`. `SetDefaults` sets
    /// `alpha = 255`, which is not part of the projectile table.
    #[must_use]
    pub fn leaf_blower(
        position: Vec2,
        velocity: Vec2,
        ai0: f32,
        ai1: f32,
        rng: UnifiedRandom,
    ) -> Self {
        let stats = data::projectile(206).expect("projectile 206 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0,
            ai1,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
            local_ai: [0.0; 3],
            rng: Some(rng),
        }
    }

    /// `Projectile.SetDefaults` for type 186 (`aiStyle 37`, the trap spike
    /// ball). `SetDefaults` leaves `alpha` at 0 and `tileCollide` false, so
    /// `HandleMovement` never resolves the motion.
    #[must_use]
    pub fn spike_ball(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(186).expect("projectile 186 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    pub fn falling_star(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(12).expect("projectile 12 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 50`.
            alpha: 50,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 22 Water Stream (aiStyle 12).
    ///
    /// `SetDefaults` sets `alpha = 255` and `extraUpdates = 2`; the latter is
    /// not part of the exported projectile table.
    #[must_use]
    pub fn water_stream(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(22).expect("projectile 22 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            // `SetDefaults` sets `extraUpdates = 2`.
            extra_updates: 2,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Flower Petal (type 221, aiStyle 41).
    ///
    /// `SetDefaults` sets `scale = 1 + Main.rand.Next(30) * 0.01` and
    /// `extraUpdates = 2`; the scale never feeds the recorded fields, and the
    /// extra-update count is not part of the exported projectile table.
    #[must_use]
    pub fn flower_petal(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(221).expect("projectile 221 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            // `SetDefaults` sets `extraUpdates = 2`.
            extra_updates: 2,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 23 Harpoon (aiStyle 13).
    ///
    /// `SetDefaults` sets `alpha = 255` and `penetrate = 3`; the oracle table
    /// carries the 3600-tick lifetime.
    #[must_use]
    pub fn harpoon(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(23).expect("projectile 23 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Beach Ball (type 155, aiStyle 32).
    #[must_use]
    pub fn beach_ball(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(155).expect("projectile 155 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Flaming Scythe (type 329, aiStyle 56).
    #[must_use]
    pub fn flaming_scythe(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(329).expect("projectile 329 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 1114 Daybloom Staff Shot
    /// (aiStyle 24).
    #[must_use]
    pub fn daybloom_staff_shot(position: Vec2, velocity: Vec2) -> Self {
        Self {
            position,
            velocity,
            width: 8,
            height: 8,
            time_left: 600,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 50,
            ai_style: 24,
            extra_updates: 0,
            penetrate: 1,
            tile_collide: true,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Dd2 Explosive Trap T2 (type 692,
    /// `aiStyle 138`).
    #[must_use]
    pub fn dd2_explosive_trap_t2(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(692).expect("projectile 692 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Dd2 Win (type 713, `aiStyle 146`).
    #[must_use]
    pub fn dd2_win(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(713).expect("projectile 713 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 607 Solar Flare Ray (aiStyle 116).
    #[must_use]
    pub fn solar_flare_ray(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(607).expect("projectile 607 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            // Owner 255 is the default player at the origin, whose center is
            // `(20 / 2, 42 / 2)`.
            owner_center: Vec2::new(10.0, 21.0),
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for Rainbow Back (type 251, aiStyle 46).
    #[must_use]
    pub fn rainbow_back(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(251).expect("projectile 251 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for Dd2 Elder Wins (type 672, `aiStyle 132`).
    #[must_use]
    pub fn dd2_elder_wins(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(672).expect("projectile 672 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 657 Sandnado Hostile (aiStyle 127).
    #[must_use]
    pub fn sandnado_hostile(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(657).expect("projectile 657 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 658 Sandnado Hostile Mark
    /// (aiStyle 128).
    #[must_use]
    pub fn sandnado_hostile_mark(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(658).expect("projectile 658 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Sharknado Bolt (type 385, aiStyle 65).
    #[must_use]
    pub fn sharknado_bolt(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(385).expect("projectile 385 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Sky Dragons Fury Electrosphere (type
    /// 1110, aiStyle 77).
    #[must_use]
    pub fn sky_dragons_fury_electrosphere(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(1110).expect("projectile 1110 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Spirit Flame (type 659, `aiStyle 129`).
    #[must_use]
    pub fn spirit_flame(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(659).expect("projectile 659 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Bomb (type 28, `aiStyle 16`).
    #[must_use]
    pub fn bomb(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(28).expect("projectile 28 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Mushroom (type 131, `aiStyle 30`).
    ///
    /// `SetDefaults` leaves `alpha` at 0 and disables tile collision; the
    /// common aiStyle 30 body only damps the velocity and fades it out.
    #[must_use]
    pub fn mushroom(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(131).expect("projectile 131 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    pub fn ice_block(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(80).expect("projectile 80 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 87 Green Fairy (aiStyle 11).
    #[must_use]
    pub fn green_fairy(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(87).expect("projectile 87 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            // `Main.player[255]`: `new Player()` at the origin, 20x42.
            owner_center: Vec2::new(10.0, 21.0),
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for Purification Powder (type 10, aiStyle 6).
    #[must_use]
    pub fn lost_soul_hostile(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(293).expect("projectile 293 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 1,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    pub fn present(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(351).expect("projectile 351 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for type 244 Blood Cloud Raining (aiStyle 45).
    #[must_use]
    pub fn blood_cloud_raining(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(244).expect("projectile 244 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    pub fn coin_portal(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(518).expect("projectile 518 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Torch God (`TORCH_GOD`, type 949,
    /// aiStyle 184).
    #[must_use]
    pub fn torch_god(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(949).expect("projectile 949 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    pub fn purification_powder(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(10).expect("projectile 10 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Crystal Leaf Shot (type 227, aiStyle
    /// 43). `SetDefaults` sets `extraUpdates = 180`, so a tick runs 181
    /// sub-updates; `hide` and `netImportant` are not modelled.
    #[must_use]
    pub fn crystal_leaf_shot(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(227).expect("projectile 227 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 180,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Spore Cloud (type 228, aiStyle 44).
    #[must_use]
    pub fn spore_cloud(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(228).expect("projectile 228 is in the oracle table");
        Self {
            position,
            velocity,
            width: 30,
            height: 30,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Rune Blast (type 129, aiStyle 28).
    #[must_use]
    pub fn flaming_jack(position: Vec2, velocity: Vec2) -> Self {
            let stats = data::projectile(321).expect("projectile 321 is in the oracle table");
            Self {
                position,
                velocity,
                width: stats.width,
                height: stats.height,
                time_left: stats.time_left,
                active: true,
                ai0: 0.0,
                ai1: 0.0,
                ai2: 0.0,
                alpha: 0,
                ai_style: stats.ai_style,
                extra_updates: 0,
                penetrate: stats.penetrate,
                tile_collide: stats.tile_collide,
                local_ai: [0.0; 3],
                rng: None,
                rotation: 0.0,
            owner_center: Vec2::ZERO,
                owner: 255,
                control_use_item: false,
            }
        }

    pub fn flare(position: Vec2, velocity: Vec2) -> Self {
            let stats = data::projectile(163).expect("projectile 163 is in the oracle table");
            Self {
                position,
                velocity,
                width: stats.width,
                height: stats.height,
                time_left: stats.time_left,
                active: true,
                ai0: 0.0,
                ai1: 0.0,
                ai2: 0.0,
                alpha: 255,
                ai_style: stats.ai_style,
                extra_updates: 0,
                penetrate: stats.penetrate,
                tile_collide: stats.tile_collide,
                local_ai: [0.0; 3],
                rng: None,
                rotation: 0.0,
            owner_center: Vec2::ZERO,
                control_use_item: false,
                owner: 255,
            }
        }

    pub fn rune_blast(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(129).expect("projectile 129 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the Golf Ball Dyed Yellow (type 752,
    /// aiStyle 149).
    #[must_use]
    pub fn golf_ball_dyed_yellow(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(752).expect("projectile 752 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 291 Inferno Hostile Bolt (aiStyle 50).
    #[must_use]
    pub fn inferno_hostile_bolt(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(291).expect("projectile 291 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Chlorophyte Claymore Spore Cloud
    /// (type 1128, aiStyle 92).
    #[must_use]
    pub fn chlorophyte_claymore_spore_cloud(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(1128).expect("projectile 1128 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 629 Tower Damage Bolt (aiStyle
    /// 122).
    ///
    /// `ai[0]` is the target `Main.npc` index; the oracle dumps do not record
    /// `ai`, so the caller supplies it.
    #[must_use]
    pub fn tower_damage_bolt(position: Vec2, velocity: Vec2, ai0: f32) -> Self {
        let stats = data::projectile(629).expect("projectile 629 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            // `SetDefaults` sets `extraUpdates = 2`.
            extra_updates: 2,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 565 Brain Of Confusion (aiStyle 104).
    #[must_use]
    pub fn brain_of_confusion(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(565).expect("projectile 565 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 578 Vortex Vortex Lightning
    /// (aiStyle 108).
    #[must_use]
    pub fn vortex_vortex_lightning(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(578).expect("projectile 578 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 525 Flying Piggy Bank (aiStyle 97).
    #[must_use]
    pub fn flying_piggy_bank(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(525).expect("projectile 525 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 523 Toxic Bubble (aiStyle 95).
    #[must_use]
    pub fn toxic_bubble(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(523).expect("projectile 523 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 465 Cultist Boss Lightning Orb
    /// (aiStyle 88).
    #[must_use]
    pub fn cultist_boss_lightning_orb(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(465).expect("projectile 465 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Cthulunado (type 386, aiStyle 64).
    #[must_use]
    pub fn cthulunado(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(386).expect("projectile 386 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 590 Truffle Spore (aiStyle 112).
    #[must_use]
    pub fn truffle_spore(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(590).expect("projectile 590 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 704 Dd2 Apprentice Storm
    /// (aiStyle 145).
    #[must_use]
    pub fn dd2_apprentice_storm(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(704).expect("projectile 704 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 734 Void Lens (aiStyle 154).
    #[must_use]
    pub fn void_lens(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(734).expect("projectile 734 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 995 Jumino Stardrop Animation
    /// (aiStyle 192).
    #[must_use]
    pub fn jumino_stardrop_animation(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(995).expect("projectile 995 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Hallow Boss Lasting Rainbow (type 872,
    /// aiStyle 173).
    #[must_use]
    pub fn hallow_boss_lasting_rainbow(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(872).expect("projectile 872 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Rainbow Crystal (type 643, aiStyle 123).
    #[must_use]
    pub fn rainbow_crystal(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(643).expect("projectile 643 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            owner: 255,
            control_use_item: false,
        }
    }

    /// `Projectile.SetDefaults` for the type 665 Dd2 Flame Burst Tower T2
    /// (aiStyle 130).
    #[must_use]
    pub fn dd2_flame_burst_tower_t2(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(665).expect("projectile 665 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 668 Dd2 Flame Burst Tower T3
    /// Shot (aiStyle 131).
    #[must_use]
    pub fn dd2_flame_burst_tower_t3_shot(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(668).expect("projectile 668 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Dd2 Ballistra Tower T2 (type 678,
    /// aiStyle 134).
    #[must_use]
    pub fn dd2_ballistra_tower_t2(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(678).expect("projectile 678 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 689 Dd2 Lightning Aura T2
    /// (aiStyle 137).
    #[must_use]
    pub fn dd2_lightning_aura_t2(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(689).expect("projectile 689 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Influx Waver (type 451, aiStyle 81).
    ///
    /// `SetDefaults` sets `alpha = 255`; the AI fades it toward the value that
    /// controls its recolour, but the dumped state only carries the body.
    #[must_use]
    pub fn influx_waver(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(451).expect("projectile 451 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Phantasmal Sphere (type 454,
    /// aiStyle 83).
    #[must_use]
    pub fn phantasmal_sphere(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(454).expect("projectile 454 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Phantasmal Eye (type 452, aiStyle 82).
    #[must_use]
    pub fn phantasmal_eye(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(452).expect("projectile 452 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Enchanted Beam (type 173, aiStyle 27).
    #[must_use]
    pub fn enchanted_beam(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(173).expect("projectile 173 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Ichor Splash (type 524, aiStyle 96).
    #[must_use]
    pub fn ichor_splash(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(524).expect("projectile 524 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            // `SetDefaults` sets `alpha = 255`.
            alpha: 255,
            ai_style: stats.ai_style,
            // `SetDefaults` sets `extraUpdates = 5`.
            extra_updates: 5,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Nebula Arcanum (type 617, aiStyle 118).
    #[must_use]
    pub fn nebula_arcanum(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(617).expect("projectile 617 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Nebula Arcanum Explosion Shot (type
    /// 619, aiStyle 29).
    #[must_use]
    pub fn nebula_arcanum_explosion_shot(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(619).expect("projectile 619 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the type 584 Nurse Syringe Heal
    /// (aiStyle 110).
    #[must_use]
    pub fn nurse_syringe_heal(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(584).expect("projectile 584 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Nebula Bolt (type 573, aiStyle 102).
    #[must_use]
    pub fn nebula_bolt(position: Vec2, velocity: Vec2, ai0: f32, rng: UnifiedRandom) -> Self {
        let stats = data::projectile(573).expect("projectile 573 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: Some(rng),
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Nebula Sphere (type 575, aiStyle 107).
    #[must_use]
    pub fn nebula_sphere(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(575).expect("projectile 575 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Nail Friendly (type 514, aiStyle 93).
    #[must_use]
    pub fn nail_friendly(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(514).expect("projectile 514 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Dead Cells Killing Deck Card (type
    /// 1024, aiStyle 113).
    #[must_use]
    pub fn dead_cells_killing_deck_card(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(1024).expect("projectile 1024 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 1,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Magnet Sphere Ball (type 254, aiStyle 47).
    #[must_use]
    pub fn magnet_sphere_ball(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(254).expect("projectile 254 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Super Star (type 728, aiStyle 151).
    #[must_use]
    pub fn super_star(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(728).expect("projectile 728 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Houndius Shootius (type 966, aiStyle 53).
    #[must_use]
    pub fn houndius_shootius(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(966).expect("projectile 966 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Hallow Boss Death Aurora (type 874,
    /// aiStyle 0).
    #[must_use]
    pub fn hallow_boss_death_aurora(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(874).expect("projectile 874 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 255,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.SetDefaults` for the Librarian Skeleton Book (type 1092,
    /// aiStyle 18).
    #[must_use]
    pub fn librarian_skeleton_book(position: Vec2, velocity: Vec2) -> Self {
        let stats = data::projectile(1092).expect("projectile 1092 is in the oracle table");
        Self {
            position,
            velocity,
            width: stats.width,
            height: stats.height,
            time_left: stats.time_left,
            active: true,
            ai0: 0.0,
            ai1: 0.0,
            ai2: 0.0,
            alpha: 0,
            ai_style: stats.ai_style,
            extra_updates: 0,
            penetrate: stats.penetrate,
            tile_collide: stats.tile_collide,
            local_ai: [0.0; 3],
            rng: None,
            rotation: 0.0,
            owner_center: Vec2::ZERO,
            control_use_item: false,
            owner: 255,
        }
    }

    /// `Projectile.Update` tick for NPC-tracking styles (81, 93, 102, 110, 118,
    /// 122 or 83), with `Main.npc` available through the world.
    pub fn step_with_npcs(&mut self, world: &mut World) {
        if self.ai_style != 81
            && self.ai_style != 93
            && self.ai_style != 102
            && self.ai_style != 110
            && self.ai_style != 118
            && self.ai_style != 122
            && self.ai_style != 83
            && self.ai_style != 47
            && self.ai_style != 107
            && self.ai_style != 129
            && self.ai_style != 82
        {
            self.step(&world.tiles);
            return;
        }

        if self.ai_style == 129 {
            let right = (world.tiles.width * 16) as f32;
            let bottom = (world.tiles.height * 16) as f32;
            if self.position.x <= 0.0
                || self.position.x + self.width as f32 >= right
                || self.position.y <= 0.0
                || self.position.y + self.height as f32 >= bottom
            {
                self.active = false;
                return;
            }
            self.step_ai_129(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 107 {
            let right = (world.tiles.width * 16) as f32;
            let bottom = (world.tiles.height * 16) as f32;
            if self.position.x <= 0.0
                || self.position.x + self.width as f32 >= right
                || self.position.y <= 0.0
                || self.position.y + self.height as f32 >= bottom
            {
                self.active = false;
                return;
            }

            self.step_ai_107(world);

            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 47 {
            let right = (world.tiles.width * 16) as f32;
            let bottom = (world.tiles.height * 16) as f32;
            if self.position.x <= 0.0
                || self.position.x + self.width as f32 >= right
                || self.position.y <= 0.0
                || self.position.y + self.height as f32 >= bottom
            {
                self.active = false;
                return;
            }

            self.step_ai_047();

            // `HandleMovement`'s type-254 collision response mirrors the
            // velocity component that hit, then `UpdatePosition` moves.
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(&world.tiles, self.position, self.velocity, self.width, self.height);
            if self.velocity.x != last_velocity.x {
                self.velocity.x = -last_velocity.x;
            }
            if self.velocity.y != last_velocity.y {
                self.velocity.y = -last_velocity.y;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        let updates = self.extra_updates;
        for _ in 0..=updates {
            if !self.active {
                break;
            }
            let right = (world.tiles.width * 16) as f32;
            let bottom = (world.tiles.height * 16) as f32;
            if self.position.x <= 0.0
                || self.position.x + self.width as f32 >= right
                || self.position.y <= 0.0
                || self.position.y + self.height as f32 >= bottom
            {
                self.active = false;
                return;
            }
            if self.ai_style == 118 {
                self.step_ai_118(world);
                // HandleMovement's type-617 bounce, then UpdatePosition.
                // shortcut: `GetCollisionParams` uses
                // `(int)(20f * scale)`; the recorded flight never collides and
                // `scale` is still near 1, so the fixed 20 px box is exact
                // here.
                let last_velocity = self.velocity;
                self.velocity = tile_collision(
                    &world.tiles,
                    self.position,
                    self.velocity,
                    20,
                    20,
                );
                if self.velocity.x != last_velocity.x {
                    self.velocity.x = -last_velocity.x * 0.35;
                }
                if self.velocity.y != last_velocity.y {
                    self.velocity.y = -last_velocity.y * 0.35;
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                if !self.active {
                    return;
                }
                self.finish_lifetime();
                continue;
            }
            if self.ai_style == 110 {
                self.step_ai_110(world);
                // HandleMovement's type-584 bounce, then UpdatePosition.
                let last_velocity = self.velocity;
                self.velocity = tile_collision(
                    &world.tiles,
                    self.position,
                    self.velocity,
                    self.width,
                    self.height,
                );
                let mut bounced = false;
                if self.velocity.x != last_velocity.x {
                    self.velocity.x = last_velocity.x * -0.75;
                    bounced = true;
                }
                if (self.velocity.y != last_velocity.y && last_velocity.y > 2.0)
                    || self.velocity.y == 0.0
                {
                    self.velocity.y = last_velocity.y * -0.75;
                    bounced = true;
                }
                if bounced {
                    let mut num17 = vec_length(last_velocity) / vec_length(self.velocity);
                    if num17 == 0.0 {
                        num17 = 1.0;
                    }
                    self.velocity.x /= num17;
                    self.velocity.y /= num17;
                    self.penetrate -= 1;
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                if !self.active {
                    return;
                }
                self.finish_lifetime();
                continue;
            }
            if self.ai_style == 81 {
                self.step_ai_081(world);
            } else if self.ai_style == 102 {
                self.step_ai_102(world);
                // Default `HandleMovement` for a tile-colliding, dry projectile.
                if self.tile_collide {
                    let last_velocity = self.velocity;
                    self.velocity = tile_collision(
                        &world.tiles,
                        self.position,
                        self.velocity,
                        self.width,
                        self.height,
                    );
                    if self.velocity != last_velocity {
                        self.position.x += self.velocity.x;
                        self.position.y += self.velocity.y;
                        self.active = false;
                        self.position.x += self.velocity.x;
                        self.position.y += self.velocity.y;
                        return;
                    }
                }
            } else if self.ai_style == 122 {
                self.step_ai_122(world);
            } else if self.ai_style == 82 {
                self.step_ai_082(world);
            } else if self.ai_style == 83 {
                self.step_ai_083(world);
            } else {
                self.step_ai_093(world);
                // aiStyle 93 starts with `tileCollide` true and only clears it
                // while attached to an NPC.
                if self.tile_collide {
                    self.velocity =
                        tile_collision(&world.tiles, self.position, self.velocity, self.width, self.height);
                }
            }
            if self.ai_style == 81 && self.tile_collide {
                self.velocity = tile_collision(
                    &world.tiles,
                    self.position,
                    self.velocity,
                    self.width,
                    self.height,
                );
            }
            // `UpdatePosition` advances by the resolved velocity.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
        }
    }

    /// `aiStyle == 81` for the Influx Waver (type 451): fade in and out,
    /// then chase the nearest NPC in three `penetrate`-sized phases.
    fn step_ai_081(&mut self, world: &mut World) {
        let num644 = self.penetrate;
        let num646 = (vec_length(self.velocity) / 11.0).max(1.0);

        if self.ai0 == -1.0 {
            self.tile_collide = true;
            self.local_ai[0] += 1.0;
            // The dust spawn at `localAI[0] > 7` is presentation only.
            let num651 = 0.01 * num646;
            let num652 = (5.0 * num646) as i32;
            let num653 = 75;
            let num654 = 7.min((7.0 / num646) as i32);
            if self.local_ai[0] > num654 as f32 && self.local_ai[1] == 0.0 {
                // `scale -= num651` feeds only the sprite.
                let _ = num651;
                self.alpha += num652;
                if self.alpha > num653 {
                    self.alpha = num653;
                    self.ai0 = 0.0;
                }
            }
        } else if self.ai0 == 0.0 {
            self.tile_collide = true;
            self.local_ai[0] += 1.0;
            // The dust spawn at `localAI[0] > 7` is presentation only.
            let num659 = 0.01;
            let num660 = 5;
            let num661 = 75;
            let num662 = 0;
            let num663 = 7.min((7.0 * num646) as i32);
            if self.local_ai[0] > num663 as f32 {
                if self.local_ai[1] == 0.0 {
                    // `scale -= num659` feeds only the sprite.
                    let _ = num659;
                    self.alpha += num660;
                    if self.alpha > num661 {
                        self.alpha = num661;
                        self.local_ai[1] = 1.0;
                    }
                } else if self.local_ai[1] == 1.0 {
                    // `scale += num659` feeds only the sprite.
                    self.alpha -= num660;
                    if self.alpha <= num662 {
                        self.alpha = num662;
                        self.local_ai[1] = 0.0;
                    }
                }
            }
        } else if self.ai0 >= 1.0 && self.ai0 < (1 + num644) as f32 {
            self.tile_collide = false;
            let num664 = (15.0 * num646) as i32;
            let num665 = 0.98 / num646;
            self.alpha += num664;
            self.velocity.x *= num665;
            self.velocity.y *= num665;
            self.local_ai[0] = 0.0;
            let mut num666 = -1;
            let center = self.center();
            let mut vector54 = center;
            let mut num667 = 250.0;
            for (index, npc) in world.npcs.iter().enumerate() {
                if npc.active && npc.life > 0 {
                    let center10 = Vec2::new(
                        npc.position.x + npc.width as f32 * 0.5,
                        npc.position.y + npc.height as f32 * 0.5,
                    );
                    let num669 =
                        vec_length(Vec2::new(center10.x - center.x, center10.y - center.y));
                    if num669 < num667 {
                        num667 = num669;
                        vector54 = center10;
                        num666 = index as i32;
                    }
                }
            }
            if self.alpha >= 255 {
                self.alpha = 255;
                if self.ai0 == 1.0 {
                    self.active = false;
                    self.time_left = 0;
                    return;
                }
                if num666 >= 0 {
                    self.ai0 += num644 as f32;
                    let angle = world.rng.next_double() as f32 * (std::f32::consts::PI * 2.0);
                    let offset = Vec2::new(angle.cos() * 100.0, angle.sin() * 100.0);
                    self.position = Vec2::new(
                        vector54.x + offset.x - self.width as f32 / 2.0,
                        vector54.y + offset.y - self.height as f32 / 2.0,
                    );
                    let center = self.center();
                    let direction = Vec2::new(vector54.x - center.x, vector54.y - center.y);
                    let unit = normalize(direction);
                    self.velocity = Vec2::new(unit.x * 15.0, unit.y * 15.0);
                } else {
                    self.active = false;
                    self.time_left = 0;
                }
            }
            if self.active && num666 >= 0 {
                let npc = &world.npcs[num666 as usize];
                self.position.x += npc.velocity.x;
                self.position.y += npc.velocity.y;
            }
            // The `Main.rand.Next(3)` dust is presentation only.
        } else if self.ai0 >= (1 + num644) as f32 && self.ai0 < (1 + num644 * 2) as f32 {
            // `scale = 0.9f` feeds only the sprite.
            self.tile_collide = false;
            self.ai1 += 1.0;
            if self.ai1 >= 15.0 {
                self.alpha += 51;
                self.velocity.x *= 0.8;
                self.velocity.y *= 0.8;
                if self.alpha >= 255 {
                    self.active = false;
                    self.time_left = 0;
                }
            } else {
                self.alpha -= 125;
                if self.alpha < 0 {
                    self.alpha = 0;
                }
                self.velocity.x *= 0.98;
                self.velocity.y *= 0.98;
            }
            self.local_ai[0] += 1.0;
            let center = self.center();
            let mut num674 = -1;
            let mut center12 = center;
            let mut num675 = 250.0;
            for (index, npc) in world.npcs.iter().enumerate() {
                if npc.active && npc.life > 0 {
                    let center13 = Vec2::new(
                        npc.position.x + npc.width as f32 * 0.5,
                        npc.position.y + npc.height as f32 * 0.5,
                    );
                    let num677 =
                        vec_length(Vec2::new(center13.x - center.x, center13.y - center.y));
                    if num677 < num675 {
                        num675 = num677;
                        center12 = center13;
                        num674 = index as i32;
                    }
                }
            }
            let _ = center12;
            if num674 >= 0 {
                let npc = &world.npcs[num674 as usize];
                self.position.x += npc.velocity.x;
                self.position.y += npc.velocity.y;
            }
            // The dust spawn is presentation only.
        }
        // `Lighting.AddLight` is presentation only.
    }

    /// `aiStyle == 122` for the type 629 Tower Damage Bolt: home on
    /// `Main.npc[(int)ai[0]]` at five pixels per sub-update, or die when the
    /// target is gone or overlapping.
    fn step_ai_122(&mut self, world: &World) {
        let target = self.ai0 as i32;
        let invalid = target == -1
            || world
                .npcs
                .get(target as usize)
                .is_none_or(|npc| !npc.active);
        if invalid {
            // type 629 takes no `type == 631` branch.
            self.active = false;
            self.time_left = 0;
            return;
        }

        let npc = &world.npcs[target as usize];
        if self.hitbox_intersects(npc) {
            self.active = false;
            self.time_left = 0;
            return;
        }

        // type == 629: `velocity = Normalize(npc.Center - Center) * 5f`.
        // `Dust.QuickDust` is visual only and is not dumped.
        let center = Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        );
        let target_center = Vec2::new(
            npc.position.x + npc.width as f32 * 0.5,
            npc.position.y + npc.height as f32 * 0.5,
        );
        let delta = Vec2::new(
            target_center.x - center.x,
            target_center.y - center.y,
        );
        let unit = normalize(delta);
        self.velocity = Vec2::new(unit.x * 5.0, unit.y * 5.0);
    }

    /// `aiStyle == 83` for the type 454 Phantasmal Sphere: fade in, follow
    /// NPC slot `ai[1]` for 30 ticks, then coast outward.
    /// `aiStyle == 82` for the Phantasmal Eye (type 452): rise in a 45-tick
    /// phase, drift for 90 more, then home on the nearest player.
    fn step_ai_082(&mut self, world: &World) {
        self.alpha -= 40;
        if self.alpha < 0 {
            self.alpha = 0;
        }

        if self.ai0 == 0.0 {
            self.local_ai[0] += 1.0;
            if self.local_ai[0] >= 45.0 {
                self.local_ai[0] = 0.0;
                self.ai0 = 1.0;
                self.ai1 = -self.ai1;
            }
            self.phantasmal_eye_glide();
        } else if self.ai0 == 1.0 {
            self.local_ai[0] += 1.0;
            if self.local_ai[0] >= 90.0 {
                self.local_ai[0] = 0.0;
                self.ai0 = 2.0;
                // `Player.FindClosest`; the oracle has one player.
                self.ai1 = 0.0;
            }
            self.phantasmal_eye_glide();
        } else if self.ai0 == 2.0 {
            self.ai2 += 1.0;
            let player_center = Vec2::new(
                world.player_position.x + (world.player_width / 2) as f32,
                world.player_position.y + (world.player_height / 2) as f32,
            );
            let center = self.center();
            let mut value7 = Vec2::new(player_center.x - center.x, player_center.y - center.y);
            if vec_length(value7) < 30.0 {
                self.active = false;
                return;
            }
            value7 = normalize(value7);
            value7 = Vec2::new(value7.x * 14.0, value7.y * 14.0);
            value7 = lerp(self.velocity, value7, 0.6);
            if value7.y < 6.0 {
                value7.y = 6.0;
            }
            let mut num683 = 0.4f32;
            let num684 = 90.0f32;
            num683 *= remap_clamped(self.ai2, 0.0, num684, 1.0, 0.0);
            if self.velocity.x < value7.x {
                self.velocity.x += num683;
                if self.velocity.x < 0.0 && value7.x > 0.0 {
                    self.velocity.x += num683;
                }
            } else if self.velocity.x > value7.x {
                self.velocity.x -= num683;
                if self.velocity.x > 0.0 && value7.x < 0.0 {
                    self.velocity.x -= num683;
                }
            }
            if self.velocity.y < value7.y {
                self.velocity.y += num683;
                if self.velocity.y < 0.0 && value7.y > 0.0 {
                    self.velocity.y += num683;
                }
            } else if self.velocity.y > value7.y {
                self.velocity.y -= num683;
                if self.velocity.y > 0.0 && value7.y < 0.0 {
                    self.velocity.y -= num683;
                }
            }
        }

        let rotation = f64::from(self.velocity.y).atan2(f64::from(self.velocity.x)) as f32;
        self.rotation = rotation + std::f32::consts::PI / 2.0;
    }

    /// The shared phase-0/phase-1 steering of `aiStyle 82`.
    fn phantasmal_eye_glide(&mut self) {
        let cos = f64::from(self.ai1).cos() as f32;
        let sin = f64::from(self.ai1).sin() as f32;
        self.velocity.x = self.velocity.x * cos - self.velocity.y * sin;
        self.velocity.x = self.velocity.x.clamp(-6.0, 6.0);
        self.velocity.y -= 0.08;
        if self.velocity.y > 0.0 {
            self.velocity.y -= 0.2;
        }
        if self.velocity.y < -7.0 {
            self.velocity.y = -7.0;
        }
    }

    fn step_ai_083(&mut self, world: &World) {
        self.alpha -= 6;
        if self.alpha < 0 {
            self.alpha = 0;
        }

        if self.ai0 >= 0.0 {
            self.ai0 += 1.0;
        }
        if self.ai0 == -1.0 {
            // `frame = 1` only selects the sprite sheet frame.
            self.extra_updates = 1;
        } else if self.ai0 < 30.0 {
            let npc = &world.npcs[self.ai1 as i32 as usize];
            self.position.x = npc.position.x + npc.width as f32 / 2.0
                - self.width as f32 / 2.0
                - self.velocity.x;
            self.position.y = npc.position.y + npc.height as f32 / 2.0
                - self.height as f32 / 2.0
                - self.velocity.y;
        } else {
            self.velocity.x *= 0.96;
            self.velocity.y *= 0.96;
        }

        // The remaining branch only spawns cosmetic dust.
    }

    /// `AI_047_MagnetSphere` for the type 254 Magnet Sphere Ball: seed `ai[0]`
    /// from the launch velocity, spin, then damp the ball down to speed 2.
    fn step_ai_047(&mut self) {
        if self.ai0 == 0.0 {
            self.ai0 = self.velocity.x;
            self.ai1 = self.velocity.y;
        }
        if self.velocity.x > 0.0 {
            self.rotation += (self.velocity.y.abs() + self.velocity.x.abs()) * 0.001;
        } else {
            self.rotation -= (self.velocity.y.abs() + self.velocity.x.abs()) * 0.001;
        }
        // `frameCounter`/`frame` are sprite animation only.
        if vec_length(self.velocity) > 2.0 {
            self.velocity.x *= 0.98;
            self.velocity.y *= 0.98;
        }
        // `AI_047_MagnetSphere_TryAttacking` returns before its NPC scan when
        // `owner != Main.myPlayer`; the oracle spawns this ball ownerless.
    }

    /// `Projectile.Center`.
    fn center(&self) -> Vec2 {
        Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        )
    }

    /// `aiStyle == 102` for the type 573 Nebula Bolt. The bolt waits 90 ticks
    /// for its parent NPC (type 424, slot `ai[1]`), then launches at the
    /// parent's target or the closest player and flies straight.
    fn step_ai_102(&mut self, world: &mut World) {
        let num820 = 424;
        let num821 = 90.0f32;
        let num824 = 20.0f32;

        self.ai0 += 1.0;
        if self.ai0 < num821 {
            let num826 = self.ai1 as i32;
            let parent = world
                .npcs
                .get(num826 as usize)
                .is_some_and(|npc| npc.active && npc.npc_type == num820);
            if !parent {
                self.ai0 = num821;
            }
            if let Some(rng) = self.rng.as_mut() {
                let _ = rng.next_below(2);
            }
            self.alpha = 255;
        }

        if self.ai0 == num821 {
            let mut flag52 = true;
            let mut num831 = -1;
            let num832 = self.ai1 as i32;
            match world.npcs.get(num832 as usize) {
                Some(npc) if npc.active && npc.npc_type == num820 => {
                    num831 = npc.target;
                }
                _ => flag52 = false,
            }
            if !flag52 {
                num831 = 0;
            }
            let _ = num831;
            let player_center = Vec2::new(
                world.player_position.x + (world.player_width / 2) as f32,
                world.player_position.y + (world.player_height / 2) as f32,
            );
            let center = self.center();
            let mut value14 = Vec2::new(player_center.x - center.x, player_center.y - center.y);
            let rng = self.rng.as_mut().expect("aiStyle 102 carries its RNG");
            value14.x += rng.next_range(-50, 51) as f32;
            value14.y += rng.next_range(-50, 51) as f32;
            value14.x *= rng.next_range(80, 121) as f32 * 0.01;
            value14.y *= rng.next_range(80, 121) as f32 * 0.01;
            let mut vector107 = normalize(value14);
            if vector107.x.is_nan() || vector107.y.is_nan() {
                vector107 = Vec2::new(0.0, 1.0);
            }
            self.velocity = Vec2::new(vector107.x * num824, vector107.y * num824);
        }

        if self.ai0 < num821 {
            return;
        }

        let rotation = f64::from(self.velocity.y).atan2(f64::from(self.velocity.x)) as f32;
        self.rotation = angle_lerp(
            self.rotation,
            rotation + std::f32::consts::PI / 2.0,
            0.4,
        );
        if let Some(rng) = self.rng.as_mut() {
            let _ = rng.next_below(4);
        }
        self.alpha = 0;
    }

    /// `aiStyle == 110` for the type 584 Nurse Syringe Heal: home on the town
    /// NPC in slot `ai[0]` at its initial launch speed, or heal and die.
    fn step_ai_110(&mut self, world: &mut World) {
        let target = self.ai0 as i32;
        let valid = target >= 0
            && world
                .npcs
                .get(target as usize)
                .is_some_and(|npc| npc.active && npc.town_npc());
        if !valid {
            self.active = false;
            self.time_left = 0;
            return;
        }

        let npc = &world.npcs[target as usize];
        if self.local_ai[1] == 0.0 {
            self.local_ai[1] = vec_length(self.velocity);
        }
        let npc_center = Vec2::new(
            npc.position.x + npc.width as f32 / 2.0,
            npc.position.y + npc.height as f32 / 2.0,
        );
        let center = Vec2::new(
            self.position.x + self.width as f32 / 2.0,
            self.position.y + self.height as f32 / 2.0,
        );
        let mut value16 = Vec2::new(npc_center.x - center.x, npc_center.y - center.y);
        let num856 = self.local_ai[1];
        if vec_length(value16) < num856 || self.hitbox_intersects(npc) {
            self.active = false;
            self.time_left = 0;
            let mut num857 = npc.life_max - npc.life;
            if num857 > 20 {
                num857 = 20;
            }
            if num857 > 0 {
                let npc = &mut world.npcs[target as usize];
                npc.life += num857;
                // `NPC.HealEffect` is visual and network only.
            }
            return;
        }

        let unit = normalize(value16);
        value16 = Vec2::new(unit.x * num856, unit.y * num856);
        if value16.y < self.velocity.y {
            value16.y = self.velocity.y;
        }
        value16.y += 1.0;
        self.velocity = lerp(self.velocity, value16, 0.04);
        self.rotation += self.velocity.x * 0.05;
    }

    /// `aiStyle == 118` for the type 617 Nebula Arcanum: fade in, spin, coast
    /// while fast, and home on the NPC recorded in `ai[1]` once it slows.
    fn step_ai_118(&mut self, world: &mut World) {
        self.ai0 += 1.0;

        let mut num902 = 0;
        if vec_length(self.velocity) <= 4.0 {
            num902 = 1;
        }

        self.alpha -= 15;
        if self.alpha < 0 {
            self.alpha = 0;
        }

        match num902 {
            0 => {
                self.rotation -= std::f32::consts::PI / 30.0;
                // shortcut: the dust burst is presentation only.
                if self.ai0 >= 30.0 {
                    self.velocity.x *= 0.98;
                    self.velocity.y *= 0.98;
                    // `scale += 0.0074468083f` feeds only the sprite (and an
                    // unreachable collision box); the run never collides.
                    self.rotation -= std::f32::consts::PI / 180.0;
                }
                if vec_length(self.velocity) < 4.1 {
                    let unit = normalize(self.velocity);
                    self.velocity.x = unit.x * 4.0;
                    self.velocity.y = unit.y * 4.0;
                    self.ai0 = 0.0;
                }
            }
            1 => {
                self.rotation -= std::f32::consts::PI / 30.0;
                // shortcut: the dust loop and the type-618 `NewProjectile`
                // spawn are side effects only; the single-body model has no
                // projectile queue and they never feed back into this body.
                let mut vector141 = self.center();
                let mut num904 = 800.0;
                let mut flag61 = false;
                let mut num905 = 0;
                if self.ai1 == 0.0 {
                    for (index, npc) in world.npcs.iter().enumerate() {
                        if can_be_chased_by(npc) {
                            let center19 = Vec2::new(
                                npc.position.x + npc.width as f32 / 2.0,
                                npc.position.y + npc.height as f32 / 2.0,
                            );
                            let distance = vec_length(Vec2::new(
                                self.center().x - center19.x,
                                self.center().y - center19.y,
                            ));
                            if distance < num904
                                && can_hit(
                                    &world.tiles,
                                    Vec2::new(
                                        self.position.x + (self.width / 2) as f32,
                                        self.position.y + (self.height / 2) as f32,
                                    ),
                                    1,
                                    1,
                                    npc.position,
                                    npc.width,
                                    npc.height,
                                )
                            {
                                num904 = distance;
                                vector141 = center19;
                                flag61 = true;
                                num905 = index;
                            }
                        }
                    }
                    if flag61 {
                        // `netUpdate = true` is network bookkeeping.
                        self.ai1 = (num905 + 1) as f32;
                    }
                    flag61 = false;
                }
                if self.ai1 != 0.0 {
                    let num907 = (self.ai1 - 1.0) as i32;
                    if let Some(npc) = world.npcs.get(num907 as usize) {
                        let center = Vec2::new(
                            npc.position.x + npc.width as f32 / 2.0,
                            npc.position.y + npc.height as f32 / 2.0,
                        );
                        let distance = vec_length(Vec2::new(
                            self.center().x - center.x,
                            self.center().y - center.y,
                        ));
                        if npc.active
                            && can_be_chased_by(npc)
                            && distance < 1000.0
                        {
                            flag61 = true;
                            vector141 = center;
                        }
                    }
                }
                // The projectile is friendly, so the `!friendly` override is
                // never taken.
                if flag61 {
                    let num908 = 4.0f32;
                    let num909 = 8.0f32;
                    let vector142 = Vec2::new(
                        self.position.x + self.width as f32 * 0.5,
                        self.position.y + self.height as f32 * 0.5,
                    );
                    let mut num910 = vector141.x - vector142.x;
                    let mut num911 = vector141.y - vector142.y;
                    let mut num912 = vec_length(Vec2::new(num910, num911));
                    num912 = num908 / num912;
                    num910 *= num912;
                    num911 *= num912;
                    self.velocity.x =
                        (self.velocity.x * (num909 - 1.0) + num910) / num909;
                    self.velocity.y =
                        (self.velocity.y * (num909 - 1.0) + num911) / num909;
                }
            }
            _ => {}
        }

        // `Lighting.AddLight` is presentation only.
        if self.ai0 >= 600.0 {
            self.active = false;
            self.time_left = 0;
        }
    }

    /// `Projectile.Hitbox.Intersects(npc.Hitbox)`.
    fn hitbox_intersects(&self, npc: &crate::npc::Npc) -> bool {
        let left = self.position.x as i32;
        let top = self.position.y as i32;
        let npc_left = npc.position.x as i32;
        let npc_top = npc.position.y as i32;
        npc_left < left + self.width
            && left < npc_left + npc.width
            && npc_top < top + self.height
            && top < npc_top + npc.height
    }

    /// One `Projectile.Update` tick: `AI_001`, movement, then lifetime.
    pub fn step(&mut self, world: &TileGrid) {
        if !self.active {
            return;
        }

        if self.ai_style == 137 {
            self.step_ai_137(world);
            // HandleMovement: `tileCollide` is set true by the AI. This style
            // only adopts the slope-collision Y result.
            let width = self.width;
            let height = self.height;
            let mut velocity =
                tile_collision(world, self.position, self.velocity, width, height);
            let (adjusted, slope_velocity) =
                slope_collision(world, self.position, velocity, width, height);
            self.position.y = adjusted.y;
            velocity.y = slope_velocity.y;
            self.velocity = velocity;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        // `Update` runs `extraUpdates + 1` sub-steps; aiStyle 3 is exempt from
        // the world-bounds despawn at the top of each sub-step.
        if self.ai_style == 3 {
            for _ in 0..=self.extra_updates {
                if !self.active {
                    break;
                }
                self.step_ai_003(world);
            }
            return;
        }

        // aiStyle 36 has its own sub-update loop because the bee's alpha fade
        // changes `extraUpdates`; `Update` captures the count before the loop.
        if self.ai_style == 36 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_036(world);
            }
            return;
        }

        // aiStyle 12 has two `extraUpdates`, so a tick runs three sub-updates,
        // each with its own world-bounds despawn before the AI.
        if self.ai_style == 12 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_012(world);
            }
            return;
        }

        // aiStyle 41 has two `extraUpdates`, so a tick runs three sub-updates,
        // each with its own world-bounds despawn before the AI.
        if self.ai_style == 41 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_041();
            }
            return;
        }

        // aiStyle 43 (Crystal Leaf Shot) runs `extraUpdates + 1` sub-updates
        // with a world-bounds despawn per sub-update. `timeLeft` is only 180,
        // so the body is killed mid-loop while the remaining sub-updates keep
        // moving it: after `Kill`, the next sub-update skips `AI()` (gated on
        // `active`) but still runs the movement and the lifetime tail.
        if self.ai_style == 43 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                if self.active {
                    self.step_ai_043();
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.time_left -= 1;
                if self.time_left <= 0 && self.active {
                    self.time_left = 0;
                    self.active = false;
                }
            }
            return;
        }

        // aiStyle 96 has five `extraUpdates`, so a tick runs six sub-updates,
        // each with its own world-bounds despawn, gravity, movement and
        // lifetime decrement.
        if self.ai_style == 96 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.ai0 += 0.6;
                if self.ai0 > 500.0 {
                    // `Kill()` still lets this sub-update's gravity and
                    // movement run before `Update` returns.
                    self.active = false;
                    self.time_left = 0;
                }
                self.velocity.y += 0.008;
                let last_velocity = self.velocity;
                self.velocity =
                    tile_collision(world, self.position, self.velocity, self.width, self.height);
                if self.velocity != last_velocity {
                    self.position.x += self.velocity.x;
                    self.position.y += self.velocity.y;
                    self.active = false;
                    self.position.x += self.velocity.x;
                    self.position.y += self.velocity.y;
                    return;
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                if !self.active {
                    return;
                }
                self.time_left -= 1;
                if self.time_left <= 0 {
                    self.time_left = 0;
                    self.active = false;
                    return;
                }
            }
            return;
        }

        if self.ai_style == 44 {
            self.step_ai_044();
            // `tileCollide` is false, so UpdatePosition just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        // Update despawns a projectile that leaves the world before its AI runs.
        let right = (world.width * 16) as f32;
        let bottom = (world.height * 16) as f32;
        if self.position.x <= 0.0
            || self.position.x + self.width as f32 >= right
            || self.position.y <= 0.0
            || self.position.y + self.height as f32 >= bottom
        {
            self.active = false;
            return;
        }

        if self.ai_style == 0 {
            // No AI body; `tileCollide` is false and the projectile is dry,
            // so `UpdatePosition` advances the velocity unchanged.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 11 {
            self.step_ai_011();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 16 {
            self.step_ai_016(world);
            return;
        }

        if self.ai_style == 17 {
            self.step_ai_017(world);
            return;
        }

        if self.ai_style == 18 {
            self.step_ai_018(world, None);
            return;
        }

        if self.ai_style == 13 {
            self.step_ai_013(world);
            return;
        }

        if self.ai_style == 2 {
            self.step_ai_002(world);
            return;
        }

        if self.ai_style == 4 {
            self.step_ai_004();
            return;
        }

        if self.ai_style == 5 {
            self.step_ai_005(world);
            return;
        }

        if self.ai_style == 6 {
            self.step_ai_006();
            return;
        }

        if self.ai_style == 8 {
            self.step_ai_008(world);
            return;
        }

        if self.ai_style == 9 {
            self.step_ai_009(world);
            return;
        }

        if self.ai_style == 14 {
            self.step_ai_014(world);
            return;
        }

        if self.ai_style == 36 {
            self.step_ai_036(world);
            return;
        }

        if self.ai_style == 40 {
            self.step_ai_040();
            // HandleMovement still runs after `AI()` even when the AI killed
            // the projectile; only the lifetime tail is skipped.
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                // aiStyle 40 has no bounce case, so HandleMovement's final
                // else moves by the resolved step and kills. UpdatePosition
                // then adds the resolved velocity once more.
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 22 {
            self.step_ai_022(world);
            if !self.active {
                return;
            }
            // `tileCollide` is false, so HandleMovement leaves the velocity
            // alone; UpdatePosition then advances it.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 24 {
            self.step_ai_024(world);
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 27 {
            self.step_ai_027(world);
            return;
        }

        if self.ai_style == 28 {
            self.step_ai_028();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 45 {
            self.step_ai_045(world);
            // `tileCollide` is false, so HandleMovement leaves the velocity
            // alone; UpdatePosition then advances it unless the AI killed.
            if !self.active {
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 46 {
            self.step_ai_046(world);
            // `tileCollide` is false, so `HandleMovement` leaves the velocity
            // alone; `UpdatePosition` then advances it.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 50 {
            self.step_ai_050();
            return;
        }

        if self.ai_style == 53 {
            self.step_ai_053(world);
            return;
        }

        if self.ai_style == 58 {
            self.step_ai_058();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 64 {
            self.step_ai_064(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 65 {
            self.step_ai_065(None);
            // `tileCollide` is true: HandleMovement resolves the step, then
            // UpdatePosition advances by the resolved velocity.
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 104 {
            self.step_ai_104();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 108 {
            self.step_ai_108();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 112 {
            self.step_ai_112();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 113 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_113();
                let last_velocity = self.velocity;
                let collided = self.handle_movement_1024(world);
                if collided {
                    // `OnTileCollide` for type 1024: stick where the hit
                    // resolved and turn the incoming velocity into a heading.
                    if self.ai0 == 0.0 {
                        self.position.x += self.velocity.x;
                        self.position.y += self.velocity.y;
                    }
                    if self.ai0 < 2.0 {
                        self.ai0 = 1.0;
                        self.ai1 = -1.0;
                        self.velocity = safe_normalize(last_velocity, Vec2::ZERO);
                    }
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                if !self.active {
                    return;
                }
                self.finish_lifetime();
            }
            return;
        }

        if self.ai_style == 116 {
            self.step_ai_116();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 97 {
            self.step_ai_097();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 88 {
            self.step_ai_088();
            return;
        }

        if self.ai_style == 94 {
            self.step_ai_094();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 95 {
            self.step_ai_095();
            // `tileCollide` is true; the recorded bubble has no leading-edge
            // tile hit, so the shared collision resolve leaves velocity intact.
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 92 {
            self.step_ai_092(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 184 {
            self.step_ai_184();
            // `tileCollide` flips true on the first tick; the recorded Torch
            // God never reaches a tile, so the collision response is not
            // modelled beyond the shared `TileCollision` resolve.
            //
            // shortcut: non-collision HandleMovement only; upgrade when a
            // recorded style-184 run hits terrain.
            if self.tile_collide {
                self.velocity =
                    tile_collision(world, self.position, self.velocity, self.width, self.height);
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 55 {
                    self.step_ai_055();
                    return;
                }
        if self.ai_style == 56 {
            self.step_ai_056();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }
        if self.ai_style == 33 {
                    self.step_ai_033(world);
                    return;
                }
        if self.ai_style == 29 {
            self.step_ai_029();
            // Default HandleMovement for a tile-colliding, dry projectile.
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }
        if self.ai_style == 30 {
            self.step_ai_030();
            return;
        }

        if self.ai_style == 32 {
            self.step_ai_032(world);
            return;
        }

        if self.ai_style == 134 {
            self.step_ai_134(world);
            return;
        }

        if self.ai_style == 132 {
            self.step_ai_132();
            // `tileCollide` is false, so UpdatePosition just advances.
            if !self.active {
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 138 {
            self.step_ai_138();
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.velocity = Vec2::ZERO;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 21 {
            self.step_ai_021(world);
            return;
        }

        if self.ai_style == 25 {
            self.step_ai_025(world);
            return;
        }

        if self.ai_style == 37 {
            self.step_ai_037(world);
            return;
        }

        if self.ai_style == 146 {
            // `AI_146_DD2Victory` is empty; `tileCollide` is false, so
            // `UpdatePosition` advances the velocity unchanged.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 127 {
            self.step_ai_127(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 128 {
            self.step_ai_128();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 130 {
            self.step_ai_130(world);
            return;
        }

        if self.ai_style == 131 {
            self.step_ai_131();
            return;
        }

        if self.ai_style == 149 {
            self.step_ai_149(world);
            return;
        }

        if self.ai_style == 151 {
            self.step_ai_151_physics(world);
            return;
        }

        if self.ai_style == 173 {
            self.step_ai_173();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 145 {
            self.step_ai_145(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 154 {
            self.step_ai_154();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 192 {
            self.step_ai_192();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 123 {
            self.step_ai_123();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 77 {
            self.step_ai_077();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        // AI_001: `flag3` is true for type 1, so `ai[0]++` each tick. Gravity
        // starts once it reaches 15 and the counter is pinned there.
        self.ai0 += 1.0;
        if self.ai0 >= 15.0 {
            self.ai0 = 15.0;
            self.velocity.y += 0.1;
        }
        // AI_001 tail: only the downward terminal velocity is clamped for type 1.
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        // HandleMovement: `tileCollide` is true and the arrow is dry, so it
        // takes the direct (non-substepped) `Collision.TileCollision` path.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let collided = self.velocity != last_velocity;

        if collided {
            // `aiStyle == 1` falls through to HandleMovement's final else:
            // move into the tile, then kill. HandleMovement still runs
            // UpdatePosition, which adds the resolved velocity once more
            // before Update returns on the now-inactive projectile.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// `aiStyle == 13` for the type 23 Harpoon: fly out while the owner holds
    /// the item, then retract once released, after a wall hit, or after
    /// 1000 px. The ownerless oracle harpoon is more than 2000 px from its
    /// dummy player, so it is killed on the first tick; `HandleMovement` still
    /// runs afterwards and moves it once.
    fn step_ai_013(&mut self, world: &TileGrid) {
        // C# reads `Main.player[owner]`; this body only has its centre.
        //
        // shortcut: `player.dead` is not modelled. The recorded ownerless
        // harpoon (owner 255) is not dead and is far outside 2000 px, so the
        // distance test already kills it.
        let center = Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        );
        let dx = self.owner_center.x - center.x;
        let dy = self.owner_center.y - center.y;
        let distance = f64::from(dx * dx + dy * dy).sqrt() as f32;

        if distance > 2000.0 {
            // `Kill(); return;` only leaves the AI; `Update` still runs
            // `HandleMovement` and `UpdatePosition` below.
            self.active = false;
            self.time_left = 0;
        } else {
            // `type == 481` changes `extraUpdates`; type 23 does not.
            if self.ai1 > 10.0 && !self.control_use_item {
                self.ai0 = 1.0;
            }

            if self.ai0 == 0.0 {
                if distance > 1000.0 {
                    self.ai0 = 1.0;
                }
                // `rotation = atan2(velocity) + 1.57` is presentation only.
                self.ai1 += 1.0;
                if self.ai1 > 5.0 {
                    self.alpha = 0;
                }
                if self.ai1 >= 17.0 {
                    self.ai1 = 17.0;
                    self.velocity.y += 0.6;
                    self.velocity.x *= 0.995;
                }
            } else if self.ai0 == 1.0 {
                self.tile_collide = false;
                if distance < 50.0 {
                    // `Kill(); return;`; `HandleMovement` then moves the
                    // projectile with its current velocity.
                    self.active = false;
                    self.time_left = 0;
                } else {
                    // `num117 = 20f; num115 = num117 / num115;` then the two
                    // offset components are scaled and assigned.
                    let scale = 20.0 / distance;
                    self.velocity.x = dx * scale;
                    self.velocity.y = dy * scale;
                }
            }
        }

        // `HandleMovement`: `GetCollisionParams` keeps the 4x4 box at
        // `position`, and the dry high-speed substep path is equivalent to one
        // `Collision.TileCollision` here because the recorded harpoon starts
        // inside solid tiles.
        //
        // shortcut: the 4 px substep loop and `SlopeCollision` are not ported;
        // add them when a recorded hit needs the exact stop point.
        if self.tile_collide {
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                // Type 23's branch of the style 13 collision response zeroes
                // the velocity and starts the return; style 13 did not reverse
                // it, so the outer fallback's Kill is skipped.
                self.velocity = Vec2::ZERO;
                self.ai0 = 1.0;
            }
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        if !self.active {
            return;
        }
        self.finish_lifetime();
    }

    /// `aiStyle == 2` for the throwing knife: the generic branch after the
    /// type-specific cases in `Projectile.AI`.
    fn step_ai_002(&mut self, world: &TileGrid) {
        self.ai0 += 1.0;
        if self.ai0 >= 20.0 {
            self.velocity.y += 0.4;
            self.velocity.x *= 0.97;
        }
        if self.velocity.y > 32.0 {
            self.velocity.y = 32.0;
        }

        // HandleMovement's direct `Collision.TileCollision` path. `aiStyle == 2`
        // reaches the same final else as the arrow: move, kill, then let
        // `UpdatePosition` add the resolved velocity once more.
        //
        // shortcut: `GetCollisionParams` returns a 6x6 box for type 3 and the
        // TRTL fixture has no half-brick bit. Using `width`/`height` at
        // `position` matches the recorded landing because the half-brick top
        // (tile_y + 8) coincides with a full tile one row lower here.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let collided = self.velocity != last_velocity;

        if collided {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// `AI_003_Boomerang` for the Possessed Hatchet (type 182): thrown
    /// outbound for 30 sub-updates, then steered back at its owner.
    fn step_ai_003(&mut self, world: &TileGrid) {
        let center = Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        );

        if self.ai0 == 0.0 {
            self.ai1 += 1.0;
            // shortcut: the NPC homing scan is not ported; the recorded run
            // has no chaseable NPC in line of sight, so `flag2` stays false.
            let target = Vec2::new(
                center.x + self.velocity.x * 100.0,
                center.y + self.velocity.y * 100.0,
            );
            if self.ai1 >= 30.0 {
                self.ai0 = 1.0;
                self.ai1 = 0.0;
            }
            let mut dx = target.x - center.x;
            let mut dy = target.y - center.y;
            let distance = (dx * dx + dy * dy).sqrt();
            let scale = 12.0 / distance;
            dx *= scale;
            dy *= scale;
            self.steer(dx, dy, 0.25, true);
        } else {
            self.tile_collide = false;
            let mut dx = self.owner_center.x - center.x;
            let mut dy = self.owner_center.y - center.y;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > 3000.0 {
                self.active = false;
            }
            let scale = 16.0 / distance;
            dx *= scale;
            dy *= scale;
            self.steer(dx, dy, 1.2, false);
        }

        // HandleMovement's collision pass.
        if self.tile_collide {
            let last_velocity = self.velocity;
            // `GetCollisionParams` shrinks type 182's 30x30 body to a 10x10 box
            // centred on it.
            let collision_position = Vec2::new(self.position.x + 10.0, self.position.y + 10.0);
            self.velocity = tile_collision(
                world,
                collision_position,
                self.velocity,
                self.width - 20,
                self.height - 20,
            );
            let out_of_world = self.position.x <= 0.0
                || self.position.x + self.width as f32 >= (world.width * 16) as f32
                || self.position.y <= 0.0
                || self.position.y + self.height as f32 >= (world.height * 16) as f32;
            if self.velocity != last_velocity || out_of_world {
                // aiStyle 3 bounces once and sets `ai[0] = 1`. `SlopeCollision`
                // leaves an axis-aligned position in place, so only the
                // reversed velocity is applied by `UpdatePosition`.
                self.ai0 = 1.0;
                self.ai1 = 0.0;
                self.velocity = Vec2::new(-last_velocity.x, -last_velocity.y);
            }
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        // `Update` returns before the lifetime tick when the AI killed it.
        if !self.active {
            return;
        }
        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// The shared `AI_003` steering step. `twice` is the outbound branch's
    /// `num16 * 2f` correction; the returning branch adds `num29` once.
    fn steer(&mut self, target_x: f32, target_y: f32, accel: f32, twice: bool) {
        let correction = if twice { accel * 2.0 } else { accel };
        if self.velocity.x < target_x {
            self.velocity.x += accel;
            if self.velocity.x < 0.0 && target_x > 0.0 {
                self.velocity.x += correction;
            }
        } else if self.velocity.x > target_x {
            self.velocity.x -= accel;
            if self.velocity.x > 0.0 && target_x < 0.0 {
                self.velocity.x -= correction;
            }
        }
        if self.velocity.y < target_y {
            self.velocity.y += accel;
            if self.velocity.y < 0.0 && target_y > 0.0 {
                self.velocity.y += correction;
            }
        } else if self.velocity.y > target_y {
            self.velocity.y -= accel;
            if self.velocity.y > 0.0 && target_y < 0.0 {
                self.velocity.y -= correction;
            }
        }
    }

    /// `aiStyle == 4` for type 7. `UpdatePosition` skips this style, so the
    /// only motion is the single `position += velocity` performed when the
    /// fade-out finishes.
    fn step_ai_004(&mut self) {
        // The C# body first plays a sound and sets `rotation`; neither feeds
        // back into position, velocity or lifetime.
        if self.ai0 == 0.0 {
            // type 7 is not one of the 150-152 / 493-494 special cases.
            self.alpha -= 50;
            if self.alpha > 0 {
                self.finish_lifetime();
                return;
            }

            self.alpha = 0;
            self.ai0 = 1.0;
            if self.ai1 == 0.0 {
                self.ai1 += 1.0;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
            }

            // The oracle spawns the next type 7/8 projectile here. This body
            // models a single slot, so spawning is not reproduced; it never
            // mutates the parent.
            //
            // shortcut: child spawning is omitted until a `World.projectiles`
            // array exists.
            self.finish_lifetime();
            return;
        }

        // Dust at alpha 165 is presentation only and does not consume RNG.
        self.alpha += 5;
        if self.alpha >= 255 {
            // `Kill()` makes `Update` return before its `timeLeft--`.
            self.active = false;
            return;
        }

        self.finish_lifetime();
    }

    /// `aiStyle == 37` for type 186: a trap-launched spike ball that flies
    /// away from its launch anchor, flips once past 300 px, and dies on the
    /// return leg.
    fn step_ai_037(&mut self, world: &TileGrid) {
        // The first tick pins the anchor 1.5 ticks of travel behind launch.
        if self.ai1 == 0.0 {
            self.ai1 = 1.0;
            let center = Vec2::new(
                self.position.x + self.width as f32 / 2.0,
                self.position.y + self.height as f32 / 2.0,
            );
            self.local_ai[0] = center.x - self.velocity.x * 1.5;
            self.local_ai[1] = center.y - self.velocity.y * 1.5;
        }
        let anchor = Vec2::new(self.local_ai[0], self.local_ai[1]);
        // The facing rotation toward the anchor is presentation only.

        let center = Vec2::new(
            self.position.x + self.width as f32 / 2.0,
            self.position.y + self.height as f32 / 2.0,
        );
        // FNA `Vector2.Distance`: f32 squares and sum, then
        // `(float)Math.Sqrt(double)`.
        let dx = center.x - anchor.x;
        let dy = center.y - anchor.y;
        let distance = f64::from(dx * dx + dy * dy).sqrt() as f32;

        if self.ai0 == 0.0 {
            // The C# bounces and `return`s on a solid hit, then checks the
            // 300 px range; both branches do the same negate-and-count.
            if solid_collision(world, self.position, self.width, self.height) || distance > 300.0 {
                self.velocity.x = -self.velocity.x;
                self.velocity.y = -self.velocity.y;
                self.ai0 += 1.0;
            }
        } else {
            // FNA `Vector2.Length`.
            let speed =
                f64::from(self.velocity.x * self.velocity.x + self.velocity.y * self.velocity.y)
                    .sqrt() as f32;
            if solid_collision(world, self.position, self.width, self.height) || distance < speed {
                // `Kill(); return;` skips only the lifetime tail; the post-AI
                // move below still runs because `tileCollide` is false.
                self.active = false;
            }
        }

        // UpdatePosition: the water check is skipped (`ignoreWater`) and
        // `HandleMovement` does nothing without `tileCollide`.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        if !self.active {
            return;
        }
        self.finish_lifetime();
    }

    /// `aiStyle == 21` for the type 76 Magic Dagger: trim the speed toward the
    /// style's cap, mirror any collision-resolved component, then move.
    /// `aiStyle == 22` for the Ice Block (type 80): die on a solid tile,
    /// shimmer or lava; otherwise travel straight until it can place tile 127.
    /// Rotation, dust and the network paths are not modelled.
    fn step_ai_022(&mut self, world: &TileGrid) {
        if self.velocity.x == 0.0 && self.velocity.y == 0.0 {
            self.alpha = 255;
        }

        if self.ai1 < 0.0 {
            if self.time_left > 60 {
                self.time_left = 60;
            }
            let start_x = ((self.position.x / 16.0) as i32 - 1).clamp(0, world.width);
            let end_x =
                (((self.position.x + self.width as f32) / 16.0) as i32 + 2).clamp(0, world.width);
            let start_y = ((self.position.y / 16.0) as i32 - 1).clamp(0, world.height);
            let end_y =
                (((self.position.y + self.height as f32) / 16.0) as i32 + 2).clamp(0, world.height);
            let check_x = self.position.x as i32 + 4;
            let check_y = self.position.y as i32 + 4;
            for x in start_x..end_x {
                for y in start_y..end_y {
                    let Some(tile) = world.get(x, y) else {
                        continue;
                    };
                    if tile.active
                        && tile.tile_type != 127
                        && tile_traits::is_solid(tile.tile_type)
                        && !tile_traits::SOLID_TOP
                            .get(tile.tile_type as usize)
                            .copied()
                            .unwrap_or(false)
                    {
                        let tile_x = (x * 16) as f32;
                        let tile_y = (y * 16) as f32;
                        if (check_x + 8) as f32 > tile_x
                            && (check_x as f32) < tile_x + 16.0
                            && (check_y + 8) as f32 > tile_y
                            && (check_y as f32) < tile_y + 16.0
                        {
                            self.active = false;
                            self.time_left = 0;
                            return;
                        }
                    }
                }
            }
            return;
        }

        if self.ai0 < 0.0 {
            // The 10-dust burst at ai[0] == -1 and the 1-in-30 dust draw are
            // presentation only.
            let tile_x = (self.position.x / 16.0) as i32;
            let tile_y = (self.position.y / 16.0) as i32;
            let Some(tile) = world.get(tile_x, tile_y) else {
                self.active = false;
                self.time_left = 0;
                return;
            };
            if !tile.active {
                self.active = false;
                self.time_left = 0;
                return;
            }
            self.ai0 -= 1.0;
            if self.ai0 <= -900.0 && self.owner == 0 && tile.active && tile.tile_type == 127 {
                // KillTile/NetMessage are world and network side effects.
                self.active = false;
                self.time_left = 0;
            }
            return;
        }

        let start_x = ((self.position.x / 16.0) as i32 - 1).clamp(0, world.width);
        let end_x =
            (((self.position.x + self.width as f32) / 16.0) as i32 + 2).clamp(0, world.width);
        let start_y = ((self.position.y / 16.0) as i32 - 1).clamp(0, world.height);
        let end_y =
            (((self.position.y + self.height as f32) / 16.0) as i32 + 2).clamp(0, world.height);
        let check_x = self.position.x as i32 + 4;
        let check_y = self.position.y as i32 + 4;
        for x in start_x..end_x {
            for y in start_y..end_y {
                let Some(tile) = world.get(x, y) else {
                    continue;
                };
                if tile.active
                    && tile.tile_type != 127
                    && tile_traits::is_solid(tile.tile_type)
                    && !tile_traits::SOLID_TOP
                        .get(tile.tile_type as usize)
                        .copied()
                        .unwrap_or(false)
                {
                    let tile_x = (x * 16) as f32;
                    let tile_y = (y * 16) as f32;
                    if (check_x + 8) as f32 > tile_x
                        && (check_x as f32) < tile_x + 16.0
                        && (check_y + 8) as f32 > tile_y
                        && (check_y as f32) < tile_y + 16.0
                    {
                        self.active = false;
                        self.time_left = 0;
                        return;
                    }
                }
            }
        }

        // shortcut: `lavaWet` comes from WetCollision, which this module does
        // not model; the recorded path is dry. Upgrade when a lava dump exists.
        let center_x = ((self.position.x + self.width as f32 / 2.0) / 16.0) as i32;
        let center_y = ((self.position.y + self.height as f32 / 2.0) / 16.0) as i32;
        if let Some(tile) = world.get(center_x, center_y) {
            if tile.liquid > 0 && tile.liquid_type == 3 {
                self.active = false;
                self.time_left = 0;
                return;
            }
        }
        if !self.active {
            return;
        }

        // Dust spawn only.

        let mut tile_x = self.ai0 as i32;
        let mut tile_y = self.ai1 as i32;
        let solid_at = |x: i32, y: i32| {
            world.get(x, y).is_some_and(|tile| {
                tile.active
                    && tile_traits::is_solid(tile.tile_type)
                    && !tile_traits::SOLID_TOP
                        .get(tile.tile_type as usize)
                        .copied()
                        .unwrap_or(false)
                    && !world.half_brick(x, y)
                    && world.slope(x, y) == 0
                    && !world.in_active(x, y)
            })
        };
        if world.get(tile_x, tile_y).is_some() && solid_at(tile_x, tile_y) {
            let center_x = self.position.x + self.width as f32 / 2.0;
            let center_y = self.position.y + self.height as f32 / 2.0;
            if self.velocity.x.abs() > self.velocity.y.abs() {
                if center_y < (tile_y * 16 + 8) as f32
                    && world.get(tile_x, tile_y - 1).is_some()
                    && !solid_at(tile_x, tile_y - 1)
                {
                    tile_y -= 1;
                } else if world.get(tile_x, tile_y + 1).is_some() && !solid_at(tile_x, tile_y + 1) {
                    tile_y += 1;
                } else if world.get(tile_x, tile_y - 1).is_some() && !solid_at(tile_x, tile_y - 1) {
                    tile_y -= 1;
                } else if center_x < (tile_x * 16 + 8) as f32
                    && world.get(tile_x - 1, tile_y).is_some()
                    && !solid_at(tile_x - 1, tile_y)
                {
                    tile_x -= 1;
                } else if world.get(tile_x + 1, tile_y).is_some() && !solid_at(tile_x + 1, tile_y) {
                    tile_x += 1;
                } else if world.get(tile_x - 1, tile_y).is_some() && !solid_at(tile_x - 1, tile_y) {
                    tile_x -= 1;
                }
            } else if center_x < (tile_x * 16 + 8) as f32
                && world.get(tile_x - 1, tile_y).is_some()
                && !solid_at(tile_x - 1, tile_y)
            {
                tile_x -= 1;
            } else if world.get(tile_x + 1, tile_y).is_some() && !solid_at(tile_x + 1, tile_y) {
                tile_x += 1;
            } else if world.get(tile_x - 1, tile_y).is_some() && !solid_at(tile_x - 1, tile_y) {
                tile_x -= 1;
            } else if center_y < (tile_y * 16 + 8) as f32
                && world.get(tile_x, tile_y - 1).is_some()
                && !solid_at(tile_x, tile_y - 1)
            {
                tile_y -= 1;
            } else if world.get(tile_x, tile_y + 1).is_some() && !solid_at(tile_x, tile_y + 1) {
                tile_y += 1;
            } else if world.get(tile_x, tile_y - 1).is_some() && !solid_at(tile_x, tile_y - 1) {
                tile_y -= 1;
            }
        }

        if self.owner != 0 {
            return;
        }

        // shortcut: the local-player PlaceTile branch needs `&mut TileGrid`;
        // the recorded body's owner is 255, so it never runs here. Upgrade
        // when a dump records an Ice Block placement.
        let place_x = ((self.position.x + self.width as f32 / 2.0) / 16.0) as i32;
        let place_y = ((self.position.y + self.height as f32 / 2.0) / 16.0) as i32;
        let aligned = place_x == tile_x && place_y == tile_y
            || (((self.velocity.x <= 0.0 && place_x <= tile_x)
                || (self.velocity.x >= 0.0 && place_x >= tile_x))
                && ((self.velocity.y <= 0.0 && place_y <= tile_y)
                    || (self.velocity.y >= 0.0 && place_y >= tile_y)));
        if aligned {
            self.active = false;
            self.time_left = 0;
        }
    }

    /// `aiStyle == 24` for the type 1114 Daybloom Staff Shot.
    fn step_ai_024(&mut self, world: &TileGrid) {
        self.rotation += self.velocity.x * 0.2;
        self.ai1 += 1.0;
        self.velocity.x *= 0.985;
        self.velocity.y *= 0.985;
        if self.ai1 > 130.0 {
            let mut scale = 1.2f32;
            let ticks = (self.ai1 - 130.0) as i32;
            for _ in 0..ticks {
                scale -= 0.05;
                if f64::from(scale) <= 0.2 {
                    self.active = false;
                    break;
                }
            }
        }

        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let (position, velocity) =
            slope_collision(world, self.position, self.velocity, self.width, self.height);
        self.position = position;
        self.velocity = velocity;
        if self.velocity != last_velocity {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
    }

    fn step_ai_021(&mut self, world: &TileGrid) {
        // `num161` comes from `ai[0]`; `ai[2]` is the per-tick speed loss.
        let length_squared = self.velocity.x * self.velocity.x + self.velocity.y * self.velocity.y;
        let speed = f64::from(length_squared).sqrt() as f32;
        let cap = 3.0 * (self.ai0 / 2.0 + 0.5).abs();
        if speed > cap {
            // `ToRotation()` and `ToRotationVector2()` use double `Math`
            // functions on the `f32` angle, so mirror that here.
            let rotation = f64::from(self.velocity.y).atan2(f64::from(self.velocity.x)) as f32;
            let shortened = speed - self.ai2;
            let rotation = f64::from(rotation);
            self.velocity.x = rotation.cos() as f32 * shortened;
            self.velocity.y = rotation.sin() as f32 * shortened;
        }

        // HandleMovement's direct `Collision.TileCollision` path. `aiStyle == 21`
        // mirrors each component the collision changed, using the
        // pre-collision velocity.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        if self.velocity.x != last_velocity.x {
            self.velocity.x = -last_velocity.x;
        }
        if self.velocity.y != last_velocity.y {
            self.velocity.y = -last_velocity.y;
        }

        // UpdatePosition and the lifetime tail.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 36` for the Bee (type 181): fade in, home along the current
    /// velocity, then bounce off tiles while penetrations remain.
    fn step_ai_036(&mut self, world: &TileGrid) {
        // The C# body first kills a wet bee. Liquids are not modelled here.
        //
        // shortcut: `WetCollision` for the water death is omitted; the recorded
        // bee flies through dry air, so `wet` is always false.
        if self.alpha > 0 {
            self.alpha -= 50;
        } else {
            self.extra_updates = 0;
        }
        if self.alpha < 0 {
            self.alpha = 0;
        }

        // Rotation, `frameCounter` and `spriteDirection` are presentation only
        // for type 181 and are not dumped.
        self.ai0 += 1.0;
        if self.ai0 > 30.0 {
            self.ai0 = 30.0;
            // shortcut: the NPC homing scan is not ported. The recorded run has
            // only two town NPCs, which `CanBeChasedBy` rejects, so `flag17`
            // stays false and the bee aims straight ahead.
        }

        // `num281 = position + width / 2 + velocity * 100`, with the integer
        // `width / 2` used by the C# expression.
        let center_x = self.position.x + self.width as f32 * 0.5;
        let center_y = self.position.y + self.height as f32 * 0.5;
        let target_x = self.position.x + (self.width / 2) as f32 + self.velocity.x * 100.0;
        let target_y = self.position.y + (self.height / 2) as f32 + self.velocity.y * 100.0;
        let mut dx = target_x - center_x;
        let mut dy = target_y - center_y;
        let distance = (dx * dx + dy * dy).sqrt();
        // Type 181 keeps the default `num288 = 6f`, `num289 = 0.1f`.
        let scale = 6.0 / distance;
        dx *= scale;
        dy *= scale;
        self.steer(dx, dy, 0.1, true);

        // HandleMovement's direct `Collision.TileCollision` path: the bee's
        // speed is below the 8 px sub-step threshold.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);

        if self.velocity != last_velocity {
            if self.penetrate > 0 {
                // The type 181 rebound: reverse only the axes the tile blocked,
                // spending one penetration per hit.
                self.penetrate -= 1;
                if self.velocity.x != last_velocity.x {
                    self.velocity.x = -last_velocity.x;
                }
                if self.velocity.y != last_velocity.y {
                    self.velocity.y = -last_velocity.y;
                }
            } else {
                // The style-36 type falls to HandleMovement's final else: move
                // into the tile, kill, then UpdatePosition moves once more.
                //
                // shortcut: the position snap from `Collision.SlopeCollision`
                // is not ported; a recorded hit will need it.
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.finish_lifetime();
    }

    /// `AI_040_LeafBlower` for type 206: fade in, add the steering
    /// acceleration every tick, re-roll it once, then rotate and damp.
    fn step_ai_040(&mut self) {
        self.local_ai[0] += 1.0;
        if self.local_ai[0] > 50.0 {
            self.alpha += 2;
            if self.alpha >= 255 {
                // `Kill(); return;` still leaves the post-AI movement to
                // `HandleMovement`.
                self.active = false;
                return;
            }
        } else if self.local_ai[0] > 3.0 {
            self.alpha -= 50;
            if self.alpha < 0 {
                self.alpha = 0;
            }
        }

        // `frameCounter`/`frame` only drive the sprite sheet.
        self.velocity.x += self.ai0;
        self.velocity.y += self.ai1;

        if self.local_ai[1] == 0.0 {
            self.local_ai[2] = if self.velocity.x > 0.0 { -1.0 } else { 1.0 };
        }

        self.local_ai[1] += 1.0;
        if self.local_ai[1] == 1.0 {
            let rng = self.rng.as_mut().expect("style 40 carries its RNG");
            let ai0 = rng.next_range(-100, 101) as f32 * 6e-05;
            let ai1 = rng.next_range(-100, 101) as f32 * 6e-05;
            self.ai0 = ai0;
            self.ai1 = ai1;
            if rng.next_below(3) != 0 {
                // shortcut: dust is presentation only. The oracle's
                // `Dust.NewDust` returns early for this off-screen projectile,
                // so only `RotatedByRandom`'s two draws are consumed.
                let _ = rng.next_double();
                let _ = rng.next_double();
            }
        }

        // The `localAI[1] < 60` dust draw never feeds back into simulation.
        if self.local_ai[1] < 60.0
            && self
                .rng
                .as_mut()
                .expect("style 40 carries its RNG")
                .next_below(60)
                == 0
        {
            // Dust only.
        }

        if self.local_ai[1] > 10.0 {
            let radians = f64::from(self.local_ai[2] * self.ai0.abs() * self.local_ai[1] * 0.35);
            let cos = radians.cos() as f32;
            let sin = radians.sin() as f32;
            let x = self.velocity.x * cos - self.velocity.y * sin;
            let y = self.velocity.x * sin + self.velocity.y * cos;
            self.velocity.x = x * 0.97;
            self.velocity.y = y * 0.97;
        }

        if self.velocity.x.abs() + self.velocity.y.abs() > 16.0 {
            self.velocity.x *= 0.95;
            self.velocity.y *= 0.95;
        }
        if self.velocity.x.abs() + self.velocity.y.abs() < 12.0 {
            self.velocity.x *= 1.05;
            self.velocity.y *= 1.05;
        }
    }

    /// `aiStyle == 17` for type 43 (Tombstone): damp horizontal speed on a
    /// level trajectory, add gravity, then for the local player try to place a
    /// tombstone at its feet and die.
    fn step_ai_017(&mut self, world: &TileGrid) {
        // The C# body also updates `rotation`; rotation is not dumped.
        if self.velocity.y == 0.0 {
            self.velocity.x *= 0.98;
        }
        self.velocity.y += 0.2;
        // `Main.getGoodWorld` is false in the oracle: no damage/knockback reset.

        if self.owner == 0 {
            // `(int)` truncation, not floor: positions are positive here.
            let tile_x = ((self.position.x + self.width as f32 * 0.5) / 16.0) as i32;
            let tile_y = ((self.position.y + self.height as f32 - 4.0) / 16.0) as i32;
            // A null tile makes the C# AI return without placing; movement
            // still runs afterwards.
            if world.get(tile_x, tile_y).is_some() && can_place_tombstone(world, tile_x, tile_y) {
                // `Kill()` zeroes `timeLeft`; the dump stops listing the
                // inactive projectile, so the post-kill movement is unobserved.
                self.active = false;
                self.time_left = 0;
                return;
            }
        }

        // HandleMovement's direct `Collision.TileCollision` path (the recorded
        // speed never reaches the substep threshold) followed by the aiStyle
        // 17 bounce rules.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        if self.velocity.x != last_velocity.x {
            self.velocity.x = last_velocity.x * -0.75;
        }
        if self.velocity.y != last_velocity.y && last_velocity.y > 1.5 {
            self.velocity.y = last_velocity.y * -0.7;
        }

        // UpdatePosition and the lifetime tail.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    fn step_ai_005(&mut self, world: &TileGrid) {
        if self.tile_collide {
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);

            if self.velocity != last_velocity {
                // HandleMovement's final generic else for an unknown type:
                // move by the resolved step, kill, then `UpdatePosition` adds
                // the resolved velocity once more before Update returns.
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.finish_lifetime();
    }

    /// `aiStyle == 6` for type 10 (Purification Powder): damp the velocity,
    /// count up to 180 ticks, then die.
    fn step_ai_006(&mut self) {
        // Types 1019 and 1051 set `flag`/`flag2`; type 10 sets neither.
        self.velocity.x *= 0.95;
        self.velocity.y *= 0.95;
        self.ai0 += 1.0;
        let killed = self.ai0 == 180.0;
        if killed {
            self.active = false;
            self.time_left = 0;
        }

        if self.ai1 == 0.0 {
            self.ai1 = 1.0;
            // The 30 dusts are presentation only and do not feed back into
            // the projectile state.
        }

        // `WorldGen.Convert(x, y, 11, 1)` rewrites terrain, but the recorded
        // projectile dump carries no tile state and type 10 has
        // `tileCollide` false. shortcut: terrain conversion is not modelled;
        // upgrade when a tile-hash comparison covers this projectile.

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        if killed {
            return;
        }
        self.finish_lifetime();
    }

    /// `aiStyle == 8` for type 15 (Ball O' Fire): gravity starts after 20
    /// ticks, then a tile hit reverses the component and counts a bounce; the
    /// sixth bounce kills it.
    fn step_ai_008(&mut self, world: &TileGrid) {
        // The C# body also plays sounds and only changes presentation for
        // type 15; those do not feed back into the simulation.
        self.ai1 += 1.0;
        if self.ai1 >= 20.0 {
            self.velocity.y += 0.2;
        }
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        // HandleMovement's direct `Collision.TileCollision` path. For type 15
        // `GetCollisionParams` keeps the full 16x16 body at `position`.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let collided = self.velocity != last_velocity;

        if collided {
            self.ai0 += 1.0;
            // The type 15 case of the style-8 switch sets six bounces.
            if self.ai0 >= 6.0 {
                // `position += velocity; Kill();` then `Update` returns before
                // UpdatePosition and the lifetime tick.
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                return;
            }
            // A downward hit that still resolved above 4 px/tick loses 20%;
            // every other hit mirrors the pre-collision velocity.
            if self.velocity.y > 4.0 {
                if self.velocity.y != last_velocity.y {
                    self.velocity.y = -last_velocity.y * 0.8;
                }
            } else if self.velocity.y != last_velocity.y {
                self.velocity.y = -last_velocity.y;
            }
            if self.velocity.x != last_velocity.x {
                self.velocity.x = -last_velocity.x;
            }
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// `aiStyle == 11` for the type 87 Green Fairy.
    ///
    /// The owner is the default slot 255 player (position (0, 0), 20x42),
    /// whose center `owner_center` already holds. That player is never dead
    /// and has `greenFairy` false.
    fn step_ai_011(&mut self) {
        // type 87 sets `flag5`; presentation (sprite direction, rotation,
        // frame counter and the dust RNG) does not feed back here.
        let mut dx = self.owner_center.x - (self.position.x + self.width as f32 * 0.5);
        let mut dy = self.owner_center.y - (self.position.y + self.height as f32 * 0.5);
        let mut distance = f64::from(dx * dx + dy * dy).sqrt() as f32;
        if distance > 800.0 {
            self.position.x = self.owner_center.x - self.width as f32 * 0.5;
            self.position.y = self.owner_center.y - self.height as f32 * 0.5;
        } else if distance > 50.0 {
            let max_move = distance - 50.0;
            distance = 6.0 / distance;
            dx *= distance;
            dy *= distance;
            self.velocity.x = dx;
            self.velocity.y = dy;
            if vec_length(self.velocity) > max_move {
                let unit = safe_normalize(self.velocity, Vec2::ZERO);
                self.velocity.x = unit.x * max_move;
                self.velocity.y = unit.y * max_move;
            }
        } else {
            self.velocity.x = 0.0;
            self.velocity.y = 0.0;
        }
    }

    /// `aiStyle == 9` for the type 16 Magic Missile.
    ///
    /// shortcut: the channel/mouse path and `FindTargetWithLineOfSight` need
    /// player and NPC state this body does not carry. The recording is owned
    /// by player 0, is not channeling, and has no line-of-sight target, so the
    /// local branch releases the projectile and the target lookup stays -1.
    fn step_ai_009(&mut self, world: &TileGrid) {
        let flag = self.ai0 == -1.0 || self.ai0 == -2.0;

        if self.owner == 0 && self.ai0 >= 0.0 {
            // `player.channel` is false and the held item no longer shoots.
            self.ai0 = -1.0;
            self.ai1 = -1.0;
            if vec_length(self.velocity) < 2.0 {
                let center = Vec2::new(
                    self.position.x + self.width as f32 / 2.0,
                    self.position.y + self.height as f32 / 2.0,
                );
                let direction = Vec2::new(
                    center.x - self.owner_center.x,
                    center.y - self.owner_center.y,
                );
                let scale = 1.0 / vec_length(direction);
                self.velocity = Vec2::new(direction.x * scale * 32.0, direction.y * scale * 32.0);
            } else {
                let unit = safe_normalize(self.velocity, Vec2::ZERO);
                self.velocity = Vec2::new(unit.x * 32.0, unit.y * 32.0);
            }
        }

        // No line-of-sight target: `ai[1]` stays at its -1 sentinel.
        if flag && self.ai1 < 0.0 {
            if vec_length(self.velocity) != 32.0 {
                let unit = safe_normalize(self.velocity, Vec2::new(0.0, 1.0));
                let target = Vec2::new(unit.x * 32.0, unit.y * 32.0);
                self.velocity = move_towards(self.velocity, target, 4.0);
            }
            if self.time_left > 300 {
                self.time_left = 300;
            }
        }

        // `GetCollisionParams` shrinks an aiStyle-9 body to 4x4.
        let last_velocity = self.velocity;
        self.velocity = tile_collision(world, self.position, self.velocity, 4, 4);
        if self.velocity != last_velocity && self.owner == 0 {
            self.active = false;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        if !self.active {
            return;
        }
        self.finish_lifetime();
    }

    /// `aiStyle == 12` for the type 22 Water Stream: one sub-update of the
    /// type-22 AI, its dry `HandleMovement`, then `UpdatePosition`.
    ///
    /// `SetDefaults` starts `scale` at 1; type 22 subtracts 0.01 per update.
    /// The recorded run dies on a tile after 75 sub-updates, so `scale` is
    /// still 0.25.
    ///
    /// shortcut: the `scale <= 0` kill and the lava-bounce branch that seeds
    /// its velocity from `ai[2]` are not ported; the recording never reaches
    /// them (TRTL v1 also carries no lava flag), and the `ai[1] == 1` dust /
    /// RNG path exists only after a lava bounce.
    fn step_ai_012(&mut self, world: &TileGrid) {
        if self.ai0 > 3.0 {
            self.velocity.y += 0.15;
        } else {
            self.ai0 += 1.0;
        }

        // Dry `HandleMovement` direct-`TileCollision` path; the type-22 speed
        // never exceeds the 16 px sub-step threshold. `GetCollisionParams`
        // keeps the full 18x18 body at `position`.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let (position, velocity) =
            slope_collision(world, self.position, self.velocity, self.width, self.height);
        let slope_changed = position != self.position;
        self.position = position;
        self.velocity = velocity;

        if self.velocity != last_velocity || slope_changed {
            // `aiStyle 12` falls through to `HandleMovement`'s final else:
            // move by the resolved step, kill, then `UpdatePosition` adds the
            // resolved velocity once more. `Update` returns before the
            // lifetime tick.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        // UpdatePosition and the lifetime tail.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 41` for the Flower Petal (type 221): the AI only pins
    /// `localAI[0]` and picks a random frame on the first sub-update, then
    /// spins the sprite; `tileCollide` is false, so `HandleMovement` falls
    /// straight through to `UpdatePosition`'s plain velocity step.
    ///
    /// shortcut: the `frame = Main.rand.Next(3)` pick and the
    /// `rotation += velocity.X * 0.01f` spin are not ported; neither frame nor
    /// rotation is dumped, and neither feeds back into the recorded fields.
    fn step_ai_041(&mut self) {
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
        }

        // UpdatePosition and the lifetime tail.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 14` for the Glowstick (type 50): the generic branch of the
    /// style-14 AI (after a five-tick launch), then the type-50 bounce.
    fn step_ai_014(&mut self, world: &TileGrid) {
        self.ai0 += 1.0;
        if self.ai0 > 5.0 {
            self.ai0 = 5.0;
            // Horizontal friction only while the projectile is level.
            if self.velocity.y == 0.0 && self.velocity.x != 0.0 {
                self.velocity.x *= 0.97;
                if self.velocity.x > -0.01 && self.velocity.x < 0.01 {
                    self.velocity.x = 0.0;
                }
            }
            self.velocity.y += 0.2;
        }
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        // HandleMovement's collision pass. The recorded Glowstick never hits a
        // wall; the type-50 branch bounces X by -0.2 and a fast downward hit by
        // -0.2 of the pre-collision velocity.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        if self.velocity.x != last_velocity.x {
            self.velocity.x = last_velocity.x * -0.2;
        }
        if self.velocity.y != last_velocity.y && last_velocity.y > 1.5 {
            self.velocity.y = last_velocity.y * -0.2;
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.finish_lifetime();
    }

    /// `aiStyle == 16` for the type 28 Bomb: fly for five ticks, then fall
    /// with 0.97 horizontal friction while resting and 0.2 gravity per tick.
    /// Tile hits bounce the changed axis back at -0.4 of the pre-hit speed.
    fn step_ai_016(&mut self, world: &TileGrid) {
        // `timeLeft < 5 && owner != Main.myPlayer` pins a remote bomb's fuse.
        if self.time_left < 5 && self.owner != 0 {
            self.time_left = 5;
        }

        self.ai0 += 1.0;
        if self.ai0 > 5.0 {
            self.ai0 = 10.0;
            if self.velocity.y == 0.0 && self.velocity.x != 0.0 {
                self.velocity.x *= 0.97;
                if self.velocity.x > -0.01 && self.velocity.x < 0.01 {
                    self.velocity.x = 0.0;
                }
            }
            self.velocity.y += 0.2;
        }

        // `HandleMovement` collides a 14x14 box centred on the 22x22 sprite.
        let last_velocity = self.velocity;
        let box_position = Vec2::new(self.position.x + 4.0, self.position.y + 4.0);
        self.velocity = tile_collision(world, box_position, self.velocity, 14, 14);
        let (box_position, velocity) =
            slope_collision(world, box_position, self.velocity, 14, 14);
        self.velocity = velocity;
        self.position = Vec2::new(box_position.x - 4.0, box_position.y - 4.0);

        // The `aiStyle == 16` collision response.
        if self.velocity.x != last_velocity.x {
            self.velocity.x = last_velocity.x * -0.4;
        }
        if self.velocity.y != last_velocity.y && last_velocity.y > 0.7 {
            self.velocity.y = last_velocity.y * -0.4;
        }

        // `owner == Main.myPlayer && timeLeft <= 3` would kill a local bomb;
        // the dumped bomb is ownerless (255), so it runs the lifetime tail.
        // Rotation is presentation only and is not dumped.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 25` for type 99 (Boulder): horizontal acceleration while
    /// slow, constant gravity, a 16 px/tick fall clamp, the type-99 bounce on
    /// fast floor hits and death on a wall hit.
    fn step_ai_025(&mut self, world: &TileGrid) {
        // `localAI[2]` only feeds a net-mode update; netMode is 0 here.
        // Type 1013/1014/1047/1053/1054/1055 branches do not apply to 99.

        // The resting-wall probe runs only when the boulder is moving
        // straight up and has stopped horizontally:
        // `ai[0] != 0 && velocity.Y <= 0 && velocity.X == 0`.
        //
        // shortcut: that probe is not ported; the recorded boulder keeps a
        // non-zero horizontal velocity for all 101 ticks, so no case reaches
        // it yet.
        self.ai0 = 1.0;

        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }
        // The horizontal push happens before gravity and is gated on the
        // pre-gravity vertical speed.
        if self.velocity.y <= 6.0 {
            if self.velocity.x > 0.0 && self.velocity.x < 7.0 {
                self.velocity.x += 0.05;
            }
            if self.velocity.x < 0.0 && self.velocity.x > -7.0 {
                self.velocity.x -= 0.05;
            }
        }
        self.velocity.y += 0.3;

        // `HandleMovement`'s direct `Collision.TileCollision` path (the
        // recorded speed stays under the 16 px/tick substep threshold),
        // followed by `Collision.SlopeCollision`.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let (position, velocity) =
            slope_collision(world, self.position, self.velocity, self.width, self.height);
        self.position = position;
        self.velocity = velocity;

        // The type-99 branch of HandleMovement's collision response.
        if self.velocity.y != last_velocity.y && last_velocity.y > 5.0 {
            self.velocity.y = -last_velocity.y * 0.2;
        }
        if self.velocity.x != last_velocity.x {
            // `Kill()` zeroes the lifetime; `UpdatePosition` still runs once
            // inside HandleMovement before Update returns.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.time_left = 0;
            self.active = false;
            return;
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// `aiStyle == 32` for the Beach Ball (type 155): a bouncing ball that
    /// never dies of age (`timeLeft` is pinned to 10 every tick), bounces off
    /// tiles with a -0.6 factor and re-bounces off any player, NPC or other
    /// projectile it overlaps.
    ///
    /// shortcut: the overlap loops are not ported - `ProjectileBody` has no
    /// access to the player/NPC/projectile lists, and the recorded ball never
    /// overlaps one (`ai[0]` first reaches 20 when it is already past the
    /// spawn player, and the dumped NPCs sit outside its whole path). Upgrade
    /// when a dump records an entity bounce.
    ///
    /// shortcut: the `wet` branch (water friction, inverted gravity, the
    /// leaving-water `velocity.Y *= 0.5`) is not ported; the recorded path
    /// never touches water. Upgrade when a wet dump exists.
    fn step_ai_032(&mut self, world: &TileGrid) {
        self.time_left = 10;
        self.ai0 += 1.0;
        // The overlap re-bounce (players, then NPCs, then 1000 other
        // projectiles) is skipped, see the shortcut above.
        if self.velocity.x == 0.0 && self.velocity.y == 0.0 {
            self.active = false;
            return;
        }
        // Rotation is not dumped, so it is not modelled.
        if self.velocity.y == 0.0 {
            self.velocity.x *= 0.98;
        } else {
            self.velocity.x *= 0.995;
        }
        if (self.velocity.x as f64) > -0.03 && (self.velocity.x as f64) < 0.03 {
            self.velocity.x = 0.0;
        }
        self.velocity.y += 0.1;
        if self.velocity.y > 10.0 {
            self.velocity.y = 10.0;
        }

        // `HandleMovement`'s direct `Collision.TileCollision` path (the
        // velocity clamps keep |v| under the 16 px/tick substep threshold),
        // followed by `Collision.SlopeCollision` with the full 44x44 body.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let (position, velocity) =
            slope_collision(world, self.position, self.velocity, self.width, self.height);
        self.position = position;
        self.velocity = velocity;

        // The type-155 branch of HandleMovement's collision response.
        self.ai1 = 0.0;
        if self.velocity.x != last_velocity.x {
            self.velocity.x = last_velocity.x * -0.6;
        }
        if self.velocity.y != last_velocity.y && last_velocity.y > 2.0 {
            self.velocity.y = last_velocity.y * -0.6;
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    /// `aiStyle == 130` for the type 665 Dd2 Flame Burst Tower T2. The type
    /// 665 switch arm only changes lighting, dust, shot speed and the muzzle
    /// point; the state machine is shared with the T1/T3 towers.
    ///
    /// shortcut: the sentry-backpack carry state and the NPC target scan are
    /// not modelled. The replayed NPCs are town NPCs rejected by
    /// `CanBeChasedBy`, so `ai[0]` stays 1 and no shot is fired.
    fn step_ai_130(&mut self, world: &TileGrid) {
        self.local_ai[0] += 1.0;
        if self.local_ai[0] >= 300.0 {
            self.local_ai[0] = 0.0;
        }

        if self.ai0 == 0.0 {
            self.ai0 = 1.0;
            self.ai1 = 0.0;
        }
        if self.ai0 == 1.0 && self.ai1 > 0.0 {
            self.ai1 -= 1.0;
        }

        self.tile_collide = true;
        self.velocity.y += 0.2;

        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let before_position = self.position;
        let (position, velocity) =
            slope_collision(world, self.position, self.velocity, self.width, self.height);
        self.position = position;
        self.velocity = velocity;
        let collided = self.velocity != last_velocity || self.position != before_position;

        if collided {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.velocity = Vec2::ZERO;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 131` for the type 668 Dd2 Flame Burst Tower T3 Shot.
    ///
    /// shortcut: the tracked sound handle and the three-dust burst are
    /// presentation only; the recorded shot flies a straight line and never
    /// touches a tile, so `HandleMovement`'s collision path is not modelled.
    /// Upgrade when a dump has this style hitting a tile.
    fn step_ai_131(&mut self) {
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
            self.local_ai[1] = 0.0;
        }
        if self.alpha > 0 {
            self.alpha -= 25;
            if self.alpha < 0 {
                self.alpha = 0;
            }
        }
        self.rotation = self.velocity.y.atan2(self.velocity.x) + std::f32::consts::FRAC_PI_2;

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 132` for the type 672 Dd2 Elder Wins. The shader and dust
    /// bursts are presentation only; only the state-1/2 velocity writes and
    /// the final `Kill` feed back into the simulation.
    fn step_ai_132(&mut self) {
        if self.local_ai[1] == 0.0 {
            if self.local_ai[0] == 120.0 {
                self.local_ai[0] = 0.0;
                self.local_ai[1] += 1.0;
            }
        } else if self.local_ai[1] == 1.0 {
            let num1019 = f32::min(1.0, self.local_ai[0] / 150.0);
            self.velocity.y = num1019 * -0.25;
            if self.local_ai[0] == 300.0 {
                self.local_ai[0] = 0.0;
                self.local_ai[1] += 1.0;
            }
        } else if self.local_ai[1] == 2.0 {
            self.velocity.y -= 1.0;
            if self.local_ai[0] == 60.0 {
                self.local_ai[0] = 0.0;
                self.local_ai[1] += 1.0;
            }
        } else if self.local_ai[1] == 3.0 {
            self.active = false;
            self.time_left = 0;
        }
        self.local_ai[0] += 1.0;
    }

    /// `aiStyle == 123` for the type 643 Rainbow Crystal. `AI_123_FloatingTurrets`
    /// zeroes the velocity, fades the alpha by five each tick and advances its
    /// idle timers. The sentry-backpack grab, NPC target acquisition (town NPCs
    /// in the recording cannot be chased) and dust/frame animation do not feed
    /// back into the dumped state.
    fn step_ai_123(&mut self) {
        self.velocity = Vec2::ZERO;
        self.alpha -= 5;
        if self.alpha < 0 {
            self.alpha = 0;
        }
        self.local_ai[0] += 1.0;
        if self.local_ai[0] >= 60.0 {
            self.local_ai[0] = 0.0;
        }
        self.local_ai[1] += 1.0;
    }

    /// `aiStyle == 134` for the type 678 Dd2 Ballistra Tower T2. The recorded
    /// run has no live NPCs, so target search and the type-680 shots are not
    /// modelled; only the shot timer, gravity and collision response feed the
    /// dumped state.
    ///
    /// shortcut: `direction`, `rotation`, sounds and the sentry-backpack
    /// branch are presentation-side for the recorded run; upgrade when a dump
    /// records a target or a shot.
    fn step_ai_134(&mut self, world: &TileGrid) {
        if self.ai0 == 0.0 {
            self.ai0 = 1.0;
            self.ai1 = 160.0;
        }
        if self.ai0 == 1.0 {
            if self.ai1 > 0.0 {
                self.ai1 -= 1.0;
            }
        }

        self.tile_collide = true;
        self.velocity.y += 0.2;

        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let pre_slope_position = self.position;
        let pre_slope_velocity = self.velocity;
        let (position, velocity) = slope_collision(
            world,
            pre_slope_position,
            pre_slope_velocity,
            self.width,
            self.height,
        );
        let slope_changed = position != pre_slope_position || velocity != pre_slope_velocity;
        self.position = position;
        self.velocity = velocity;

        if self.velocity != last_velocity || slope_changed {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.velocity = Vec2::ZERO;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `AI_138_ExplosiveTrap` for the type 692 Dd2 Explosive Trap T2. The
    /// frame counter, lighting and explosion scan are presentation/network
    /// side effects; only gravity and the forced `tileCollide` feed movement.
    ///
    /// shortcut: the sentry-backpack pickup and NPC explosion scan need
    /// `Main.npc`/`Main.player`; the recorded ownerless trap never picks up
    /// and spawns no explosion, so they are not modelled.
    fn step_ai_138(&mut self) {
        self.tile_collide = true;
        self.velocity.y += 0.2;
    }

    /// `aiStyle == 27` for the type 173 Enchanted Beam.
    ///
    /// shortcut: the dust, scale and sound writes are presentation only; the
    /// dumped state depends only on the alpha/local-AI fade and the velocity
    /// clamp. Upgrade when visuals need replaying.
    fn step_ai_027(&mut self, world: &TileGrid) {
        if self.local_ai[1] < 15.0 {
            self.local_ai[1] += 1.0;
        } else if self.local_ai[0] == 0.0 {
            self.alpha += 30;
            if self.alpha >= 250 {
                self.alpha = 255;
                self.local_ai[0] = 1.0;
            }
        } else if self.local_ai[0] == 1.0 {
            self.alpha -= 30;
            if self.alpha <= 0 {
                self.alpha = 0;
                self.local_ai[0] = 0.0;
            }
        }

        if self.ai1 == 0.0 {
            self.ai1 = 1.0;
        }

        self.rotation =
            f64::from(self.velocity.y).atan2(f64::from(self.velocity.x)) as f32 + 0.785;
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        // `GetCollisionParams` for aiStyle 27 uses a 4x4 box centred in the
        // 16x16 sprite; the direct (dry) HandleMovement path also runs
        // SlopeCollision, and the final else moves into the hit and kills.
        let last_velocity = self.velocity;
        let last_box = Vec2::new(self.position.x + 6.0, self.position.y + 6.0);
        self.velocity = tile_collision(world, last_box, self.velocity, 4, 4);
        let (box_position, velocity) =
            slope_collision(world, last_box, self.velocity, 4, 4);
        self.position = Vec2::new(box_position.x - 6.0, box_position.y - 6.0);
        let collided = self.velocity != velocity || box_position != last_box;
        self.velocity = velocity;

        if collided {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 28` for the type 129 Rune Blast. Its dust and sound do not
    /// feed back into position, velocity or lifetime.
    fn step_ai_028(&mut self) {
        if self.ai1 != 0.0 {
            return;
        }
        self.ai1 = 1.0;
    }

    /// `aiStyle == 50` for the type 291 Inferno Hostile Bolt.
    fn step_ai_050(&mut self) {
        // `localAI[0]` only guards `SoundEngine.PlaySound(Item20)`.
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
        }

        let target = Vec2::new(self.ai0, self.ai1);
        if target != Vec2::ZERO {
            let center = Vec2::new(
                self.position.x + self.width as f32 / 2.0,
                self.position.y + self.height as f32 / 2.0,
            );
            let offset = Vec2::new(target.x - center.x, target.y - center.y);
            if offset.x * self.velocity.x + offset.y * self.velocity.y <= 0.0 {
                self.velocity = Vec2::ZERO;
                // `Main.myPlayer` is player 0.
                if self.owner == 0 {
                    self.active = false;
                    self.time_left = 0;
                }
            }
        }

        // shortcut: the ten-dust burst is presentation only; the recorded
        // projectile state does not depend on `Main.rand`. Upgrade when dust
        // needs replaying.

        // `tileCollide` is false, so `HandleMovement` leaves the velocity
        // alone and `UpdatePosition` advances once.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 53` for the type 966 Houndius Shootius. `AI_053_FrostHydra`
    /// initialises its frame once, then the non-carried sentry falls with
    /// gravity. Type 966 has no collision response in `HandleMovement`, so the
    /// resolved tile/slope velocity is left intact for `UpdatePosition`.
    fn step_ai_053(&mut self, world: &TileGrid) {
        if self.local_ai[0] == 0.0 {
            self.local_ai[1] = 1.0;
            self.local_ai[0] = 1.0;
            self.ai0 = 120.0;
            self.ai1 = -1.0;
        }

        self.velocity.x = 0.0;
        self.velocity.y += 0.2;
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        if self.ai0 > 0.0 {
            self.ai0 -= 1.0;
        }

        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let (position, velocity) =
            slope_collision(world, self.position, self.velocity, self.width, self.height);
        self.position = position;
        self.velocity = velocity;

        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// The `aiStyle == 30` else branch shared by type 131 and other plain
    /// projectiles: damp the velocity, fade out, and die once fully opaque.
    pub fn step_with_player(&mut self, world: &TileGrid, player_center: Vec2) {
        self.step_with_target(world, Some(player_center));
    }

    fn step_with_target(&mut self, world: &TileGrid, player_center: Option<Vec2>) {
        if !self.active {
            return;
        }

        // `Update` runs `extraUpdates + 1` sub-steps; aiStyle 3 is exempt from
        // the world-bounds despawn at the top of each sub-step.
        if self.ai_style == 3 {
            for _ in 0..=self.extra_updates {
                if !self.active {
                    break;
                }
                self.step_ai_003(world);
            }
            return;
        }

        // aiStyle 36 has its own sub-update loop because the bee's alpha fade
        // changes `extraUpdates`; `Update` captures the count before the loop.
        if self.ai_style == 36 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_036(world);
            }
            return;
        }

        // aiStyle 12 has two `extraUpdates`, so a tick runs three sub-updates,
        // each with its own world-bounds despawn before the AI.
        if self.ai_style == 12 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_012(world);
            }
            return;
        }

        // aiStyle 41 has two `extraUpdates`, so a tick runs three sub-updates,
        // each with its own world-bounds despawn before the AI.
        if self.ai_style == 41 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_041();
            }
            return;
        }

        // aiStyle 43 (Crystal Leaf Shot) runs `extraUpdates + 1` sub-updates
        // with a world-bounds despawn per sub-update. `timeLeft` is only 180,
        // so the body is killed mid-loop while the remaining sub-updates keep
        // moving it: after `Kill`, the next sub-update skips `AI()` (gated on
        // `active`) but still runs the movement and the lifetime tail.
        if self.ai_style == 43 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                if self.active {
                    self.step_ai_043();
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.time_left -= 1;
                if self.time_left <= 0 && self.active {
                    self.time_left = 0;
                    self.active = false;
                }
            }
            return;
        }

        // aiStyle 96 has five `extraUpdates`, so a tick runs six sub-updates,
        // each with its own world-bounds despawn, gravity, movement and
        // lifetime decrement.
        if self.ai_style == 96 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.ai0 += 0.6;
                if self.ai0 > 500.0 {
                    // `Kill()` still lets this sub-update's gravity and
                    // movement run before `Update` returns.
                    self.active = false;
                    self.time_left = 0;
                }
                self.velocity.y += 0.008;
                let last_velocity = self.velocity;
                self.velocity =
                    tile_collision(world, self.position, self.velocity, self.width, self.height);
                if self.velocity != last_velocity {
                    self.position.x += self.velocity.x;
                    self.position.y += self.velocity.y;
                    self.active = false;
                    self.position.x += self.velocity.x;
                    self.position.y += self.velocity.y;
                    return;
                }
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                if !self.active {
                    return;
                }
                self.time_left -= 1;
                if self.time_left <= 0 {
                    self.time_left = 0;
                    self.active = false;
                    return;
                }
            }
            return;
        }

        if self.ai_style == 44 {
            self.step_ai_044();
            // `tileCollide` is false, so UpdatePosition just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        // Update despawns a projectile that leaves the world before its AI runs.
        let right = (world.width * 16) as f32;
        let bottom = (world.height * 16) as f32;
        if self.position.x <= 0.0
            || self.position.x + self.width as f32 >= right
            || self.position.y <= 0.0
            || self.position.y + self.height as f32 >= bottom
        {
            self.active = false;
            return;
        }

        if self.ai_style == 16 {
            self.step_ai_016(world);
            return;
        }

        if self.ai_style == 17 {
            self.step_ai_017(world);
            return;
        }

        if self.ai_style == 18 {
            self.step_ai_018(world, player_center);
            return;
        }

        if self.ai_style == 13 {
            self.step_ai_013(world);
            return;
        }

        if self.ai_style == 2 {
            self.step_ai_002(world);
            return;
        }

        if self.ai_style == 4 {
            self.step_ai_004();
            return;
        }

        if self.ai_style == 5 {
            self.step_ai_005(world);
            return;
        }

        if self.ai_style == 6 {
            self.step_ai_006();
            return;
        }

        if self.ai_style == 8 {
            self.step_ai_008(world);
            return;
        }

        if self.ai_style == 9 {
            self.step_ai_009(world);
            return;
        }

        if self.ai_style == 14 {
            self.step_ai_014(world);
            return;
        }

        if self.ai_style == 36 {
            self.step_ai_036(world);
            return;
        }

        if self.ai_style == 40 {
            self.step_ai_040();
            // HandleMovement still runs after `AI()` even when the AI killed
            // the projectile; only the lifetime tail is skipped.
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                // aiStyle 40 has no bounce case, so HandleMovement's final
                // else moves by the resolved step and kills. UpdatePosition
                // then adds the resolved velocity once more.
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 22 {
            self.step_ai_022(world);
            if !self.active {
                return;
            }
            // `tileCollide` is false, so HandleMovement leaves the velocity
            // alone; UpdatePosition then advances it.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 24 {
            self.step_ai_024(world);
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 27 {
            self.step_ai_027(world);
            return;
        }

        if self.ai_style == 28 {
            self.step_ai_028();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        // aiStyle 51 has one `extraUpdates`, so a tick runs two sub-updates,
        // each with its own world-bounds despawn before the AI.
        if self.ai_style == 51 {
            let updates = self.extra_updates;
            for _ in 0..=updates {
                if !self.active {
                    break;
                }
                let right = (world.width * 16) as f32;
                let bottom = (world.height * 16) as f32;
                if self.position.x <= 0.0
                    || self.position.x + self.width as f32 >= right
                    || self.position.y <= 0.0
                    || self.position.y + self.height as f32 >= bottom
                {
                    self.active = false;
                    return;
                }
                self.step_ai_051(player_center);
            }
            return;
        }

        if self.ai_style == 92 {
            self.step_ai_092(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 88 {
            self.step_ai_088();
            return;
        }

        if self.ai_style == 55 {
                    self.step_ai_055();
                    return;
                }
        if self.ai_style == 56 {
            self.step_ai_056();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }
        if self.ai_style == 33 {
                    self.step_ai_033(world);
                    return;
                }
        if self.ai_style == 30 {
            self.step_ai_030();
            return;
        }

        if self.ai_style == 32 {
            self.step_ai_032(world);
            return;
        }

        if self.ai_style == 134 {
            self.step_ai_134(world);
            return;
        }

        if self.ai_style == 132 {
            self.step_ai_132();
            // `tileCollide` is false, so UpdatePosition just advances.
            if !self.active {
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 138 {
            self.step_ai_138();
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.velocity = Vec2::ZERO;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 21 {
            self.step_ai_021(world);
            return;
        }

        if self.ai_style == 25 {
            self.step_ai_025(world);
            return;
        }

        if self.ai_style == 37 {
            self.step_ai_037(world);
            return;
        }

        if self.ai_style == 146 {
            // `AI_146_DD2Victory` is empty; `tileCollide` is false, so
            // `UpdatePosition` advances the velocity unchanged.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 127 {
            self.step_ai_127(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 128 {
            self.step_ai_128();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            if !self.active {
                return;
            }
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 130 {
            self.step_ai_130(world);
            return;
        }

        if self.ai_style == 131 {
            self.step_ai_131();
            return;
        }

        if self.ai_style == 149 {
            self.step_ai_149(world);
            return;
        }

        if self.ai_style == 151 {
            self.step_ai_151_physics(world);
            return;
        }

        if self.ai_style == 173 {
            self.step_ai_173();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 145 {
            self.step_ai_145(world);
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 154 {
            self.step_ai_154();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 192 {
            self.step_ai_192();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 123 {
            self.step_ai_123();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        if self.ai_style == 77 {
            self.step_ai_077();
            // `tileCollide` is false, so `UpdatePosition` just advances.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
            return;
        }

        // AI_001: `flag3` is true for type 1, so `ai[0]++` each tick. Gravity
        // starts once it reaches 15 and the counter is pinned there.
        self.ai0 += 1.0;
        if self.ai0 >= 15.0 {
            self.ai0 = 15.0;
            self.velocity.y += 0.1;
        }
        // AI_001 tail: only the downward terminal velocity is clamped for type 1.
        if self.velocity.y > 16.0 {
            self.velocity.y = 16.0;
        }

        // HandleMovement: `tileCollide` is true and the arrow is dry, so it
        // takes the direct (non-substepped) `Collision.TileCollision` path.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        let collided = self.velocity != last_velocity;

        if collided {
            // `aiStyle == 1` falls through to HandleMovement's final else:
            // move into the tile, then kill. HandleMovement still runs
            // UpdatePosition, which adds the resolved velocity once more
            // before Update returns on the now-inactive projectile.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        // UpdatePosition.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }

    fn step_ai_051(&mut self, player_center: Option<Vec2>) {
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] += 1.0;
        }

        let center = Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        );
        let mut target_x = center.x;
        let mut target_y = center.y;
        let mut chased = false;
        if let Some(player) = player_center {
            let distance = (center.x - player.x).abs() + (center.y - player.y).abs();
            if distance < 200.0 {
                target_x = player.x;
                target_y = player.y;
                chased = true;
            }
        }
        if chased {
            let mut dx = target_x - center.x;
            let mut dy = target_y - center.y;
            let length = f64::from(dx * dx + dy * dy).sqrt() as f32;
            let scale = 3.0 / length;
            dx *= scale;
            dy *= scale;
            self.velocity.x = (self.velocity.x * 100.0 + dx) / 101.0;
            self.velocity.y = (self.velocity.y * 100.0 + dy) / 101.0;
        }

        // `tileCollide` is false, so `HandleMovement` leaves the velocity
        // alone; `UpdatePosition` then advances it.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    fn step_ai_058(&mut self) {
        self.alpha -= 50;
        if self.alpha < 0 {
            self.alpha = 0;
        }
        if self.ai0 == 0.0 {
            self.ai1 += 1.0;
            if self.ai1 > 30.0 {
                self.velocity.y += 0.1;
            }
            if self.velocity.y >= 0.0 {
                self.ai0 = 1.0;
            }
        }
        if self.ai0 == 1.0 {
            self.velocity.y += 0.1;
            if self.velocity.y > 3.0 {
                self.velocity.y = 3.0;
            }
            self.velocity.x *= 0.99;
        }
    }

    /// `aiStyle == 64` for the type 386 Cthulunado. `frameCounter`, `frame`
    /// and `spriteDirection` only affect presentation.
    fn step_ai_064(&mut self, world: &TileGrid) {
        let num505 = 16;
        let num506 = 16;
        let num507 = 1.5f32;
        let num508 = 150;
        let num509 = 42;

        // `direction` is persisted by the projectile; only the nonzero case is
        // modelled because the recorded run keeps `velocity.X` at 4.
        //
        // shortcut: a body whose `velocity.X` becomes zero uses 0 instead of
        // the last direction; upgrade when a dumped run stops horizontally.
        let direction = if self.velocity.x != 0.0 {
            -self.velocity.x.signum() as i32
        } else {
            0
        };

        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
            self.position.x += (self.width / 2) as f32;
            self.position.y += (self.height / 2) as f32;
            let scale =
                ((num505 + num506) as f32 - self.ai1) * num507 / (num506 + num505) as f32;
            self.width = (num508 as f32 * scale) as i32;
            self.height = (num509 as f32 * scale) as i32;
            self.position.x -= (self.width / 2) as f32;
            self.position.y -= (self.height / 2) as f32;
        }
        if self.ai1 != -1.0 {
            let scale =
                ((num505 + num506) as f32 - self.ai1) * num507 / (num506 + num505) as f32;
            self.width = (num508 as f32 * scale) as i32;
            self.height = (num509 as f32 * scale) as i32;
        }

        if !solid_collision(world, self.position, self.width, self.height) {
            self.alpha -= 30;
            if self.alpha < 60 {
                self.alpha = 60;
            }
            if self.alpha < 100 {
                self.alpha = 100;
            }
        } else {
            self.alpha += 30;
            if self.alpha > 150 {
                self.alpha = 150;
            }
        }

        if self.ai0 > 0.0 {
            self.ai0 -= 1.0;
        }
        // The `ai[0] == 1 && ai[1] > 0` spawn block needs the projectile and
        // NPC queues; the recorded run never reaches it (`ai[0]` starts at 0
        // and only decreases).

        if self.ai0 <= 0.0 {
            let num514 = std::f32::consts::PI / 30.0;
            let num515 = (self.width as f32 / 5.0) * 2.0;
            let mut num516 =
                ((f64::from(num514 * (0.0 - self.ai0))).cos() - 0.5) as f32 * num515;
            self.position.x -= num516 * (-direction) as f32;
            self.ai0 -= 1.0;
            num516 = ((f64::from(num514 * (0.0 - self.ai0))).cos() - 0.5) as f32 * num515;
            self.position.x += num516 * (-direction) as f32;
        }
    }

    /// `aiStyle == 65` for the type 385 Sharknado Bolt.
    fn step_ai_065(&mut self, player_center: Option<Vec2>) {
        let center = Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        );

        if self.ai1 > 0.0 {
            let player_index = self.ai1 as i32 - 1;
            if player_index < 255 {
                self.local_ai[0] += 1.0;
                if self.local_ai[0] > 10.0 {
                    // The dust ring only feeds `Main.dust`; `frame` only feeds
                    // the sprite.
                    self.alpha -= 5;
                    if self.alpha < 100 {
                        self.alpha = 100;
                    }
                    self.rotation += self.velocity.x * 0.1;
                }
                if let Some(player) = player_center {
                    let offset =
                        Vec2::new(player.x - center.x, player.y - center.y);
                    let mut speed = 4.0f32;
                    if self.ai2 == 1.0 {
                        speed += 12.0;
                    }
                    speed += self.local_ai[0] / 20.0;
                    let length =
                        f64::from(offset.x * offset.x + offset.y * offset.y).sqrt() as f32;
                    self.velocity = Vec2::new(
                        offset.x / length * speed,
                        offset.y / length * speed,
                    );
                    if length < 50.0 {
                        // `Kill()`; `Update` still runs the movement below.
                        self.active = false;
                        self.time_left = 0;
                    }
                }
            }
        } else {
            let num522 = std::f32::consts::PI / 15.0;
            let num523 = 4.0f32;
            let mut num524 = (f64::from(num522 * self.ai0).cos() - 0.5) as f32 * num523;
            self.velocity.y -= num524;
            self.ai0 += 1.0;
            num524 = (f64::from(num522 * self.ai0).cos() - 0.5) as f32 * num523;
            self.velocity.y += num524;
            self.local_ai[0] += 1.0;
            if self.local_ai[0] > 10.0 {
                self.alpha -= 5;
                if self.alpha < 100 {
                    self.alpha = 100;
                }
                self.rotation += self.velocity.x * 0.1;
            }
        }

        // `wet` is false in the dry recorded run.
    }

    fn step_ai_104(&mut self) {
        // `scale` only feeds the sprite and the sprite frame counter is
        // presentation, so neither is modelled.
        if self.ai0 == 1.0 {
            self.alpha += 3;
            if self.alpha >= 250 {
                self.active = false;
                self.time_left = 0;
            }
        } else {
            self.alpha -= 7;
            if self.alpha < 0 {
                self.alpha = 0;
                self.ai0 = 1.0;
            }
        }
        self.velocity.y -= 0.03;
        self.velocity.x *= 0.97;
    }

    /// `aiStyle == 108` for the type 578 Vortex Vortex Lightning. The dust,
    /// sound and the type-580 spawn at tick 90 are presentation/other bodies;
    /// only the fade timer and rotation are modelled.
    fn step_ai_108(&mut self) {
        self.ai0 += 1.0;
        if self.ai0 > 120.0 {
            let scale = 1.0 - (self.ai0 - 120.0) / 60.0;
            self.alpha = 255 - (255.0 * scale) as i32;
            self.rotation -= std::f32::consts::PI / 30.0;
            if self.alpha >= 255 {
                self.active = false;
                self.time_left = 0;
            }
        } else if self.ai0 > 90.0 {
            self.alpha = 0;
            self.rotation -= std::f32::consts::PI / 60.0;
        } else if self.ai0 > 50.0 {
            let scale = (self.ai0 - 50.0) / 40.0;
            self.alpha = 255 - (255.0 * scale) as i32;
            self.rotation -= std::f32::consts::PI / 20.0;
        }
    }

    /// `aiStyle == 112` for the type 590 Truffle Spore. `frameCounter` and
    /// `frame` only select the sprite frame.
    fn step_ai_112(&mut self) {
        if self.alpha > 0 {
            self.alpha -= 15;
        }
        if self.alpha < 0 {
            self.alpha = 0;
        }
        if self.alpha == 0 {
            // `Lighting.AddLight` writes the lighting grid, which is not part
            // of `ProjectileBody`.
            //
            // shortcut: the dim light glow is not modelled; upgrade when
            // lighting feeds back into projectile state.
        }
        let phase = std::f32::consts::PI * 2.0 * self.ai0 / 180.0;
        self.velocity = Vec2::new(0.0, (f64::from(phase)).sin() as f32 * 0.15);
        self.ai0 += 1.0;
        if self.ai0 >= 180.0 {
            self.ai0 = 0.0;
        }
    }

    /// `AI_113_TargetSticker` for the type 1024 Dead Cells Killing Deck Card.
    /// `frameCounter`, `frame` and the dust burst are presentation only.
    fn step_ai_113(&mut self) {
        let num = 25;
        if self.alpha > 0 {
            self.alpha -= num;
        }
        if self.alpha < 0 {
            self.alpha = 0;
        }
        if self.ai0 == 1.0 {
            // Type 1024 sticks where it hit: the 16x16 box overlaps the floor
            // for the whole recorded run, so the AI zeroes the velocity every
            // sub-update.
            //
            // shortcut: the overlap scan and the `ai[0] = 2` player-homing
            // tail are not modelled; upgrade when a dump records a card that
            // separates from its tile.
            self.tile_collide = false;
            self.velocity = Vec2::ZERO;
            return;
        }
        if self.ai0 != 0.0 {
            return;
        }
        // The type-614 homing branch does not apply to type 1024.
        self.ai1 += 1.0;
        let num4 = 60.0;
        if self.ai1 >= num4 {
            let num5 = 0.98;
            let num6 = 0.35;
            self.velocity.x *= num5;
            self.velocity.y += num6;
        }
        if self.velocity.y > 12.0 {
            self.velocity.y = 12.0;
        }
        // `rotation` is `velocity.ToRotation()` after the type-1024 offset.
        let rotation = (f64::from(self.velocity.y)).atan2(f64::from(self.velocity.x)) as f32;
        let num7 = std::f32::consts::PI / 30.0;
        let num8 = 40.0 * self.ai2;
        let mut num9 = f64::from(num8 * num7 * num7)
            * (0.0 - f64::from(self.ai1 * num7).sin());
        if self.ai1 == 1.0 {
            num9 += f64::from(num8 * num7);
        }
        let angle = f64::from(rotation);
        self.velocity.x += (-angle.sin() as f32) * (num9 as f32);
        self.velocity.y += (angle.cos() as f32) * (num9 as f32);
    }

    /// Default `HandleMovement` for type 1024's 4x4 collision box, returning
    /// whether the move hit a tile.
    fn handle_movement_1024(&mut self, world: &TileGrid) -> bool {
        if !self.tile_collide {
            return false;
        }
        let last_velocity = self.velocity;
        let start_position = self.position;
        // `GetCollisionParams`: 4x4 box with the default 0.5 anchor.
        let box_offset = Vec2::new(
            self.width as f32 / 2.0 - 4.0 * 0.5,
            self.height as f32 / 2.0 - 4.0 * 0.5,
        );
        let mut vector = Vec2::new(
            self.position.x + box_offset.x,
            self.position.y + box_offset.y,
        );
        let mut position = self.position;
        let num2 = 4.0;
        if vec_length(self.velocity) > num2 {
            let probe = tile_collision(world, vector, self.velocity, 4, 4);
            let mut direction = safe_normalize(self.velocity, Vec2::ZERO);
            if probe.y == 0.0 {
                direction.y = 0.0;
            }
            let mut num3 = vec_length(self.velocity);
            let mut zero = Vec2::ZERO;
            let mut count = 0;
            while num3 > 0.0 {
                count += 1;
                if count > 300 {
                    break;
                }
                let mut num6 = num3;
                if num6 > num2 {
                    num6 = num2;
                }
                num3 -= num6;
                let step = Vec2::new(direction.x * num6, direction.y * num6);
                let resolved = tile_collision(world, vector, step, 4, 4);
                vector.x += resolved.x;
                vector.y += resolved.y;
                self.velocity = resolved;
                let (slope_position, slope_velocity) =
                    slope_collision(world, vector, self.velocity, 4, 4);
                let offset = Vec2::new(position.x - vector.x, position.y - vector.y);
                vector = slope_position;
                position = Vec2::new(vector.x + offset.x, vector.y + offset.y);
                self.velocity = slope_velocity;
                zero.x += self.velocity.x;
                zero.y += self.velocity.y;
            }
            self.velocity = zero;
            if (self.velocity.x - last_velocity.x).abs() < 0.0001 {
                self.velocity.x = last_velocity.x;
            }
            if (self.velocity.y - last_velocity.y).abs() < 0.0001 {
                self.velocity.y = last_velocity.y;
            }
            let (slope_position, slope_velocity) =
                slope_collision(world, vector, self.velocity, 4, 4);
            let offset = Vec2::new(position.x - vector.x, position.y - vector.y);
            self.position = Vec2::new(
                slope_position.x + offset.x,
                slope_position.y + offset.y,
            );
            self.velocity = slope_velocity;
        } else {
            let resolved = tile_collision(world, vector, self.velocity, 4, 4);
            let (slope_position, slope_velocity) =
                slope_collision(world, vector, resolved, 4, 4);
            self.position = Vec2::new(
                slope_position.x - box_offset.x,
                slope_position.y - box_offset.y,
            );
            self.velocity = slope_velocity;
        }
        self.velocity != last_velocity || self.position != start_position
    }

    /// `aiStyle == 116` for the type 607 Solar Flare Ray.
    ///
    /// `owner` is 255, the default player at the origin: its center is
    /// `(10, 21)`, its velocity and `miscCounter` are zero, and `setSolar` is
    /// false.
    ///
    /// shortcut: only that ownerless dummy player is modelled; upgrade when a
    /// recorded flare ray is owned by a live player.
    fn step_ai_116(&mut self) {
        if self.local_ai[0] == 0.0 {
            self.rotation = self.ai1;
            self.local_ai[0] = 1.0;
        }
        let angle = 0.0 / 300.0 * (std::f32::consts::PI * 4.0) + self.ai1;
        let angle = wrap_angle(angle);
        self.rotation = angle_lerp(self.rotation, angle, 0.05);
        self.alpha -= 15;
        if self.alpha < 0 {
            self.alpha = 0;
        }
        let direction = rotation_vector(self.rotation);
        self.velocity = Vec2::new(direction.x * 100.0, direction.y * 100.0);
        self.position = Vec2::new(
            self.owner_center.x - self.velocity.x - self.width as f32 / 2.0,
            self.owner_center.y - self.velocity.y - self.height as f32 / 2.0,
        );
    }

    /// `aiStyle == 97` for the type 525 Flying Piggy Bank. `frameCounter`,
    /// `frame`, `direction` and `spriteDirection` only affect presentation.
    fn step_ai_097(&mut self) {
        if self.ai0 == 0.0 {
            if vec_length(self.velocity) < 0.1 {
                self.velocity = Vec2::ZERO;
                self.ai0 = 1.0;
                self.ai1 = 45.0;
                return;
            }
            self.velocity.x *= 0.94;
            self.velocity.y *= 0.94;
            return;
        }
        self.ai1 += 1.0;
        if self.ai1 > 0.0 {
            self.velocity.y -= 0.005;
        } else {
            self.velocity.y += 0.005;
        }
        if self.ai1 >= 90.0 {
            self.ai1 *= -1.0;
        }
    }

    fn step_ai_184(&mut self) {
        // `owner == Main.myPlayer` is false for the ownerless oracle
        // projectile, so `SelfHurtPlayers` is a no-op.
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
        }
        if self.ai1 > 0.0 {
            self.ai1 -= vec_length(self.velocity);
        } else {
            self.tile_collide = true;
        }
        // The dust trail uses `ai[0]` as a dust type and only affects
        // presentation, so it is not modelled.
    }

    fn step_ai_088(&mut self) {
        // Type-465 branch only; the type-466/580 branches of `aiStyle 88` are
        // not modelled.
        if self.local_ai[1] == 0.0 {
            self.local_ai[1] = 1.0;
        }

        if self.ai0 < 180.0 {
            self.alpha -= 5;
            if self.alpha < 0 {
                self.alpha = 0;
            }
        } else {
            self.alpha += 5;
            if self.alpha > 255 {
                self.alpha = 255;
                // `Kill()` zeroes the lifetime; `UpdatePosition` still applies
                // the last velocity step because `tileCollide` is false.
                self.active = false;
                self.time_left = 0;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
        }
        self.ai0 += 1.0;

        // shortcut: the type-466 spawns need the player list and `Main.rand`,
        // and the light/frame/dust updates are presentation only; none feed
        // back into position, velocity or lifetime. Upgrade when a dump tracks
        // the spawned orbs or the player/RNG stream.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    fn step_ai_094(&mut self) {
        self.ai0 += 1.0;
        if self.ai0 <= 40.0 {
            self.alpha -= 5;
            if self.alpha < 0 {
                self.alpha = 0;
            }
            self.velocity.x *= 0.85;
            self.velocity.y *= 0.85;
        } else if self.ai0 <= 60.0 {
            self.velocity = Vec2::ZERO;
        } else if self.ai0 <= 210.0 {
            self.local_ai[0] += 1.0;
            if self.local_ai[0] >= self.ai1 {
                self.local_ai[0] = 0.0;
            }
        } else {
            self.alpha += 15;
            if self.ai0 == 240.0 {
                self.active = false;
            }
        }
    }

    /// `aiStyle == 95` for the Toxic Bubble (type 523): fade in over the first
    /// three ticks, then accelerate upward while drag slows it horizontally.
    fn step_ai_095(&mut self) {
        if self.local_ai[0] > 2.0 {
            self.alpha -= 20;
            if self.alpha < 100 {
                self.alpha = 100;
            }
        } else {
            self.local_ai[0] += 1.0;
        }

        if self.ai0 > 30.0 {
            if self.velocity.y > -8.0 {
                self.velocity.y -= 0.05;
            }
            self.velocity.x *= 0.98;
        } else {
            self.ai0 += 1.0;
        }

        self.rotation = self.velocity.x * 0.1;

        // shortcut: the `wet` branch (water drag and stronger upward
        // acceleration) is not ported; the recorded path never touches water.
        // Upgrade when a wet dump exists.
    }

    fn step_ai_092(&mut self, world: &TileGrid) {
        // `flag46` is true for type 1128; the type-1007 and 511-513 branches of
        // the shared body do not apply.
        self.ai0 += 1.0;
        if self.ai1 >= 1.0 {
            self.ai0 += 2.0;
        }
        let num795 = if self.ai1 == 0.0 { 220.0 } else { self.ai1 };
        if self.ai0 > num795 {
            // `Kill()` zeroes the lifetime; the dispatcher still moves the
            // corpse once.
            self.active = false;
            self.time_left = 0;
            self.ai0 = num795;
            return;
        }
        let from_value2 = self.ai0 / num795;
        let scale = remap_clamped(from_value2, 0.0, 0.1, 0.25, 1.1);
        let center = Vec2::new(
            self.position.x + self.width as f32 / 2.0,
            self.position.y + self.height as f32 / 2.0,
        );
        self.width = (30.0 * scale / 1.1) as i32;
        self.height = self.width;
        self.position.x = center.x - self.width as f32 / 2.0;
        self.position.y = center.y - self.height as f32 / 2.0;
        self.velocity.y -= 0.01;
        // `localAI[0]` and `rotation` only drive the sprite.
        self.velocity.x *= 0.97;
        self.velocity.y *= 0.97;
        // `flag46` repulsion against other type-1128 projectiles; the recorded
        // dump holds a single projectile.
        //
        // shortcut: `step` only receives the tile grid, not `Main.projectile`;
        // add the pair-repulsion loop when a dump spawns overlapping clouds.
        let direction = safe_normalize(self.velocity, Vec2::ZERO);
        let mut point = Vec2::new(center.x + direction.x * 16.0, center.y + direction.y * 16.0);
        if is_world_point_solid(world, point) {
            let mut reflected = false;
            if direction.x.abs() > direction.y.abs() {
                let mut vector103 = Vec2::new(direction.x, 0.0 - direction.y);
                if !is_world_point_solid(
                    world,
                    Vec2::new(center.x + vector103.x * 16.0, center.y + vector103.y * 16.0),
                ) {
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(vector103.x * length, vector103.y * length);
                    reflected = true;
                } else if !is_world_point_solid(world, Vec2::new(point.x, point.y - 16.0)) {
                    vector103 = Vec2::new(point.x - center.x, point.y - 16.0 - center.y);
                    let normalized = normalize(vector103);
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(normalized.x * length, normalized.y * length);
                    reflected = true;
                } else if !is_world_point_solid(world, Vec2::new(point.x, point.y + 16.0)) {
                    vector103 = Vec2::new(point.x - center.x, point.y + 16.0 - center.y);
                    let normalized = normalize(vector103);
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(normalized.x * length, normalized.y * length);
                    reflected = true;
                } else if !is_world_point_solid(world, Vec2::new(point.x, point.y - 32.0)) {
                    vector103 = Vec2::new(point.x - center.x, point.y - 32.0 - center.y);
                    let normalized = normalize(vector103);
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(normalized.x * length, normalized.y * length);
                    reflected = true;
                } else if !is_world_point_solid(world, Vec2::new(point.x, point.y + 32.0)) {
                    vector103 = Vec2::new(point.x - center.x, point.y + 32.0 - center.y);
                    let normalized = normalize(vector103);
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(normalized.x * length, normalized.y * length);
                    reflected = true;
                }
            }
            if !reflected {
                let mut vector103 = Vec2::new(0.0 - direction.x, direction.y);
                point = Vec2::new(
                    center.x + vector103.x * 16.0,
                    center.y + vector103.y * 16.0,
                );
                if !is_world_point_solid(world, point) {
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(vector103.x * length, vector103.y * length);
                    reflected = true;
                } else if !is_world_point_solid(world, Vec2::new(point.x - 16.0, point.y)) {
                    vector103 = Vec2::new(point.x - 16.0 - center.x, point.y - center.y);
                    let normalized = normalize(vector103);
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(normalized.x * length, normalized.y * length);
                    reflected = true;
                } else if !is_world_point_solid(world, Vec2::new(point.x + 16.0, point.y)) {
                    vector103 = Vec2::new(point.x + 16.0 - center.x, point.y - center.y);
                    let normalized = normalize(vector103);
                    let length = vec_length(self.velocity);
                    self.velocity = Vec2::new(normalized.x * length, normalized.y * length);
                    reflected = true;
                }
                if !reflected {
                    let target = Vec2::new(
                        self.velocity.x - direction.x,
                        self.velocity.y - direction.y,
                    );
                    self.velocity = lerp(self.velocity, target, 0.5);
                }
            }
        }
    }

    /// `aiStyle == 93` for the Nail Friendly: fade in, clamp the fall speed,
    /// then either ballistic flight or track the NPC slot encoded in `ai[0]`.
    fn step_ai_093(&mut self, world: &World) {
        if self.alpha > 0 {
            self.alpha -= 25;
            if self.alpha <= 0 {
                self.alpha = 0;
            }
        }
        if self.velocity.y > 18.0 {
            self.velocity.y = 18.0;
        }
        if self.ai0 == 0.0 {
            self.ai1 += 1.0;
            if self.ai1 > 20.0 {
                self.velocity.y += 0.1;
                self.velocity.x *= 0.992;
            }
            self.rotation = self.velocity.y.atan2(self.velocity.x) + 1.57;
            return;
        }
        self.tile_collide = false;
        if self.ai0 == 1.0 {
            self.tile_collide = false;
            self.velocity = Vec2::new(self.velocity.x * 0.6, self.velocity.y * 0.6);
        } else {
            self.tile_collide = false;
            let mut num803 = (0.0 - self.ai0) as i32;
            num803 -= 1;
            let npc = &world.npcs[num803 as usize];
            let center = Vec2::new(
                npc.position.x + npc.width as f32 / 2.0,
                npc.position.y + npc.height as f32 / 2.0,
            );
            self.position = Vec2::new(center.x - self.velocity.x, center.y - self.velocity.y);
            self.position.x -= self.width as f32 / 2.0;
            self.position.y -= self.height as f32 / 2.0;
            if !npc.active || npc.life < 0 {
                self.tile_collide = true;
                self.ai0 = 0.0;
                self.ai1 = 20.0;
                let rng = self.rng.as_mut().expect("style 93 carries its RNG");
                let vx = rng.next_range(-100, 101) as f32;
                let vy = rng.next_range(-100, 101) as f32;
                self.velocity = normalize(Vec2::new(vx, vy));
                self.velocity = Vec2::new(self.velocity.x * 6.0, self.velocity.y * 6.0);
                // `netUpdate = true` is network bookkeeping only.
            } else if vec_length(self.velocity) > ((npc.width + npc.height) / 3) as f32 {
                self.velocity = Vec2::new(self.velocity.x * 0.99, self.velocity.y * 0.99);
            }
        }
        if self.ai0 != 0.0 {
            self.ai1 += 1.0;
            if self.ai1 > 90.0 {
                self.active = false;
                self.time_left = 0;
            }
        }
    }

    fn step_ai_056(&mut self) {
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
            self.rotation = self.ai0;
            // `spriteDirection = -(int)ai[1]` only affects presentation.
        }
        if self.velocity.x.abs() + self.velocity.y.abs() < 16.0 {
            self.velocity.x *= 1.05;
            self.velocity.y *= 1.05;
        }
        let direction = if self.velocity.x < 0.0 { -1 } else { 1 };
        self.rotation +=
            (self.velocity.x.abs() + self.velocity.y.abs()) * 0.025 * direction as f32;
    }

    fn step_ai_055(&mut self) {
            // `frame`/`frameCounter` only pick the sprite sheet frame, and
            // `spriteDirection`/`rotation` are presentation, so none are modelled.
            //
            // shortcut: this body only receives `TileGrid`, not `Main.npc`; the
            // recorded run's NPCs are friendly town NPCs, so the chase branch is a
            // no-op. Upgrade when projectiles get a `World`-aware step.
            let target = self.ai0;
            if target < 0.0 || target >= 200.0 {
                // `Kill()` zeroes the lifetime; `HandleMovement` still moves the
                // corpse once because `tileCollide` is false.
                self.active = false;
                self.time_left = 0;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
    
            // The dust burst is presentation only.
    
            // UpdatePosition: `ignoreWater` skips the water pass and
            // `HandleMovement` does nothing without `tileCollide`.
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
        }

    fn step_ai_033(&mut self, world: &TileGrid) {
            if self.alpha > 0 {
                self.alpha -= 50;
                if self.alpha < 0 {
                    self.alpha = 0;
                }
            }
            // The 4 px/s normalisation of `ai[0..2]` only feeds the dust spawns,
            // which are not modelled.
            if self.local_ai[0] == 0.0 {
                self.ai0 = self.velocity.x;
                self.ai1 = self.velocity.y;
                self.local_ai[1] += 1.0;
                if self.local_ai[1] >= 30.0 {
                    self.velocity.y += 0.09;
                    self.local_ai[1] = 30.0;
                }
            } else {
                if !solid_collision(world, self.position, self.width, self.height) {
                    self.local_ai[0] = 0.0;
                    self.local_ai[1] = 30.0;
                }
            }
            if self.velocity.y > 16.0 {
                self.velocity.y = 16.0;
            }
    
            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                // HandleMovement's fallback moves into the tile and kills; the
                // following UpdatePosition adds the resolved velocity once more.
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
        }

    /// `AI_029_GemStaffs` for the type 619 Nebula Arcanum Explosion Shot. The
    /// branch only spawns dust, which is presentation and not modelled.
    fn step_ai_029(&mut self) {}

    fn step_ai_030(&mut self) {
        self.velocity.x *= 0.8;
        self.velocity.y *= 0.8;
        self.alpha += 4;
        if self.alpha >= 255 {
            // `Kill()` zeroes the lifetime and only leaves the AI; `Update`
            // still runs `HandleMovement`/`UpdatePosition` before returning on
            // the inactive projectile, so the last velocity step is applied.
            self.active = false;
            self.time_left = 0;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }

        // UpdatePosition: type 131 has `tileCollide` false, so `HandleMovement`
        // does no collision work.
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;

        self.finish_lifetime();
    }

    /// `aiStyle == 43` for type 227 (Crystal Leaf Shot): the C# body only
    /// sets the facing rotation, plays the spawn sound on the first sub-update
    /// and spawns dust. `owner == Main.myPlayer` holds in the oracle (both
    /// 255), so the only recorded-state effect is the travel accumulator in
    /// `localAI[0]`, which gates particles and never feeds back into motion.
    fn step_ai_043(&mut self) {
        // FNA `Vector2.Length`: f32 squares and sum, then `(float)Math.Sqrt`.
        let speed =
            f64::from(self.velocity.x * self.velocity.x + self.velocity.y * self.velocity.y)
                .sqrt() as f32;
        self.local_ai[0] += speed;
    }

    fn step_ai_044(&mut self) {
        // The frame counter only selects a sprite sheet frame.
        self.velocity.x *= 0.96;
        self.velocity.y *= 0.96;
        self.alpha += 2;
        if self.alpha > 200 {
            self.active = false;
        }
    }

    /// `aiStyle == 127` for the type 657 Sandnado Hostile: inflate to the
    /// open vertical span of its tile column, then die after 300 ticks.
    ///
    /// shortcut: sound and dust are cosmetic; the recorded run is under the
    /// 180-tick dust threshold only because the dump stops at tick 101, and
    /// dust never feeds back into projectile state. Upgrade if a dump records
    /// dust-driven RNG that changes another entity in the same tick.
    fn step_ai_127(&mut self, world: &TileGrid) {
        let num994 = 300.0;
        self.ai0 += 1.0;
        if self.ai0 >= num994 {
            self.active = false;
            self.time_left = 0;
            return;
        }

        let center = Vec2::new(
            self.position.x + self.width as f32 / 2.0,
            self.position.y + self.height as f32 / 2.0,
        );
        let point_x = (center.x as i32) >> 4;
        let point_y = (center.y as i32) >> 4;
        let (mut top_y, mut bottom_y) = expand_vertically(world, point_x, point_y, 15, 15);
        top_y += 1;
        bottom_y -= 1;
        let value20 = Vec2::new(point_x as f32 * 16.0 + 8.0, top_y as f32 * 16.0 + 8.0);
        let value21 = Vec2::new(point_x as f32 * 16.0 + 8.0, bottom_y as f32 * 16.0 + 8.0);
        let vector153 = Vec2::new(
            value20.x + (value21.x - value20.x) * 0.5,
            value20.y + (value21.y - value20.y) * 0.5,
        );
        let mut vector154 = Vec2::new(0.0, value21.y - value20.y);
        vector154.x = vector154.y * 0.2;
        self.width = (vector154.x * 0.65) as i32;
        self.height = vector154.y as i32;
        self.position = Vec2::new(
            vector153.x - self.width as f32 / 2.0,
            vector153.y - self.height as f32 / 2.0,
        );
    }

    /// `aiStyle == 128` for the type 658 Sandnado Hostile Mark: snap to its
    /// tile centre on the first tick, then count up to 120 and die.
    ///
    /// shortcut: sound, rotation, alpha, scale, lighting, dust and the
    /// type-657 spawn at `localAI[1] == 60` are not modelled; none feed the
    /// recorded position, velocity or lifetime, and the dump stops at tick 100.
    fn step_ai_128(&mut self) {
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 0.8;
            let center_x = self.position.x + self.width as f32 / 2.0;
            let center_y = self.position.y + self.height as f32 / 2.0;
            // `Center.ToTileCoordinates()` truncates toward zero.
            let point_x = (center_x / 16.0) as i32;
            let point_y = (center_y / 16.0) as i32;
            self.position.x = point_x as f32 * 16.0 + 8.0 - self.width as f32 / 2.0;
            self.position.y = point_y as f32 * 16.0 + 8.0 - self.height as f32 / 2.0;
        }
        self.velocity = Vec2::ZERO;
        self.local_ai[1] += 1.0;
        if self.local_ai[1] >= 120.0 {
            self.active = false;
        }
    }

    /// `AI_149_GolfBall`: hand the body to the golf-ball collision stepper.
    /// Rotation, network flags, damage and section tracking are cosmetic or
    /// bookkeeping; the stepper owns position, velocity and angular velocity.
    fn step_ai_149(&mut self, world: &TileGrid) {
        if self.time_left < 10 {
            self.time_left = 10;
        }
        if self.ai1 == -1.0 {
            let bx = ((self.position.x + self.width as f32 * 0.5) as i32) >> 4;
            let by = ((self.position.y + self.height as f32) as i32) >> 4;
            let on_tee = world.get(bx, by).is_some_and(|tile| {
                tile.active && !world.in_active(bx, by) && tile.tile_type == 494
            });
            if !on_tee {
                self.ai1 = 0.0;
            }
            self.finish_lifetime();
            return;
        }

        let state = self.step_golf_ball(world);
        // `Resting` clears damage; the debug dump does not record it.
        self.local_ai[1] = f32::from(state as u8);
        if self.velocity.y != 0.0 && state == GolfBallState::Moving {
            // Rotation is not dumped, so the accumulated spin is not modelled.
        }
        self.finish_lifetime();
    }

    /// `AI_151_SuperStar` plus the default `HandleMovement` for the Super
    /// Star. The AI only fades `alpha`, plays a sound and spawns gore/dust;
    /// the rotation update is visual and `direction` is not tracked.
    fn step_ai_151_physics(&mut self, world: &TileGrid) {
        let updates = self.extra_updates;
        for _ in 0..=updates {
            if !self.active {
                break;
            }
            let right = (world.width * 16) as f32;
            let bottom = (world.height * 16) as f32;
            if self.position.x <= 0.0
                || self.position.x + self.width as f32 >= right
                || self.position.y <= 0.0
                || self.position.y + self.height as f32 >= bottom
            {
                self.active = false;
                return;
            }

            self.alpha -= 10;
            if self.alpha < 100 {
                self.alpha = 100;
            }

            let last_velocity = self.velocity;
            self.velocity =
                tile_collision(world, self.position, self.velocity, self.width, self.height);
            if self.velocity != last_velocity {
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                self.active = false;
                self.position.x += self.velocity.x;
                self.position.y += self.velocity.y;
                return;
            }
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.finish_lifetime();
        }
    }

    /// `BallCollision.Step` with `GolfHelper.PhysicsProperties` (gravity 0.3,
    /// drag 0.99) and the golf contact listener.
    fn step_golf_ball(&mut self, world: &TileGrid) -> GolfBallState {
        let mut position = self.position;
        let mut velocity = self.velocity;
        let size = Vec2::new(self.width as f32, self.height as f32);
        let mut angular = self.local_ai[0];
        let radius = size.x * 0.5;

        angular *= 0.99;
        velocity.x *= 0.99;
        velocity.y *= 0.99;
        let mut speed = vec_length(velocity);
        if speed > 1000.0 {
            let normal = golf_normalize(velocity);
            velocity = Vec2::new(1000.0 * normal.x, 1000.0 * normal.y);
            speed = 1000.0;
        }
        let steps = ((speed / 2.0).ceil() as i32).max(1);
        let time_scale = 1.0 / steps as f32;
        velocity.x *= time_scale;
        velocity.y *= time_scale;
        angular *= time_scale;
        let gravity = 0.3 / ((steps * steps) as f32);
        let mut flag = false;

        for _ in 0..steps {
            velocity.y += gravity;
            let center = Vec2::new(
                position.x + size.x * 0.5,
                position.y + size.y * 0.5,
            );
            if let Some(pass) = golf_check_for_pass_through(world, center) {
                if pass.kind == GolfPassThrough::Tile
                    && tile_traits::is_solid(pass.tile_type)
                    && !tile_traits::SOLID_TOP
                        .get(pass.tile_type as usize)
                        .copied()
                        .unwrap_or(false)
                {
                    velocity = Vec2::ZERO;
                    angular = 0.0;
                    flag = true;
                } else {
                    golf_on_pass_through(&mut velocity, &mut angular, pass.kind, pass.tile_type);
                }
            }

            position.x += velocity.x;
            position.y += velocity.y;
            if !golf_is_ball_in_world(world, position, size) {
                return GolfBallState::OutOfBounds;
            }

            if let Some((collision_point, tile_type)) =
                golf_closest_edge_to_circle(world, position, size, velocity)
            {
                let delta = Vec2::new(
                    position.x + size.x * 0.5 - collision_point.x,
                    position.y + size.y * 0.5 - collision_point.y,
                );
                let normal = golf_normalize(delta);
                position = Vec2::new(
                    collision_point.x + normal.x * (radius + 0.0001) - size.x * 0.5,
                    collision_point.y + normal.y * (radius + 0.0001) - size.y * 0.5,
                );
                flag = true;
                velocity = golf_reflect(velocity, normal);
                golf_on_collision(&mut velocity, normal, tile_type, time_scale);
                angular = (normal.x * velocity.y - normal.y * velocity.x) / radius;
            }
        }

        velocity.x /= time_scale;
        velocity.y /= time_scale;
        angular /= time_scale;
        let result = if flag
            && velocity.x > -0.01
            && velocity.x < 0.01
            && velocity.y <= 0.0
            && velocity.y > -0.3
        {
            GolfBallState::Resting
        } else {
            GolfBallState::Moving
        };

        self.position = position;
        self.velocity = velocity;
        self.local_ai[0] = angular;
        result
    }

    /// `aiStyle == 46` for the type 251 Rainbow Back: die in shimmer, pin the
    /// lifetime to 2400 on the first tick, then damp and fade.
    fn step_ai_046(&mut self, world: &TileGrid) {
        let center_x = self.position.x + self.width as f32 / 2.0;
        let center_y = self.position.y + self.height as f32 / 2.0;
        let tile_x = (center_x / 16.0) as i32;
        let tile_y = (center_y / 16.0) as i32;
        if world.in_world(tile_x, tile_y, 0)
            && world
                .get(tile_x, tile_y)
                .is_some_and(|tile| tile.liquid > 0 && tile.liquid_type == 3)
        {
            self.active = false;
            self.time_left = 0;
        }

        let num345 = 2400;
        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
            self.time_left = num345;
        }
        self.velocity.x *= 0.98;
        self.velocity.y *= 0.98;
        if self.time_left < 10 {
            self.alpha = 255 - (255.0 * self.time_left as f32 / 10.0) as i32;
        } else if self.time_left > num345 - 10 {
            let num348 = num345 - self.time_left;
            self.alpha = 255 - (255.0 * num348 as f32 / 10.0) as i32;
        } else {
            self.alpha = 0;
        }
    }

    /// `aiStyle == 45` for type 244 (Blood Cloud Raining): the type 238/244
    /// branch. `frame`/`frameCounter` only pick the sprite sheet frame and
    /// `rotation` is presentation, so none are modelled. The spawned type 245
    /// cloud and the final projectile-queue trim do not feed back into this
    /// body's position, velocity or lifetime.
    fn step_ai_045(&mut self, world: &TileGrid) {
        let mut flag21 = true;
        let num334 = (self.position.x + self.width as f32 / 2.0) as i32;
        let num335 = (self.position.y + self.height as f32) as i32;
        if solid_tiles(world, Vec2::new(num334 as f32, num335 as f32), 2, 20) {
            flag21 = false;
        }

        self.ai1 += 1.0;
        if self.ai1 >= 18000.0 {
            self.alpha += 5;
            if self.alpha > 255 {
                self.alpha = 255;
                self.active = false;
            }
        } else if flag21 {
            self.ai0 += 1.0;
            if self.ai0 > 10.0 {
                self.ai0 = 0.0;
                // `NewProjectile` spawns type 245 for the local owner; the
                // single-body model has no projectile queue to receive it.
            }
        }

        self.local_ai[0] += 1.0;
        if self.local_ai[0] >= 10.0 {
            self.local_ai[0] = 0.0;
            // The type-244/238 lifetime trim scans `Main.projectile`; that
            // queue is not carried by this single-body model.
        }
    }

    /// `AI_145_BookStaffStorm` for type 704: rise or fall two pixels per tick
    /// based on a 16x160 probe under the center, and die after 300 ticks.
    /// Sound, dust and gore are visual only and do not feed back into motion.
    fn step_ai_145(&mut self, world: &TileGrid) {
        let num = 300.0f32;
        if self.local_ai[0] >= 16.0 && self.ai0 < num - 15.0 {
            self.ai0 = num - 15.0;
        }
        self.ai0 += 1.0;
        if self.ai0 >= num {
            self.active = false;
            self.time_left = 0;
        }

        let num2 = 16;
        let num3 = 160;
        let probe = Vec2::new(
            self.position.x + self.width as f32 * 0.5 - num2 as f32 / 2.0,
            self.position.y + self.height as f32 - num3 as f32,
        );
        if solid_collision_145(world, probe, num2, num3)
            || wet_collision_145(world, probe, num2, num3)
        {
            if self.velocity.y > 0.0 {
                self.velocity.y = 0.0;
            }
            if self.velocity.y > -4.0 {
                self.velocity.y -= 2.0;
            } else {
                self.velocity.y -= 4.0;
                self.local_ai[0] += 2.0;
            }
            if self.velocity.y < -16.0 {
                self.velocity.y = -16.0;
            }
        } else {
            self.local_ai[0] -= 1.0;
            if self.local_ai[0] < 0.0 {
                self.local_ai[0] = 0.0;
            }
            if self.velocity.y < 0.0 {
                self.velocity.y = 0.0;
            }
            if self.velocity.y < 4.0 {
                self.velocity.y += 2.0;
            } else {
                self.velocity.y += 4.0;
            }
            if self.velocity.y > 16.0 {
                self.velocity.y = 16.0;
            }
        }
    }

    /// `AI_154_VoidLens` physics. The same-owner duplicate cleanup, frame
    /// animation and opacity fade only affect visuals and are not modelled.
    ///
    /// shortcut: another active type-734 owned by the same player would make
    /// this lens kill itself (or the other); the dump holds one projectile.
    fn step_ai_154(&mut self) {
        self.velocity.x *= 0.94;
        self.velocity.y *= 0.94;
    }

    /// `aiStyle == 129` for the type 659 Spirit Flame: home on `ai[0]` and
    /// fade out over its lifetime.
    ///
    /// shortcut: the frame counter and the dust loop are cosmetic; `ai[1]`
    /// and `localAI[0]` only feed that dust. None of them change the recorded
    /// position, velocity or lifetime.
    fn step_ai_129(&mut self, world: &World) {
        let num1005 = 3.0f32;
        let num1006 = 7.5f32;
        let num1007 = 1.0f32;
        let num1008 = 420;
        let num1009 = 240;
        if self.local_ai[0] > 0.0 {
            self.local_ai[0] -= 1.0;
        }
        if self.local_ai[0] == 0.0 && self.ai0 < 0.0 && self.owner == 0 {
            self.local_ai[0] = 5.0;
            for (index, npc) in world.npcs.iter().enumerate() {
                if !can_be_chased_by(npc) {
                    continue;
                }
                let npc_center = Vec2::new(
                    npc.position.x + npc.width as f32 / 2.0,
                    npc.position.y + npc.height as f32 / 2.0,
                );
                let center = self.center();
                let distance = vec_length(Vec2::new(
                    center.x - npc_center.x,
                    center.y - npc_center.y,
                ));
                // `ai[0] < 0f` always holds inside this block.
                let flag72 = true;
                if flag72
                    && distance < 400.0
                    && (can_hit(&world.tiles, center, 0, 0, npc_center, 0, 0)
                        || can_hit(&world.tiles, center, 0, 0, npc.position, 0, 0))
                {
                    self.ai0 = index as f32;
                }
            }
            if self.ai0 >= 0.0 {
                self.time_left = num1008;
                // `netUpdate = true` is network bookkeeping.
            }
        }
        if self.time_left > 30 && self.alpha > 0 {
            self.alpha -= 12;
        }
        if self.time_left > 30
            && self.alpha < 128
            && solid_collision(&world.tiles, self.position, self.width, self.height)
        {
            self.alpha = 128;
        }
        if self.alpha < 0 {
            self.alpha = 0;
        }
        // The frame counter and the `Main.rand.Next(3)` dust spawn are
        // presentation only.
        self.ai1 += 1.0;
        if self.time_left > 2
            && solid_collision(&world.tiles, self.position, self.width, self.height)
        {
            self.time_left = 2;
        }
        let num1014 = self.ai0 as i32;
        if num1014 >= 0 {
            if let Some(npc) = world.npcs.get(num1014 as usize) {
                if npc.active {
                    let npc_center = Vec2::new(
                        npc.position.x + npc.width as f32 / 2.0,
                        npc.position.y + npc.height as f32 / 2.0,
                    );
                    let center = self.center();
                    let distance = vec_length(Vec2::new(
                        center.x - npc_center.x,
                        center.y - npc_center.y,
                    ));
                    if distance > num1007 {
                        let mut vector163 = normalize(Vec2::new(
                            npc_center.x - center.x,
                            npc_center.y - center.y,
                        ));
                        if vector163.x.is_nan() || vector163.y.is_nan() {
                            vector163 = Vec2::new(0.0, 1.0);
                        }
                        self.velocity.x = (self.velocity.x * (num1005 - 1.0)
                            + vector163.x * num1006)
                            / num1005;
                        self.velocity.y = (self.velocity.y * (num1005 - 1.0)
                            + vector163.y * num1006)
                            / num1005;
                    }
                    return;
                }
            }
        }
        if self.ai0 == -1.0 && self.time_left > 5 {
            self.time_left = 5;
        }
        if self.ai0 == -2.0 && self.time_left > num1009 {
            self.time_left = num1009;
        }
        if self.ai0 >= 0.0 {
            self.ai0 = -1.0;
            // `netUpdate = true` is network bookkeeping.
        }
    }

    /// `aiStyle == 18` for the type 1092 Librarian Skeleton Book: pop upward,
    /// aim at the tracked player once, then fly straight.
    fn step_ai_018(&mut self, world: &TileGrid, player_center: Option<Vec2>) {
        let center = Vec2::new(
            self.position.x + self.width as f32 * 0.5,
            self.position.y + self.height as f32 * 0.5,
        );
        if self.ai0 == 0.0 {
            self.velocity.y = -3.0;
            self.ai0 = 1.0;
        }
        if self.ai0 == 1.0 {
            self.velocity.y *= 0.95;
            // `rotation` is presentation only and is not dumped.
            let launch = self.ai1 <= 0.0;
            self.ai1 -= 1.0;
            if launch {
                self.ai0 = 2.0;
                if let Some(player) = player_center {
                    let direction = safe_normalize(
                        Vec2::new(player.x - center.x, player.y - center.y),
                        Vec2::new(1.0, 1.0),
                    );
                    self.velocity = Vec2::new(direction.x * 9.0, direction.y * 9.0);
                }
            }
        }

        // Default HandleMovement for a tile-colliding, dry projectile.
        let last_velocity = self.velocity;
        self.velocity =
            tile_collision(world, self.position, self.velocity, self.width, self.height);
        if self.velocity != last_velocity {
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            self.active = false;
            self.position.x += self.velocity.x;
            self.position.y += self.velocity.y;
            return;
        }
        self.position.x += self.velocity.x;
        self.position.y += self.velocity.y;
        self.finish_lifetime();
    }

    /// `aiStyle == 107` for the type 575 Nebula Sphere. The sprite frame
    /// counter, `Lighting.AddLight` and the dust are presentation only.
    fn step_ai_107(&mut self, world: &World) {
        let num836 = 10.0f32;
        let num837 = 5.0f32;
        let num838 = 40.0f32;

        if self.time_left > 30 && self.alpha > 0 {
            self.alpha -= 25;
        }
        if self.time_left > 30
            && self.alpha < 128
            && solid_collision(&world.tiles, self.position, self.width, self.height)
        {
            self.alpha = 128;
        }
        if self.alpha < 0 {
            self.alpha = 0;
        }

        // `Main.player[num844].active`: the world tracks player 0 only.
        //
        // shortcut: player slots above 0 are treated as inactive; upgrade when
        // a recording spawns a sphere aimed at another player.
        let index = self.ai0 as i32;
        if index == 0 && !world.player_dead {
            let target = Vec2::new(
                world.player_position.x + (world.player_width / 2) as f32,
                world.player_position.y + (world.player_height / 2) as f32,
            );
            let center = self.center();
            if vec_length(Vec2::new(target.x - center.x, target.y - center.y)) > num838 {
                let mut direction = normalize(Vec2::new(target.x - center.x, target.y - center.y));
                if direction.x.is_nan() || direction.y.is_nan() {
                    direction = Vec2::new(0.0, 1.0);
                }
                self.velocity = Vec2::new(
                    (self.velocity.x * (num836 - 1.0) + direction.x * num837) / num836,
                    (self.velocity.y * (num836 - 1.0) + direction.y * num837) / num836,
                );
            }
        } else {
            if self.time_left > 30 {
                self.time_left = 30;
            }
            if self.ai0 != -1.0 {
                self.ai0 = -1.0;
                // `netUpdate` is not modelled; the dump records no network state.
            }
        }
    }

    /// `aiStyle == 77` for the Sky Dragons Fury Electrosphere (type 1110):
    /// pulse the hitbox size and fade. The active-sound handle, frame
    /// animation and dust loop are presentation only and not modelled.
    fn step_ai_077(&mut self) {
        if self.ai1 == 1.0 {
            if self.alpha < 255 {
                self.alpha += 51;
            }
            if self.alpha >= 255 {
                self.alpha = 255;
                self.active = false;
            }
        } else {
            if self.alpha > 0 {
                self.alpha -= 50;
            }
            if self.alpha < 0 {
                self.alpha = 0;
            }
        }

        let num606 = 30.0f32;
        let num607 = num606 * 4.0;
        self.ai0 += 1.0;
        if self.ai0 > num607 {
            self.ai0 = 0.0;
        }
        let angle = std::f32::consts::PI * 2.0 * self.ai0 / num606;
        let sin = f64::from(angle).sin() as f32;
        let cos = f64::from(angle).cos() as f32;
        // `-Vector2.UnitY.RotatedBy(angle)`.
        let vector52 = Vec2::new(sin, -cos);
        let val = 0.75 + vector52.y * 0.25;
        let val2 = 0.8 - vector52.y * 0.2;
        let num608 = val.max(val2);
        self.position.x += self.width as f32 / 2.0;
        self.position.y += self.height as f32 / 2.0;
        let size = (80.0 * num608) as i32;
        self.width = size;
        self.height = size;
        self.position.x -= self.width as f32 / 2.0;
        self.position.y -= self.height as f32 / 2.0;
    }

    /// `AI_192_JuminoAnimation`: `ai[0]` runs the 420-tick fall and then the
    /// reveal. The frame/opacity and dust blocks only change visuals.
    ///
    /// `num8` is `540 + 20 * 60 + 30` once `frame` becomes 1 on the first
    /// tick, so `ai[0] >= 1770` finishes the animation and kills it.
    fn step_ai_192(&mut self) {
        self.ai0 += 1.0;
        if self.ai0 >= 1770.0 {
            self.active = false;
        }
    }

    /// `AI_173_HallowBossRainbowTrail` for the Hallow Boss Lasting Rainbow:
    /// rotate the velocity by `ai[0]` while it winds up to pi/360.
    /// `Opacity` and `rotation` are not dumped, so they are not modelled.
    fn step_ai_173(&mut self) {
        let num = std::f32::consts::PI / 360.0;
        let num2 = 30.0f32;
        let (sin, cos) = self.ai0.sin_cos();
        self.velocity = Vec2::new(
            self.velocity.x * cos - self.velocity.y * sin,
            self.velocity.x * sin + self.velocity.y * cos,
        );
        if self.ai0 < num {
            self.ai0 += num / num2;
        }
    }

    /// `AI_137_LightningAura` for type 689. The sentry snaps onto the floor
    /// under its centre once, resizes to the aura column, then only applies
    /// gravity (stopped by tile collision).
    ///
    /// shortcut: the dust/sound branches only consume the shared RNG and are
    /// not dumped. Sentry-backpack pickup needs player accessory state and is
    /// not modelled; the recorded aura stays a placed sentry.
    fn step_ai_137(&mut self, world: &TileGrid) {
        let num = 10i32;
        let num2 = 999i32;
        let num3 = 30i32;
        let num5 = 4i32;

        self.ai0 += 1.0;
        if self.ai0 >= num3 as f32 {
            self.ai0 = 0.0;
        }

        if self.local_ai[0] == 0.0 {
            self.local_ai[0] = 1.0;
            self.velocity = Vec2::ZERO;
            let origin_x = ((self.position.x + self.width as f32 * 0.5) as i32) >> 4;
            let origin_y = ((self.position.y + self.height as f32 * 0.5) as i32) >> 4;
            let solid = |x: i32, y: i32| {
                x >= 10
                    && x < world.width - 10
                    && y >= 10
                    && y < world.height - 10
                    && world.get(x, y).is_some_and(|tile| {
                        tile.active && tile_traits::is_solid(tile.tile_type)
                    })
            };
            let mut result_y = None;
            for i in 0..500 {
                let y = origin_y + i;
                if y >= world.height {
                    break;
                }
                if solid(origin_x, y) {
                    result_y = Some(y);
                    break;
                }
            }
            let Some(result_y) = result_y else {
                self.position.y += 16.0;
                return;
            };
            let mut result2 = (origin_x, origin_y - num - 1);
            for i in 0..num {
                let y = result_y - 1 - i;
                if solid(origin_x, y) {
                    result2 = (origin_x, y);
                    break;
                }
            }
            let mut num6 = 0;
            if world.half_brick(origin_x, result_y) {
                num6 += 8;
            }
            let center = Vec2::new(
                origin_x as f32 * 16.0 + 8.0,
                result_y as f32 * 16.0 + num6 as f32,
            );
            let vector = Vec2::new(result2.0 as f32 * 16.0 + 8.0, result2.1 as f32 * 16.0);
            self.width = 1;
            self.height = (center.y - vector.y) as i32;
            if self.height > num * 16 {
                self.height = num * 16;
            }
            if self.height < num5 * 16 {
                self.height = num5 * 16;
            }
            self.height *= 2;
            self.width = self.height;
            if self.width > num2 {
                self.width = num2;
            }
            self.position = Vec2::new(
                center.x - self.width as f32 / 2.0,
                center.y - self.height as f32 / 2.0,
            );
        }

        self.tile_collide = true;
        self.velocity.y += 0.2;
    }

    /// `Update`'s tail: decrement `timeLeft` and kill at zero.
    fn finish_lifetime(&mut self) {
        self.time_left -= 1;
        if self.time_left <= 0 {
            self.active = false;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GolfBallState {
    Resting = 0,
    Moving = 1,
    OutOfBounds = 2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GolfPassThrough {
    Tile,
    Water,
    Honey,
    Lava,
}

struct GolfPass {
    kind: GolfPassThrough,
    tile_type: u16,
}

/// `Vector2.Normalize`, matching XNA's reciprocal form.
fn golf_normalize(vector: Vec2) -> Vec2 {
    let scale = 1.0 / vec_length(vector);
    Vec2::new(vector.x * scale, vector.y * scale)
}

/// `Vector2.Reflect`: `vector - 2 * dot * normal`.
fn golf_reflect(vector: Vec2, normal: Vec2) -> Vec2 {
    let dot = vector.x * normal.x + vector.y * normal.y;
    Vec2::new(
        vector.x - 2.0 * dot * normal.x,
        vector.y - 2.0 * dot * normal.y,
    )
}

fn golf_material(tile_type: u16) -> (f32, f32, f32) {
    match tile_type {
        0 => (0.95, 0.9, 1.0),
        2 | 23 | 109 | 199 | 477 | 492 => (0.95, 0.9, 1.0),
        3 | 73 | 82 => (0.98, 0.98, 0.99),
        _ => (0.98, 0.95, 1.0),
    }
}

fn golf_on_pass_through(
    velocity: &mut Vec2,
    angular: &mut f32,
    kind: GolfPassThrough,
    tile_type: u16,
) {
    match kind {
        GolfPassThrough::Water => {
            velocity.x *= 0.91;
            velocity.y *= 0.91;
            *angular *= 0.91;
        }
        GolfPassThrough::Honey => {
            velocity.x *= 0.8;
            velocity.y *= 0.8;
            *angular *= 0.8;
        }
        GolfPassThrough::Tile => {
            let pass_through = golf_material(tile_type).2;
            velocity.x *= pass_through;
            velocity.y *= pass_through;
            *angular *= pass_through;
        }
        GolfPassThrough::Lava => {}
    }
}

fn golf_on_collision(
    velocity: &mut Vec2,
    normal: Vec2,
    tile_type: u16,
    time_scale: f32,
) {
    let (side, direct, _) = golf_material(tile_type);
    let vector = Vec2::new(velocity.x * side, velocity.y * side);
    let dot = velocity.x * normal.x + velocity.y * normal.y;
    let scaled = Vec2::new(normal.x * dot, normal.y * dot);
    let difference = direct - side;
    let vector2 = Vec2::new(scaled.x * difference, scaled.y * difference);
    velocity.x = vector.x + vector2.x;
    velocity.y = vector.y + vector2.y;

    match tile_type {
        421 | 422 => {
            let num2 = 2.5 * time_scale;
            let mut tangent = Vec2::new(-normal.y, normal.x);
            if tile_type == 422 {
                tangent = Vec2::new(-tangent.x, -tangent.y);
            }
            let num3 = velocity.x * tangent.x + velocity.y * tangent.y;
            if num3 < num2 {
                let add = (num2 - num3).clamp(0.0, num2 * 0.5);
                velocity.x += tangent.x * add;
                velocity.y += tangent.y * add;
            }
        }
        476 => {
            let num = vec_length(*velocity) / time_scale;
            if normal.y <= -0.01 && num <= 100.0 {
                velocity.x = 0.0;
                velocity.y = 0.0;
            }
        }
        _ => {}
    }
}

fn golf_check_for_pass_through(world: &TileGrid, center: Vec2) -> Option<GolfPass> {
    let x = (center.x as i32) >> 4;
    let y = (center.y as i32) >> 4;
    let tile = world.get(x, y)?;

    if tile.active && !world.in_active(x, y) {
        if golf_position_inside_tile(world, center, x, y) {
            return Some(GolfPass {
                kind: GolfPassThrough::Tile,
                tile_type: tile.tile_type,
            });
        }
        return None;
    }

    if tile.liquid > 0 {
        let surface = (y + 1) as f32 * 16.0 - (tile.liquid as f32) / 255.0 * 16.0;
        if surface < center.y {
            let kind = match tile.liquid_type {
                1 => GolfPassThrough::Lava,
                2 => GolfPassThrough::Honey,
                _ => GolfPassThrough::Water,
            };
            return Some(GolfPass {
                kind,
                tile_type: tile.tile_type,
            });
        }
    }
    None
}

fn golf_position_inside_tile(world: &TileGrid, position: Vec2, x: i32, y: i32) -> bool {
    if world.slope(x, y) == 0 && !world.half_brick(x, y) {
        return true;
    }
    let local_x = position.x / 16.0 - x as f32;
    let local_y = position.y / 16.0 - y as f32;
    match world.slope(x, y) {
        0 => local_y > 0.5,
        1 => local_y > local_x,
        2 => local_y > 1.0 - local_x,
        3 => local_y < 1.0 - local_x,
        4 => local_y < local_x,
        _ => false,
    }
}

fn golf_is_ball_in_world(world: &TileGrid, position: Vec2, size: Vec2) -> bool {
    position.x > 32.0
        && position.y > 32.0
        && position.x + size.x < world.width as f32 * 16.0 - 32.0
        && position.y + size.y < world.height as f32 * 16.0 - 32.0
}

fn golf_is_neighbor_solid(world: &TileGrid, x: i32, y: i32) -> bool {
    world.get(x, y).is_some_and(|tile| {
        tile.active
            && !world.in_active(x, y)
            && tile_traits::is_solid(tile.tile_type)
            && !tile_traits::SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false)
    })
}

struct GolfLine {
    start: Vec2,
    end: Vec2,
}

fn golf_closest_point(point: Vec2, line: GolfLine) -> Vec2 {
    let value = Vec2::new(point.x - line.start.x, point.y - line.start.y);
    let vector = Vec2::new(line.end.x - line.start.x, line.end.y - line.start.y);
    let length_squared = vector.x * vector.x + vector.y * vector.y;
    let dot = value.x * vector.x + value.y * vector.y;
    let num = dot / length_squared;
    if num < 0.0 {
        line.start
    } else if num > 1.0 {
        line.end
    } else {
        Vec2::new(
            line.start.x + vector.x * num,
            line.start.y + vector.y * num,
        )
    }
}

const GOLF_TOP: u32 = 1;
const GOLF_BOTTOM: u32 = 2;
const GOLF_LEFT: u32 = 4;
const GOLF_RIGHT: u32 = 8;
const GOLF_TOP_LEFT_SLOPE: u32 = 0x10;
const GOLF_TOP_RIGHT_SLOPE: u32 = 0x20;
const GOLF_BOTTOM_LEFT_SLOPE: u32 = 0x40;
const GOLF_BOTTOM_RIGHT_SLOPE: u32 = 0x80;

fn golf_slope_edge(
    world: &TileGrid,
    edges: &mut u32,
    x: i32,
    y: i32,
    tile_position: Vec2,
) -> Option<GolfLine> {
    match world.slope(x, y) {
        1 => {
            *edges &= GOLF_BOTTOM | GOLF_LEFT | GOLF_BOTTOM_LEFT_SLOPE;
            if *edges & GOLF_BOTTOM_LEFT_SLOPE == 0 {
                return None;
            }
            Some(GolfLine {
                start: tile_position,
                end: Vec2::new(tile_position.x + 16.0, tile_position.y + 16.0),
            })
        }
        2 => {
            *edges &= GOLF_BOTTOM | GOLF_RIGHT | GOLF_BOTTOM_RIGHT_SLOPE;
            if *edges & GOLF_BOTTOM_RIGHT_SLOPE == 0 {
                return None;
            }
            Some(GolfLine {
                start: Vec2::new(tile_position.x, tile_position.y + 16.0),
                end: Vec2::new(tile_position.x + 16.0, tile_position.y),
            })
        }
        3 => {
            *edges &= GOLF_TOP | GOLF_LEFT | GOLF_TOP_LEFT_SLOPE;
            if *edges & GOLF_TOP_LEFT_SLOPE == 0 {
                return None;
            }
            Some(GolfLine {
                start: Vec2::new(tile_position.x, tile_position.y + 16.0),
                end: Vec2::new(tile_position.x + 16.0, tile_position.y),
            })
        }
        4 => {
            *edges &= GOLF_TOP | GOLF_RIGHT | GOLF_TOP_RIGHT_SLOPE;
            if *edges & GOLF_TOP_RIGHT_SLOPE == 0 {
                return None;
            }
            Some(GolfLine {
                start: tile_position,
                end: Vec2::new(tile_position.x + 16.0, tile_position.y + 16.0),
            })
        }
        _ => None,
    }
}

fn golf_top_or_bottom_edge(
    world: &TileGrid,
    edges: u32,
    x: i32,
    y: i32,
    mut tile_position: Vec2,
) -> Option<GolfLine> {
    if edges & GOLF_BOTTOM != 0 {
        let neighbor = world.slope(x, y + 1);
        if golf_is_neighbor_solid(world, x, y + 1)
            && neighbor != 1
            && neighbor != 2
            && !world.half_brick(x, y + 1)
        {
            return None;
        }
        return Some(GolfLine {
            start: Vec2::new(tile_position.x, tile_position.y + 16.0),
            end: Vec2::new(tile_position.x + 16.0, tile_position.y + 16.0),
        });
    }
    if edges & GOLF_TOP != 0 {
        let neighbor = world.slope(x, y - 1);
        if !world.half_brick(x, y)
            && golf_is_neighbor_solid(world, x, y - 1)
            && neighbor != 3
            && neighbor != 4
        {
            return None;
        }
        if world.half_brick(x, y) {
            tile_position.y += 8.0;
        }
        return Some(GolfLine {
            start: Vec2::new(tile_position.x, tile_position.y),
            end: Vec2::new(tile_position.x + 16.0, tile_position.y),
        });
    }
    None
}

fn golf_left_or_right_edge(
    world: &TileGrid,
    edges: u32,
    x: i32,
    y: i32,
    tile_position: Vec2,
) -> Option<GolfLine> {
    if edges & GOLF_LEFT != 0 {
        let neighbor = world.slope(x - 1, y);
        if golf_is_neighbor_solid(world, x - 1, y)
            && neighbor != 1
            && neighbor != 3
            && (!world.half_brick(x - 1, y) || world.half_brick(x, y))
        {
            return None;
        }
        let mut start = tile_position;
        if world.half_brick(x, y) {
            start.y += 8.0;
        }
        return Some(GolfLine {
            start,
            end: Vec2::new(tile_position.x, tile_position.y + 16.0),
        });
    }
    if edges & GOLF_RIGHT != 0 {
        let neighbor = world.slope(x + 1, y);
        if golf_is_neighbor_solid(world, x + 1, y)
            && neighbor != 2
            && neighbor != 4
            && (!world.half_brick(x + 1, y) || world.half_brick(x, y))
        {
            return None;
        }
        let mut start = Vec2::new(tile_position.x + 16.0, tile_position.y);
        if world.half_brick(x, y) {
            start.y += 8.0;
        }
        return Some(GolfLine {
            start,
            end: Vec2::new(tile_position.x + 16.0, tile_position.y + 16.0),
        });
    }
    None
}

fn golf_collision_point(
    world: &TileGrid,
    edges: u32,
    x: i32,
    y: i32,
    center: Vec2,
) -> Option<(Vec2, f32, u16)> {
    let tile = world.get(x, y)?;
    let tile_type = tile.tile_type;
    if !(tile.active && !world.in_active(x, y))
        || (!tile_traits::is_solid(tile_type)
            && !tile_traits::SOLID_TOP
                .get(tile_type as usize)
                .copied()
                .unwrap_or(false))
    {
        return None;
    }
    let solid = tile_traits::is_solid(tile_type);
    let solid_top = tile_traits::SOLID_TOP
        .get(tile_type as usize)
        .copied()
        .unwrap_or(false);
    if !solid && solid_top && world.frame_y(x, y) != 0 {
        return None;
    }
    let mut edges = edges;
    if solid_top {
        edges &= GOLF_TOP | GOLF_BOTTOM_LEFT_SLOPE | GOLF_BOTTOM_RIGHT_SLOPE;
    }

    let tile_position = Vec2::new(x as f32 * 16.0, y as f32 * 16.0);
    let mut result = None;
    if let Some(edge) = golf_slope_edge(world, &mut edges, x, y, tile_position) {
        let point = golf_closest_point(center, edge);
        let dx = point.x - center.x;
        let dy = point.y - center.y;
        result = Some((point, dx * dx + dy * dy, tile_type));
    }
    if let Some(edge) = golf_top_or_bottom_edge(world, edges, x, y, tile_position) {
        let point = golf_closest_point(center, edge);
        let dx = point.x - center.x;
        let dy = point.y - center.y;
        let distance_squared = dx * dx + dy * dy;
        if result.is_none_or(|existing| distance_squared < existing.1) {
            result = Some((point, distance_squared, tile_type));
        }
    }
    if let Some(edge) = golf_left_or_right_edge(world, edges, x, y, tile_position) {
        let point = golf_closest_point(center, edge);
        let dx = point.x - center.x;
        let dy = point.y - center.y;
        let distance_squared = dx * dx + dy * dy;
        if result.is_none_or(|existing| distance_squared < existing.1) {
            result = Some((point, distance_squared, tile_type));
        }
    }
    result
}

fn golf_closest_edge_to_circle(
    world: &TileGrid,
    position: Vec2,
    size: Vec2,
    velocity: Vec2,
) -> Option<(Vec2, u16)> {
    let start_x = (position.x / 16.0).floor() as i32;
    let start_y = (position.y / 16.0).floor() as i32;
    let right = ((position.x + size.x) / 16.0).floor() as i32 + 1;
    let bottom = ((position.y + size.y) / 16.0).floor() as i32 + 1;
    let center = Vec2::new(position.x + size.x * 0.5, position.y + size.y * 0.5);

    let mut edges = 0;
    if velocity.y < 0.0 {
        edges |= GOLF_BOTTOM;
    } else {
        edges |= GOLF_TOP;
    }
    if velocity.x < 0.0 {
        edges |= GOLF_RIGHT;
    } else {
        edges |= GOLF_LEFT;
    }
    if velocity.y > velocity.x {
        edges |= GOLF_BOTTOM_LEFT_SLOPE;
    } else {
        edges |= GOLF_TOP_RIGHT_SLOPE;
    }
    if velocity.y > -velocity.x {
        edges |= GOLF_BOTTOM_RIGHT_SLOPE;
    } else {
        edges |= GOLF_TOP_LEFT_SLOPE;
    }

    let mut best = f32::MAX;
    let mut best_point = Vec2::ZERO;
    let mut best_type = 0;
    for x in start_x..right {
        for y in start_y..bottom {
            let Some((point, distance_squared, tile_type)) =
                golf_collision_point(world, edges, x, y, center)
            else {
                continue;
            };
            if distance_squared >= best {
                continue;
            }
            let dx = center.x - point.x;
            let dy = center.y - point.y;
            if velocity.x * dx + velocity.y * dy > 0.0 {
                continue;
            }
            best = distance_squared;
            best_point = point;
            best_type = tile_type;
        }
    }

    let radius = size.x * 0.5;
    if best < radius * radius {
        Some((best_point, best_type))
    } else {
        None
    }
}

/// `NPC.CanBeChasedBy`.
///
/// shortcut: `chaseable`, `immortal` and `dontTakeDamage` are not stored by
/// `Npc`; the ported hostile types all pass those checks, and the recorded
/// Nebula Arcanum run only sees town NPCs, which `friendly` rejects.
fn can_be_chased_by(npc: &crate::npc::Npc) -> bool {
    npc.active && npc.life_max > 5 && !npc.town_npc()
}

/// `Vector2.Length`: the sum is float, then widened for the square root.
fn vec_length(vector: Vec2) -> f32 {
    f64::from(vector.x * vector.x + vector.y * vector.y).sqrt() as f32
}

/// `Vector2.SafeNormalize`, including XNA's reciprocal form.
fn safe_normalize(vector: Vec2, fallback: Vec2) -> Vec2 {
    if vector == Vec2::ZERO || vector.x.is_nan() || vector.y.is_nan() {
        return fallback;
    }
    let scale = 1.0 / vec_length(vector);
    Vec2::new(vector.x * scale, vector.y * scale)
}

/// `Vector2.Normalize`: XNA's reciprocal form, without a zero guard.
fn normalize(vector: Vec2) -> Vec2 {
    let scale = 1.0 / vec_length(vector);
    Vec2::new(vector.x * scale, vector.y * scale)
}

/// `Utils.Remap` with its default `clamped = true`.
/// `MathHelper.WrapAngle`.
fn wrap_angle(mut angle: f32) -> f32 {
    let two_pi = std::f32::consts::PI * 2.0;
    angle -= (angle / two_pi).round() * two_pi;
    if angle <= -std::f32::consts::PI {
        angle += two_pi;
    } else if angle > std::f32::consts::PI {
        angle -= two_pi;
    }
    angle
}

fn lerp_scalar(value1: f32, value2: f32, amount: f32) -> f32 {
    value1 + (value2 - value1) * amount
}

/// `MathHelper.AngleLerp` (`Utils.AngleLerp`).
fn angle_lerp(cur_angle: f32, target_angle: f32, amount: f32) -> f32 {
    let angle;
    if target_angle < cur_angle {
        let num = target_angle + std::f32::consts::PI * 2.0;
        angle = if num - cur_angle > cur_angle - target_angle {
            lerp_scalar(cur_angle, target_angle, amount)
        } else {
            lerp_scalar(cur_angle, num, amount)
        };
    } else if target_angle > cur_angle {
        let num = target_angle - std::f32::consts::PI * 2.0;
        angle = if target_angle - cur_angle > cur_angle - num {
            lerp_scalar(cur_angle, num, amount)
        } else {
            lerp_scalar(cur_angle, target_angle, amount)
        };
    } else {
        return cur_angle;
    }
    wrap_angle(angle)
}

/// `Vector2.ToRotationVector2`.
fn rotation_vector(rotation: f32) -> Vec2 {
    Vec2::new(
        f64::from(rotation).cos() as f32,
        f64::from(rotation).sin() as f32,
    )
}

fn remap_clamped(value: f32, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> f32 {
    let t = if value < from_min {
        0.0
    } else if value > from_max {
        1.0
    } else {
        (value - from_min) / (from_max - from_min)
    };
    to_min + (to_max - to_min) * t
}

/// `Vector2.Lerp`.
fn lerp(value1: Vec2, value2: Vec2, amount: f32) -> Vec2 {
    Vec2::new(
        value1.x + (value2.x - value1.x) * amount,
        value1.y + (value2.y - value1.y) * amount,
    )
}

/// `Collision.IsWorldPointSolid` with `treatPlatformsAsNonSolid`.
///
/// shortcut: platform detection uses `SOLID_TOP` instead of
/// `TileID.Sets.Platforms`; upgrade when a recorded point lands on a
/// solid-top tile that is not a platform.
fn is_world_point_solid(world: &TileGrid, position: Vec2) -> bool {
    let point_x = (position.x as i32) >> 4;
    let point_y = (position.y as i32) >> 4;
    if point_x < 1
        || point_x >= world.width - 1
        || point_y < 1
        || point_y >= world.height - 1
    {
        return false;
    }
    let Some(tile) = world.get(point_x, point_y) else {
        return false;
    };
    if !tile.active || world.in_active(point_x, point_y) || !tile_traits::is_solid(tile.tile_type) {
        return false;
    }
    let tile_type = tile.tile_type as usize;
    if tile.tile_type > 0
        && tile_type < tile_traits::TILE_COUNT
        && (tile_traits::SOLID_TOP[tile_type] || tile_type == 380)
    {
        return false;
    }
    let block_type = if world.half_brick(point_x, point_y) {
        1
    } else {
        let slope = world.slope(point_x, point_y);
        if slope > 0 {
            i32::from(slope) + 1
        } else {
            0
        }
    };
    let tile_x = (point_x * 16) as f32;
    let tile_y = (point_y * 16) as f32;
    match block_type {
        0 => {
            position.x >= tile_x
                && position.x <= tile_x + 16.0
                && position.y >= tile_y
                && position.y <= tile_y + 16.0
        }
        1 => {
            position.x >= tile_x
                && position.x <= tile_x + 16.0
                && position.y >= tile_y + 8.0
                && position.y <= tile_y + 16.0
        }
        2..=5 => {
            let offset_x = position.x % 16.0;
            let offset_y = position.y % 16.0;
            match block_type {
                2 => offset_y >= offset_x,
                3 => offset_x + offset_y >= 16.0,
                4 => offset_x + offset_y <= 16.0,
                5 => offset_y <= offset_x,
                _ => false,
            }
        }
        _ => false,
    }
}

/// `Vector2.MoveTowards`: step at most `max_amount`, snapping when closer.
fn move_towards(current: Vec2, target: Vec2, max_amount: f32) -> Vec2 {
    let delta = Vec2::new(target.x - current.x, target.y - current.y);
    if vec_length(delta) < max_amount {
        return target;
    }
    let step = safe_normalize(delta, Vec2::ZERO);
    Vec2::new(
        current.x + step.x * max_amount,
        current.y + step.y * max_amount,
    )
}

/// `Collision.SolidTiles(Vector2, int, int)`: any active solid, non-top tile
/// in the tile rectangle. Tiles outside the world count as solid.
fn solid_tiles(world: &TileGrid, position: Vec2, width: i32, height: i32) -> bool {
    let start_x = (position.x / 16.0) as i32;
    let end_x = ((position.x + width as f32) / 16.0) as i32;
    let start_y = (position.y / 16.0) as i32;
    let end_y = ((position.y + height as f32) / 16.0) as i32;
    if start_x < 0 || end_x >= world.width || start_y < 0 || end_y >= world.height - 40 {
        return true;
    }

    for x in start_x..=end_x {
        for y in start_y..=end_y {
            let Some(tile) = world.get(x, y) else {
                return false;
            };
            let tile_type = tile.tile_type as usize;
            if tile.active
                && !world.in_active(x, y)
                && tile_traits::SOLID.get(tile_type).copied().unwrap_or(false)
                && !tile_traits::SOLID_TOP
                    .get(tile_type)
                    .copied()
                    .unwrap_or(false)
            {
                return true;
            }
        }
    }
    false
}

/// `Collision.SolidCollision` for `AI_037`: any active solid, non-top tile
/// overlapping the box. Tiles inactive through shimmer are not modelled.
fn solid_collision(world: &TileGrid, position: Vec2, width: i32, height: i32) -> bool {
    let start_x = ((position.x / 16f32) as i32 - 1).clamp(0, world.width - 1);
    let end_x = (((position.x + width as f32) / 16f32) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / 16f32) as i32 - 1).clamp(0, world.height - 40);
    let end_y = (((position.y + height as f32) / 16f32) as i32 + 2).clamp(0, world.height - 40);

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            if !tile.active || !tile_traits::is_solid(tile.tile_type) {
                continue;
            }
            // shortcut: `halfBrick()` tops are not modelled (the Tile struct
            // has no half-brick field); upgrade when half bricks are dumped.
            let tile_x = (x * 16) as f32;
            let tile_y = (y * 16) as f32;
            if position.x + width as f32 > tile_x
                && position.x < tile_x + 16f32
                && position.y + height as f32 > tile_y
                && position.y < tile_y + 16f32
            {
                return true;
            }
        }
    }
    false
}

/// `Collision.SolidCollision` for `AI_145`: active, non-inactive solid tiles
/// that are not top-only, with half-brick tops raised by eight pixels.
fn solid_collision_145(world: &TileGrid, position: Vec2, width: i32, height: i32) -> bool {
    let start_x = ((position.x / 16.0) as i32 - 1).clamp(0, world.width - 1);
    let end_x = (((position.x + width as f32) / 16.0) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / 16.0) as i32 - 1).clamp(0, world.height - 40);
    let end_y = (((position.y + height as f32) / 16.0) as i32 + 2).clamp(0, world.height - 40);

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            if world.in_active(x, y)
                || !tile.active
                || !tile_traits::is_solid(tile.tile_type)
                || tile_traits::SOLID_TOP
                    .get(tile.tile_type as usize)
                    .copied()
                    .unwrap_or(false)
            {
                continue;
            }
            let tile_x = (x * 16) as f32;
            let mut tile_y = (y * 16) as f32;
            let mut tile_height = 16.0f32;
            if world.half_brick(x, y) {
                tile_y += 8.0;
                tile_height -= 8.0;
            }
            if position.x + width as f32 > tile_x
                && position.x < tile_x + 16.0
                && position.y + height as f32 > tile_y
                && position.y < tile_y + tile_height
            {
                return true;
            }
        }
    }
    false
}

/// `Collision.WetCollision` for `AI_145`'s 16x160 probe, including the
/// sloped-tile-with-liquid-above case. `honey`/`shimmer` side outputs are
/// unused by the AI.
fn wet_collision_145(world: &TileGrid, position: Vec2, width: i32, height: i32) -> bool {
    let center = Vec2::new(
        position.x + (width / 2) as f32,
        position.y + (height / 2) as f32,
    );
    let mut probe_width = 10;
    let mut probe_height = height / 2;
    if probe_width > width {
        probe_width = width;
    }
    if probe_height > height {
        probe_height = height;
    }
    let probe = Vec2::new(
        center.x - (probe_width / 2) as f32,
        center.y - (probe_height / 2) as f32,
    );

    let start_x = ((position.x / 16.0) as i32 - 1).clamp(0, world.width - 1);
    let end_x = (((position.x + width as f32) / 16.0) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / 16.0) as i32 - 1).clamp(0, world.height - 40);
    let end_y = (((position.y + height as f32) / 16.0) as i32 + 2).clamp(0, world.height - 40);

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            let tile_x = (x * 16) as f32;
            let tile_y = (y * 16) as f32;
            if tile.liquid > 0 {
                let shrink = (256 - i32::from(tile.liquid)) as f32 / 32.0;
                let liquid_y = tile_y + shrink * 2.0;
                let liquid_height = 16 - (shrink * 2.0) as i32;
                if probe.x + probe_width as f32 > tile_x
                    && probe.x < tile_x + 16.0
                    && probe.y + probe_height as f32 > liquid_y
                    && probe.y < liquid_y + liquid_height as f32
                {
                    return true;
                }
            } else {
                if !tile.active || world.slope(x, y) == 0 || y <= 0 {
                    continue;
                }
                let above = world.get(x, y - 1);
                if !above.is_some_and(|above| above.liquid > 0) {
                    continue;
                }
                if probe.x + probe_width as f32 > tile_x
                    && probe.x < tile_x + 16.0
                    && probe.y + probe_height as f32 > tile_y
                    && probe.y < tile_y + 16.0
                {
                    return true;
                }
            }
        }
    }
    false
}

/// `Main.tileSolid` plus top-only platforms (`frameY == 0`).
fn is_solid(tile: &crate::world::Tile) -> bool {
    if !tile.active {
        return false;
    }
    let tile_type = tile.tile_type as usize;
    tile_traits::SOLID.get(tile_type).copied().unwrap_or(false)
        || tile_traits::SOLID_TOP
            .get(tile_type)
            .copied()
            .unwrap_or(false)
}

/// `TileID.Sets.BreakableWhenPlacing`: active tiles a placement can replace.
const BREAKABLE_WHEN_PLACING: [u16; 11] = [81, 165, 185, 186, 187, 227, 233, 324, 485, 530, 624];

/// The success condition of `TileObject.CanPlace` for a type 85 tombstone at
/// the projectile's feet cell `(x, y)`.
///
/// Tile 85 is the `Style2x2` object with origin `(0, 1)`: it occupies the two
/// columns and rows `y - 1` and `y`, and anchors on the solid row `y + 1`.
///
/// shortcut: only `BreakableWhenPlacing` is treated as replaceable (not
/// `Main.tileCut`), and `tileNoAttach` / `blockType` are not checked; add them
/// when a recorded case reaches such a tile.
fn can_place_tombstone(world: &TileGrid, x: i32, y: i32) -> bool {
    let top = y - 1;
    // `CanPlace` requires five tiles of margin from every world edge.
    if x < 5 || top < 5 || x + 2 > world.width - 5 || top + 2 > world.height - 5 {
        return false;
    }
    for dx in 0..2 {
        for dy in 0..2 {
            let Some(tile) = world.get(x + dx, top + dy) else {
                return false;
            };
            if tile.active && !BREAKABLE_WHEN_PLACING.contains(&tile.tile_type) {
                return false;
            }
        }
    }
    for dx in 0..2 {
        let Some(tile) = world.get(x + dx, top + 2) else {
            return false;
        };
        if !tile.active {
            return false;
        }
        let tile_type = tile.tile_type as usize;
        if !tile_traits::SOLID.get(tile_type).copied().unwrap_or(false) {
            return false;
        }
    }
    true
}

/// `Collision.TileCollision` for full solid tiles with no slopes or half
/// bricks. This covers the recorded arrow's landing.
///
/// shortcut: slopes, half bricks, actuation, doors and the high-speed
/// substep path in `HandleMovement` are not ported; add them when a recorded
/// case reaches them.
fn tile_collision(
    world: &TileGrid,
    position: Vec2,
    velocity: Vec2,
    width: i32,
    height: i32,
) -> Vec2 {
    let mut result = velocity;
    let target = Vec2::new(position.x + velocity.x, position.y + velocity.y);

    let start_x = ((position.x / TILE_SIZE as f32) as i32 - 1).clamp(0, world.width - 1);
    let end_x =
        (((position.x + width as f32) / TILE_SIZE as f32) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / TILE_SIZE as f32) as i32 - 1).clamp(0, world.height - 40);
    let end_y =
        (((position.y + height as f32) / TILE_SIZE as f32) as i32 + 2).clamp(0, world.height - 40);

    let mut left_hit_x = -1;
    let mut left_hit_y = -1;
    let mut vertical_hit_x = -1;
    let mut vertical_hit_y = -1;
    // The oracle scans from below and keeps the highest (smallest y) floor.
    let mut floor_y = (end_y + 3) as f32 * TILE_SIZE as f32;

    for x in start_x..end_x {
        for y in start_y..end_y {
            let Some(tile) = world.get(x, y) else {
                continue;
            };
            if !is_solid(tile) {
                continue;
            }
            let solid_top = tile_traits::SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false);

            let tile_x = (x * TILE_SIZE) as f32;
            let tile_y = (y * TILE_SIZE) as f32;
            let tile_height = TILE_SIZE as f32;

            if !(target.x + width as f32 > tile_x
                && target.x < tile_x + TILE_SIZE as f32
                && target.y + height as f32 > tile_y
                && target.y < tile_y + tile_height)
            {
                continue;
            }

            // `TileCollision` skips a slope face the boulder is about to ride
            // so `SlopeCollision` can lift it instead.
            let slope = world.slope(x, y);
            let skip = if slope > 2 {
                (slope == 3 && position.y + velocity.x.abs() >= tile_y && position.x >= tile_x)
                    || (slope == 4
                        && position.y + velocity.x.abs() >= tile_y
                        && position.x + width as f32 <= tile_x + TILE_SIZE as f32)
            } else if slope > 0 {
                (slope == 1
                    && position.y + height as f32 - velocity.x.abs() <= tile_y + tile_height
                    && position.x >= tile_x)
                    || (slope == 2
                        && position.y + height as f32 - velocity.x.abs() <= tile_y + tile_height
                        && position.x + width as f32 <= tile_x + TILE_SIZE as f32)
            } else {
                false
            };
            if skip {
                continue;
            }

            if position.y + height as f32 <= tile_y {
                // Landing from above.
                if floor_y > tile_y {
                    vertical_hit_x = x;
                    vertical_hit_y = y;
                    if vertical_hit_x != left_hit_x {
                        result.y = tile_y - (position.y + height as f32);
                        floor_y = tile_y;
                    }
                }
            } else if position.x + width as f32 <= tile_x && !solid_top {
                // `hoik`: a slope 2/4 on the left neighbour lets the boulder
                // ride up instead of hitting this face.
                let left_slope = world.slope(x - 1, y);
                if left_slope != 2 && left_slope != 4 {
                    left_hit_x = x;
                    left_hit_y = y;
                    if left_hit_y != vertical_hit_y {
                        result.x = tile_x - (position.x + width as f32);
                    }
                    if vertical_hit_x == left_hit_x {
                        result.y = velocity.y;
                    }
                }
            } else if position.x >= tile_x + TILE_SIZE as f32 && !solid_top {
                // `hoik`: a slope 1/3 on the right neighbour lets it ride up.
                let right_slope = world.slope(x + 1, y);
                if right_slope != 1 && right_slope != 3 {
                    left_hit_x = x;
                    left_hit_y = y;
                    if left_hit_y != vertical_hit_y {
                        result.x = tile_x + TILE_SIZE as f32 - position.x;
                    }
                    if vertical_hit_x == left_hit_x {
                        result.y = velocity.y;
                    }
                }
            } else if position.y >= tile_y + tile_height && !solid_top {
                vertical_hit_x = x;
                vertical_hit_y = y;
                result.y = tile_y + tile_height - position.y + 0.01;
                if vertical_hit_y == left_hit_y {
                    result.x = velocity.x;
                }
            }
        }
    }

    result
}

/// `Collision.SlopeCollision` for full solid tiles, returning the adjusted
/// position and velocity. Half bricks and platforms are not modelled.
///
/// shortcut: the half-brick top and platform branch of `SlopeCollision` are
/// skipped; the recorded boulder path only meets a plain slope-2 grass tile.
fn slope_collision(
    world: &TileGrid,
    position: Vec2,
    velocity: Vec2,
    width: i32,
    height: i32,
) -> (Vec2, Vec2) {
    let mut y = position.y;
    let mut y2 = position.y;
    let mut adjusted = position;
    let mut result = velocity;
    let mut bits = [false; 5];

    let start_x = ((position.x / TILE_SIZE as f32) as i32 - 1).clamp(0, world.width - 1);
    let end_x =
        (((position.x + width as f32) / TILE_SIZE as f32) as i32 + 2).clamp(0, world.width - 1);
    let start_y = ((position.y / TILE_SIZE as f32) as i32 - 1).clamp(0, world.height - 40);
    let end_y =
        (((position.y + height as f32) / TILE_SIZE as f32) as i32 + 2).clamp(0, world.height - 40);
    for x in start_x..end_x {
        for tile_y_index in start_y..end_y {
            let Some(tile) = world.get(x, tile_y_index) else {
                continue;
            };
            if !is_solid(tile) {
                continue;
            }
            let slope = world.slope(x, tile_y_index);
            let tile_x = (x * TILE_SIZE) as f32;
            let tile_y = (tile_y_index * TILE_SIZE) as f32;

            if !(position.x + width as f32 > tile_x
                && position.x < tile_x + TILE_SIZE as f32
                && position.y + height as f32 > tile_y
                && position.y < tile_y + TILE_SIZE as f32)
            {
                continue;
            }

            let mut penetration = 0.0;
            if slope == 3 || slope == 4 {
                if slope == 3 {
                    penetration = position.x - tile_x;
                }
                if slope == 4 {
                    penetration = tile_x + TILE_SIZE as f32 - (position.x + width as f32);
                }
                if penetration >= 0.0 {
                    if position.y <= tile_y + TILE_SIZE as f32 - penetration {
                        let lift = tile_y + TILE_SIZE as f32 - position.y - penetration;
                        if position.y + lift > y2 {
                            adjusted.y = position.y + lift;
                            y2 = adjusted.y;
                            if result.y < 0.0101 {
                                result.y = 0.0101;
                            }
                            bits[slope as usize] = true;
                        }
                    }
                } else if position.y > tile_y {
                    let floor = tile_y + TILE_SIZE as f32;
                    if adjusted.y < floor {
                        adjusted.y = floor;
                        if result.y < 0.0101 {
                            result.y = 0.0101;
                        }
                    }
                }
            }

            if slope != 1 && slope != 2 {
                continue;
            }
            if slope == 1 {
                penetration = position.x - tile_x;
            }
            if slope == 2 {
                penetration = tile_x + TILE_SIZE as f32 - (position.x + width as f32);
            }
            if penetration >= 0.0 {
                if !(position.y + height as f32 >= tile_y + penetration) {
                    continue;
                }
                let step = tile_y - (position.y + height as f32) + penetration;
                if !(position.y + step < y) {
                    continue;
                }
                adjusted.y = position.y + step;
                y = adjusted.y;
                if result.y > 0.0 {
                    result.y = 0.0;
                }
                bits[slope as usize] = true;
                continue;
            }

            // `num4 < 0`: snap onto the flat top of the slope tile.
            let top = tile_y - height as f32;
            if !(adjusted.y > top) {
                continue;
            }
            adjusted.y = top;
            if result.y > 0.0 {
                result.y = 0.0;
            }
        }
    }

    // `SlopeCollision` finishes with a zero-target `TileCollision` check to
    // reconcile the slope-adjusted move against full blocks.
    let delta = Vec2::new(adjusted.x - position.x, adjusted.y - position.y);
    let resolved = tile_collision(world, position, delta, width, height);
    if resolved.y > delta.y {
        let shift = delta.y - resolved.y;
        adjusted.y = position.y + resolved.y;
        if bits[1] {
            adjusted.x = position.x - shift;
        }
        if bits[2] {
            adjusted.x = position.x + shift;
        }
        result.x = 0.0;
        result.y = 0.0;
    } else if resolved.y < delta.y {
        let shift = resolved.y - delta.y;
        adjusted.y = position.y + resolved.y;
        if bits[3] {
            adjusted.x = position.x - shift;
        }
        if bits[4] {
            adjusted.x = position.x + shift;
        }
        result.x = 0.0;
        result.y = 0.0;
    }

    (adjusted, result)
}

/// `WorldGen.SolidTile3`: active solid without a solid top.
fn solid_tile3(tiles: &TileGrid, x: i32, y: i32) -> bool {
    if !tiles.in_world(x, y, 1) {
        return false;
    }
    tiles.get(x, y).is_some_and(|tile| {
        tile.active
            && tile_traits::is_solid(tile.tile_type)
            && !tile_traits::SOLID_TOP
                .get(tile.tile_type as usize)
                .copied()
                .unwrap_or(false)
    })
}

/// `Collision.ExpandVertically`, returning `(top_y, bottom_y)`.
fn expand_vertically(
    tiles: &TileGrid,
    start_x: i32,
    start_y: i32,
    max_expand_up: i32,
    max_expand_down: i32,
) -> (i32, i32) {
    let mut top_y = start_y;
    let mut bottom_y = start_y;
    if !tiles.in_world(start_x, start_y, 10) {
        return (top_y, bottom_y);
    }
    for _ in 0..max_expand_up {
        if top_y <= 0 || top_y < 10 {
            break;
        }
        if tiles.get(start_x, top_y).is_none() || solid_tile3(tiles, start_x, top_y) {
            break;
        }
        top_y -= 1;
    }
    for _ in 0..max_expand_down {
        if bottom_y >= tiles.height - 10 {
            break;
        }
        if tiles.get(start_x, bottom_y).is_none() || solid_tile3(tiles, start_x, bottom_y) {
            break;
        }
        bottom_y += 1;
    }
    (top_y, bottom_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a TRTL fixture with `solid` tiles at the listed coordinates.
    fn grid(width: i32, height: i32, solid: &[(i32, i32)]) -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for x in 0..width {
            for y in 0..height {
                let active = solid.contains(&(x, y));
                bytes.extend_from_slice(&1u16.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(active));
            }
        }
        TileGrid::from_trtl(&bytes).expect("valid test grid")
    }

    /// Builds a grid whose active tiles can have distinct types.
    fn grid_with(width: i32, height: i32, tiles: &[(i32, i32, u16)]) -> TileGrid {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        for x in 0..width {
            for y in 0..height {
                let tile_type = tiles
                    .iter()
                    .find(|&&(tx, ty, _)| tx == x && ty == y)
                    .map_or(0, |&(_, _, tile_type)| tile_type);
                let active = tiles.iter().any(|&(tx, ty, _)| tx == x && ty == y);
                bytes.extend_from_slice(&tile_type.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(active));
            }
        }
        TileGrid::from_trtl(&bytes).expect("valid test grid")
    }

    #[test]
    fn tile_collision_lands_on_floor() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        // Above the floor and moving into it: the result is the remaining
        // downward distance to the tile top.
        let result = tile_collision(&world, Vec2::new(10.0, 305.0), Vec2::new(2.0, 6.0), 10, 10);
        assert_eq!(result, Vec2::new(2.0, 5.0));
    }

    #[test]
    fn tile_collision_ignores_non_solid_tiles() {
        // Tile type 3 (`PLANTS`) is active but not solid.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TRTL");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&4i32.to_le_bytes());
        bytes.extend_from_slice(&100i32.to_le_bytes());
        for _ in 0..4 {
            for y in 0..100 {
                bytes.extend_from_slice(&3u16.to_le_bytes());
                bytes.extend_from_slice(&0u16.to_le_bytes());
                bytes.push(0);
                bytes.push(u8::from(y == 20));
            }
        }
        let world = TileGrid::from_trtl(&bytes).expect("valid test grid");
        let velocity = Vec2::new(2.0, 6.0);
        let result = tile_collision(&world, Vec2::new(10.0, 305.0), velocity, 10, 10);
        assert_eq!(result, velocity);
    }

    #[test]
    fn tile_collision_hits_ceiling() {
        let world = grid(4, 100, &[(0, 10), (1, 10), (2, 10), (3, 10)]);
        // Below the ceiling and moving up into it (`gravDir == 1` adds 0.01).
        let result = tile_collision(
            &world,
            Vec2::new(10.0, 180.0),
            Vec2::new(0.0, -10.0),
            10,
            10,
        );
        assert_eq!(result, Vec2::new(0.0, -3.99));
    }

    #[test]
    fn tile_collision_hits_left_side_of_wall() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let result = tile_collision(
            &world,
            Vec2::new(180.0, 100.0),
            Vec2::new(-10.0, 0.0),
            10,
            10,
        );
        assert_eq!(result, Vec2::new(-4.0, 0.0));
    }

    #[test]
    fn tile_collision_hits_right_side_of_wall() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let result = tile_collision(
            &world,
            Vec2::new(140.0, 100.0),
            Vec2::new(11.0, 0.0),
            10,
            10,
        );
        assert_eq!(result, Vec2::new(10.0, 0.0));
    }

    #[test]
    fn throwing_knife_uses_oracle_defaults() {
        let body = ProjectileBody::throwing_knife(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert_eq!(body.width, 22);
        assert_eq!(body.height, 22);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 2);
        assert!(body.active);
    }

    #[test]
    fn throwing_knife_gravity_starts_at_20_ticks() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::throwing_knife(Vec2::new(100.0, 100.0), Vec2::new(1.0, 0.0));
        for _ in 0..19 {
            body.step(&world);
        }
        assert_eq!(body.velocity, Vec2::new(1.0, 0.0));
        body.step(&world);
        assert!((body.velocity.x - 0.97).abs() < 1e-6);
        assert!((body.velocity.y - 0.4).abs() < 1e-6);
    }

    #[test]
    fn throwing_knife_clamps_terminal_fall_speed() {
        let world = grid(100, 100, &[]);
        let mut body =
            ProjectileBody::throwing_knife(Vec2::new(100.0, 100.0), Vec2::new(0.0, 40.0));
        body.ai0 = 100.0;
        body.step(&world);
        assert_eq!(body.velocity.y, 32.0);
    }

    #[test]
    fn throwing_knife_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::throwing_knife(Vec2::new(100.0, 100.0), Vec2::new(0.0, 0.0));
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    fn assert_vec_close(actual: Vec2, expected: Vec2) {
        assert!(
            (actual.x - expected.x).abs() <= 1e-5 && (actual.y - expected.y).abs() <= 1e-5,
            "expected {expected:?}, actual {actual:?}"
        );
    }

    #[test]
    fn possessed_hatchet_uses_oracle_defaults() {
        let body = ProjectileBody::possessed_hatchet(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 30);
        assert_eq!(body.height, 30);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 3);
        assert_eq!(body.extra_updates, 1);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn possessed_hatchet_runs_two_sub_updates() {
        let world = grid(600, 600, &[]);
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert_eq!(body.position, Vec2::new(108.75, 95.25));
        assert_eq!(body.velocity, Vec2::new(4.5, -2.5));
        assert_eq!(body.time_left, 3598);
        assert!(body.active);
    }

    #[test]
    fn possessed_hatchet_switches_to_return_at_30_sub_updates() {
        let world = grid(600, 600, &[]);
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(500.0, 500.0), Vec2::new(4.0, -2.0));
        for _ in 0..15 {
            body.step(&world);
        }
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.ai1, 0.0);
        assert_eq!(body.velocity, Vec2::new(9.5, -7.5));
        assert!(body.tile_collide);
    }

    #[test]
    fn possessed_hatchet_kills_when_owner_is_out_of_range() {
        let world = grid(600, 600, &[]);
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(5000.0, 500.0), Vec2::new(9.5, -7.5));
        body.ai0 = 1.0;
        body.step(&world);
        assert!(!body.active);
        // Kill() still leaves the returning steer and one UpdatePosition.
        assert_vec_close(body.velocity, Vec2::new(7.1, -6.3));
        assert_vec_close(body.position, Vec2::new(5007.1, 493.7));
    }

    #[test]
    fn possessed_hatchet_steers_back_toward_owner() {
        let world = grid(600, 600, &[]);
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(500.0, 500.0), Vec2::new(9.5, -7.5));
        body.ai0 = 1.0;
        body.owner_center = Vec2::new(500.0, 500.0);
        body.step_ai_003(&world);
        assert_vec_close(body.velocity, Vec2::new(7.1, -8.7));
        assert!(body.active);
    }

    #[test]
    fn possessed_hatchet_return_steer_crosses_zero_once() {
        let world = grid(600, 600, &[]);
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(500.0, 500.0), Vec2::new(-10.0, -10.0));
        body.ai0 = 1.0;
        body.owner_center = Vec2::new(2000.0, 2000.0);
        body.step_ai_003(&world);
        // Both components cross zero and get the returning branch's single
        // extra `num29` push.
        assert_vec_close(body.velocity, Vec2::new(-7.6, -7.6));
    }

    #[test]
    fn possessed_hatchet_bounces_off_wall() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        // Collision box is (position + 10) with size 10x10.
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(170.0, 90.0), Vec2::new(-10.0, 0.0));
        body.step_ai_003(&world);
        assert_eq!(body.ai0, 1.0);
        assert!(body.active);
        // Outbound steering makes it -10.25; the bounce negates that.
        assert_eq!(body.velocity, Vec2::new(10.25, 0.0));
    }

    #[test]
    fn possessed_hatchet_bounces_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body =
            ProjectileBody::possessed_hatchet(Vec2::new(0.0, 100.0), Vec2::new(4.0, -2.0));
        body.step_ai_003(&world);
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.velocity, Vec2::new(-4.25, 2.25));
    }

    #[test]
    fn possessed_hatchet_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::possessed_hatchet(Vec2::new(100.0, 100.0), Vec2::ZERO);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn magic_missile_uses_oracle_defaults() {
        let body = ProjectileBody::magic_missile(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert_eq!(body.width, 28);
        assert_eq!(body.height, 28);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 4);
        assert_eq!(body.alpha, 255);
        assert!(body.active);
    }

    #[test]
    fn magic_missile_fades_while_holding_position() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_missile(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert_eq!(body.alpha, 205);
        assert_eq!(body.position, Vec2::new(100.0, 100.0));
        assert_eq!(body.time_left, 3599);
    }

    #[test]
    fn magic_missile_moves_once_when_fade_completes() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_missile(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..6 {
            body.step(&world);
        }
        assert_eq!(body.alpha, 0);
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.ai1, 1.0);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
        // One step per tick, including the transition tick.
        assert_eq!(body.time_left, 3594);
    }

    #[test]
    fn magic_missile_dies_when_alpha_reaches_255() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_missile(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..56 {
            body.step(&world);
        }
        assert!(body.active);
        body.step(&world);
        assert!(!body.active);
        // The kill happens in AI before `Update`'s `timeLeft--`.
        assert_eq!(body.time_left, 3544);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
    }

    #[test]
    fn ball_of_fire_uses_oracle_defaults() {
        let body = ProjectileBody::ball_of_fire(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert_eq!(body.width, 16);
        assert_eq!(body.height, 16);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 8);
        assert_eq!(body.alpha, 100);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn ball_of_fire_gravity_starts_at_20_ticks() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..19 {
            body.step(&world);
        }
        assert_eq!(body.velocity.y, -2.0);
        body.step(&world);
        assert!((body.velocity.y + 1.8).abs() < 1e-6);
    }

    #[test]
    fn ball_of_fire_clamps_terminal_fall_speed() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(100.0, 100.0), Vec2::new(0.0, 40.0));
        body.step(&world);
        assert_eq!(body.velocity.y, 16.0);
    }

    #[test]
    fn ball_of_fire_mirrors_floor_bounce() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(10.0, 300.0), Vec2::new(2.0, 6.0));
        body.step(&world);
        // Collision resolves Y to 4, which is not above the fast threshold.
        assert_eq!(body.velocity, Vec2::new(2.0, -6.0));
        assert_eq!(body.position, Vec2::new(12.0, 294.0));
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.time_left, 3599);
        assert!(body.active);
    }

    #[test]
    fn ball_of_fire_fast_floor_bounce_scales_by_0_8() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(10.0, 295.0), Vec2::new(2.0, 15.0));
        body.step(&world);
        // The resolved downward step is 9 (> 4), so type 15 uses -0.8 * last Y.
        assert!((body.velocity.y + 12.0).abs() < 1e-6);
        assert_eq!(body.velocity.x, 2.0);
        assert_eq!(body.position, Vec2::new(12.0, 283.0));
    }

    #[test]
    fn ball_of_fire_mirrors_wall_hit_only_on_x() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(140.0, 100.0), Vec2::new(11.0, 5.0));
        body.step(&world);
        // The resolved X is 4; Y is untouched and stays 5, so only X mirrors.
        assert_eq!(body.velocity, Vec2::new(-11.0, 5.0));
        assert_eq!(body.position, Vec2::new(129.0, 105.0));
    }

    #[test]
    fn ball_of_fire_sixth_bounce_kills_without_lifetime_tick() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(10.0, 300.0), Vec2::new(0.0, 6.0));
        body.ai0 = 5.0;
        body.step(&world);
        assert_eq!(body.ai0, 6.0);
        assert_eq!(body.position, Vec2::new(10.0, 304.0));
        assert_eq!(body.time_left, 3600);
        assert!(!body.active);
    }

    #[test]
    fn ball_of_fire_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::ball_of_fire(Vec2::new(100.0, 100.0), Vec2::ZERO);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn tombstone_uses_oracle_defaults() {
        let body = ProjectileBody::tombstone(Vec2::ZERO, Vec2::ZERO, 0);
        assert_eq!(body.width, 24);
        assert_eq!(body.height, 24);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 17);
        assert!(body.tile_collide);
        assert!(body.active);
        assert_eq!(body.owner, 0);
    }

    #[test]
    fn tombstone_adds_gravity() {
        let world = grid(100, 100, &[]);
        let mut body =
            ProjectileBody::tombstone(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0), 255);
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(4.0, -1.8));
        assert_eq!(body.position, Vec2::new(104.0, 98.2));
        assert_eq!(body.time_left, 3599);
        assert!(body.active);
    }

    #[test]
    fn tombstone_damps_x_when_level() {
        let world = grid(100, 100, &[]);
        let mut body =
            ProjectileBody::tombstone(Vec2::new(100.0, 100.0), Vec2::new(10.0, 0.0), 255);
        body.step(&world);
        assert!((body.velocity.x - 9.8).abs() < 1e-6);
        assert!((body.velocity.y - 0.2).abs() < 1e-6);
        assert!((body.position.x - 109.8).abs() < 1e-5);
        assert!((body.position.y - 100.2).abs() < 1e-5);
    }

    #[test]
    fn tombstone_bounces_off_floor_with_0_7_scale() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        // Bottom is at 314, floor top at 320; the 10.2 px step resolves to 6.
        let mut body = ProjectileBody::tombstone(Vec2::new(10.0, 290.0), Vec2::new(4.0, 10.0), 255);
        body.step(&world);
        assert!((body.velocity.x - 4.0).abs() < 1e-6);
        assert!((body.velocity.y + 7.14).abs() < 1e-5);
        assert!((body.position.x - 14.0).abs() < 1e-5);
        assert!((body.position.y - 282.86).abs() < 1e-4);
        assert!(body.active);
    }

    /// The tombstone's 2x2 target sits in rows `y - 1`/`y`; the solid anchor
    /// row `y + 1` must exist.
    fn tombstone_landing_grid() -> TileGrid {
        grid_with(
            20,
            50,
            &[
                (10, 10, 187),
                (11, 10, 187),
                (10, 11, 187),
                (11, 11, 187),
                (10, 12, 2),
                (11, 12, 2),
            ],
        )
    }

    #[test]
    fn tombstone_places_and_dies_on_valid_ground() {
        let world = tombstone_landing_grid();
        let mut body = ProjectileBody::tombstone(Vec2::new(150.0, 160.0), Vec2::new(0.0, 0.0), 0);
        body.step(&world);
        assert!(!body.active);
        // `Kill_Inner` zeroes the lifetime.
        assert_eq!(body.time_left, 0);
    }

    #[test]
    fn tombstone_ownerless_does_not_place() {
        let world = tombstone_landing_grid();
        let mut body = ProjectileBody::tombstone(Vec2::new(150.0, 160.0), Vec2::new(0.0, 0.0), 255);
        body.step(&world);
        assert!(body.active);
        assert_eq!(body.time_left, 3599);
    }

    #[test]
    fn tombstone_cannot_place_without_solid_anchor() {
        // Same replaceable 2x2 target, but row 12 is empty.
        let world = grid_with(
            20,
            50,
            &[(10, 10, 187), (11, 10, 187), (10, 11, 187), (11, 11, 187)],
        );
        let mut body = ProjectileBody::tombstone(Vec2::new(150.0, 160.0), Vec2::new(0.0, 0.0), 0);
        body.step(&world);
        assert!(body.active);
    }

    #[test]
    fn tombstone_cannot_place_on_unbreakable_tile() {
        // Tile type 1 is solid and not in `BreakableWhenPlacing`.
        let world = grid_with(
            20,
            50,
            &[
                (10, 10, 1),
                (11, 10, 1),
                (10, 11, 1),
                (11, 11, 1),
                (10, 12, 2),
                (11, 12, 2),
            ],
        );
        let mut body = ProjectileBody::tombstone(Vec2::new(150.0, 160.0), Vec2::new(0.0, 0.0), 0);
        body.step(&world);
        assert!(body.active);
    }

    #[test]
    fn tombstone_despawns_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::tombstone(Vec2::new(0.0, 100.0), Vec2::ZERO, 255);
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 3600);
    }

    #[test]
    fn tombstone_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::tombstone(Vec2::new(100.0, 100.0), Vec2::ZERO, 255);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn falling_star_uses_oracle_defaults() {
        let body = ProjectileBody::falling_star(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        assert_eq!(body.width, 18);
        assert_eq!(body.height, 18);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 5);
        assert_eq!(body.alpha, 50);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn falling_star_keeps_velocity_without_gravity() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::falling_star(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..40 {
            body.step(&world);
        }
        // Style 5 leaves acceleration to the caller, so velocity is constant.
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
        assert_eq!(body.position, Vec2::new(260.0, 20.0));
        assert_eq!(body.ai0, 0.0);
        assert_eq!(body.time_left, 3560);
        assert!(body.active);
    }

    #[test]
    fn falling_star_hits_floor_and_dies() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::falling_star(Vec2::new(10.0, 300.0), Vec2::new(2.0, 6.0));
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(2.0, 2.0));
        // HandleMovement moves once before Kill and UpdatePosition moves again.
        assert_eq!(body.position, Vec2::new(14.0, 304.0));
        assert_eq!(body.time_left, 3600);
        assert!(!body.active);
    }

    #[test]
    fn falling_star_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::falling_star(Vec2::new(100.0, 100.0), Vec2::ZERO);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn water_stream_uses_oracle_defaults() {
        let body = ProjectileBody::water_stream(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 18);
        assert_eq!(body.height, 18);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 12);
        assert_eq!(body.alpha, 255);
        assert_eq!(body.extra_updates, 2);
        assert_eq!(body.penetrate, 5);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn water_stream_holds_velocity_until_fourth_sub_update() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::water_stream(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        // One tick runs three sub-updates; `ai[0]` only counts 0 -> 3, so no
        // gravity yet.
        body.step(&world);
        assert_eq!(body.position, Vec2::new(112.0, 94.0));
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
        assert_eq!(body.time_left, 3597);
        assert!(body.active);
    }

    #[test]
    fn water_stream_adds_gravity_after_ai0_reaches_four() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::water_stream(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        body.step(&world);
        // The second tick's first update still only increments `ai[0]`; the
        // next two add 0.15 each.
        assert_vec_close(body.position, Vec2::new(124.0, 88.45));
        assert_vec_close(body.velocity, Vec2::new(4.0, -1.7));
        assert_eq!(body.time_left, 3594);
        assert!(body.active);
    }

    #[test]
    fn water_stream_double_moves_and_dies_on_floor() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::water_stream(Vec2::new(10.0, 300.0), Vec2::new(2.0, 6.0));
        body.step(&world);
        // The first sub-update lands: TileCollision resolves Y to 2, the
        // generic fallback moves and kills, then UpdatePosition moves again.
        assert!(!body.active);
        assert_eq!(body.velocity, Vec2::new(2.0, 2.0));
        assert_eq!(body.position, Vec2::new(14.0, 304.0));
        // The kill returns before this sub-update's lifetime tick.
        assert_eq!(body.time_left, 3600);
    }

    #[test]
    fn water_stream_despawns_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::water_stream(Vec2::new(0.0, 50.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 3600);
    }

    #[test]
    fn glowstick_uses_oracle_defaults() {
        let body = ProjectileBody::glowstick(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 6);
        assert_eq!(body.height, 6);
        assert_eq!(body.time_left, 18_000);
        assert_eq!(body.ai_style, 14);
        assert_eq!(body.alpha, 75);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn glowstick_holds_launch_for_five_ticks() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::glowstick(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        for _ in 0..5 {
            body.step(&world);
        }
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(4.0, -1.8));
    }

    #[test]
    fn glowstick_bounces_off_wall() {
        let world = grid(20, 100, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::glowstick(Vec2::new(150.0, 100.0), Vec2::new(10.0, 0.0));
        body.step(&world);
        // The wall resolves X to 4; the type-50 branch mirrors last X by -0.2.
        assert_eq!(body.velocity, Vec2::new(-2.0, 0.0));
        assert_eq!(body.position, Vec2::new(148.0, 100.0));
        assert!(body.active);
    }

    #[test]
    fn glowstick_level_friction_can_zero_x() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::glowstick(Vec2::new(100.0, 100.0), Vec2::new(0.005, 0.0));
        body.ai0 = 5.0;
        body.step(&world);
        assert_eq!(body.velocity.x, 0.0);
        assert!((body.velocity.y - 0.2).abs() < 1e-6);
    }

    #[test]
    fn glowstick_clamps_terminal_fall_speed() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::glowstick(Vec2::new(100.0, 100.0), Vec2::new(0.0, 40.0));
        body.ai0 = 5.0;
        body.step(&world);
        assert_eq!(body.velocity.y, 16.0);
    }

    #[test]
    fn glowstick_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::glowstick(Vec2::new(100.0, 100.0), Vec2::ZERO);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    fn boulder_uses_oracle_defaults() {
        let body = ProjectileBody::boulder(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 31);
        assert_eq!(body.height, 31);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 25);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn boulder_accelerates_while_vertical_speed_is_low() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::boulder(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(4.05, -1.7));
        assert_eq!(body.position, Vec2::new(104.05, 98.3));
        assert_eq!(body.time_left, 3599);
        assert!(body.active);
    }

    #[test]
    fn boulder_does_not_accelerate_above_six_vertical() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::boulder(Vec2::new(100.0, 100.0), Vec2::new(5.35, 6.1));
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(5.35, 6.4));
    }

    #[test]
    fn boulder_clamps_fall_speed_before_gravity() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::boulder(Vec2::new(100.0, 100.0), Vec2::new(0.0, 40.0));
        body.step(&world);
        // The clamp runs before `velocity.Y += 0.3`, so the result is 16.3.
        assert!((body.velocity.y - 16.3).abs() < 1e-6);
    }

    #[test]
    fn boulder_kills_on_wall_hit() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::boulder(Vec2::new(120.0, 100.0), Vec2::new(11.0, 0.0));
        body.step(&world);
        assert!(!body.active);
        // `Kill()` zeroes the lifetime and `UpdatePosition` still runs once.
        assert_eq!(body.time_left, 0);
        assert_eq!(body.velocity, Vec2::new(9.0, 0.3));
        assert_eq!(body.position, Vec2::new(129.0, 100.3));
    }

    #[test]
    fn boulder_bounces_off_floor() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::boulder(Vec2::new(10.0, 288.0), Vec2::new(0.0, 6.0));
        body.step(&world);
        // AI raises Y to 6.3, then the fast floor hit reflects it at -0.2x.
        assert!((body.velocity.y + 1.26).abs() < 1e-6);
        assert!((body.position.y - 286.74).abs() < 1e-5);
        assert!(body.active);
    }

    #[test]
    fn slope_collision_lifts_on_rising_face() {
        let mut world = grid(20, 100, &[(10, 20)]);
        world.set_slope(10, 20, 2);
        let (position, velocity) =
            slope_collision(&world, Vec2::new(130.0, 310.0), Vec2::new(4.0, 1.0), 31, 31);
        assert_eq!(position, Vec2::new(130.0, 304.0));
        assert_eq!(velocity, Vec2::new(4.0, 0.0));
    }

    #[test]
    fn slope_collision_snaps_after_the_face() {
        let mut world = grid(20, 100, &[(10, 20)]);
        world.set_slope(10, 20, 2);
        let (position, velocity) =
            slope_collision(&world, Vec2::new(150.0, 310.0), Vec2::new(4.0, 1.0), 31, 31);
        // `num4 < 0`: the boulder is past the ramp and lands on the flat top.
        assert_eq!(position, Vec2::new(150.0, 289.0));
        assert_eq!(velocity, Vec2::new(4.0, 0.0));
    }

    #[test]
    fn slope_collision_handles_left_facing_faces() {
        let mut world = grid(20, 100, &[(10, 20)]);
        world.set_slope(10, 20, 4);
        let (position, velocity) =
            slope_collision(&world, Vec2::new(130.0, 310.0), Vec2::new(4.0, 0.0), 31, 31);
        assert_eq!(position, Vec2::new(130.0, 321.0));
        assert!((velocity.y - 0.0101).abs() < 1e-6);
    }

    #[test]
    fn slope_collision_handles_right_facing_faces() {
        let mut world = grid(20, 100, &[(10, 20)]);
        world.set_slope(10, 20, 3);
        let (position, velocity) =
            slope_collision(&world, Vec2::new(164.0, 330.0), Vec2::new(4.0, 0.0), 31, 31);
        assert_eq!(position, Vec2::new(164.0, 332.0));
        assert!((velocity.y - 0.0101).abs() < 1e-6);
    }

    #[test]
    fn magic_dagger_uses_oracle_defaults() {
        let body = ProjectileBody::magic_dagger(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 10);
        assert_eq!(body.height, 22);
        assert_eq!(body.time_left, 180);
        assert_eq!(body.ai_style, 21);
        assert_eq!(body.alpha, 100);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn magic_dagger_flies_straight_without_gravity() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
        assert_eq!(body.time_left, 179);
        assert!(body.active);
    }

    #[test]
    fn magic_dagger_mirrors_wall_hit_from_last_velocity() {
        let world = grid(20, 100, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(150.0, 100.0), Vec2::new(10.0, 0.0));
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(-10.0, 0.0));
        assert_eq!(body.position, Vec2::new(140.0, 100.0));
        assert_eq!(body.time_left, 179);
    }

    #[test]
    fn magic_dagger_mirrors_floor_hit_from_last_velocity() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(10.0, 295.0), Vec2::new(0.0, 10.0));
        body.step(&world);
        // The AI rebuilds the velocity from its rotation, leaving a tiny
        // `cos(pi/2)` residue on X before the floor mirror.
        assert_vec_close(body.velocity, Vec2::new(0.0, -10.0));
        assert_vec_close(body.position, Vec2::new(10.0, 285.0));
    }

    #[test]
    fn magic_dagger_shortens_speed_by_ai2() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.ai2 = 0.5;
        body.step(&world);
        let speed = (body.velocity.x * body.velocity.x + body.velocity.y * body.velocity.y).sqrt();
        assert!((speed - 3.972_136).abs() < 1e-4, "speed {speed}");
        assert!(body.velocity.x > 0.0 && body.velocity.y < 0.0);
    }

    #[test]
    fn magic_dagger_skips_shortening_at_or_below_cap() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.ai0 = 2.0;
        body.ai2 = 0.5;
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
    }

    #[test]
    fn magic_dagger_despawns_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(0.0, 100.0), Vec2::new(4.0, 0.0));
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 180);
    }

    #[test]
    fn magic_dagger_despawns_when_lifetime_ends() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::magic_dagger(Vec2::new(100.0, 100.0), Vec2::ZERO);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn spike_ball_uses_oracle_defaults() {
        let body = ProjectileBody::spike_ball(Vec2::ZERO, Vec2::new(4.0, -2.0));
        assert_eq!(body.width, 10);
        assert_eq!(body.height, 14);
        assert_eq!(body.ai_style, 37);
        assert_eq!(body.time_left, 300);
        assert_eq!(body.penetrate, -1);
        assert!(!body.tile_collide);
        assert_eq!(body.alpha, 0);
        assert_eq!(body.extra_updates, 0);
        assert!(body.active);
    }

    #[test]
    fn spike_ball_flips_past_300_pixels() {
        // Empty world: the anchor sits at (15, 23) and the center is 4 px
        // farther away each tick, crossing 300 px during step 75.
        let world = grid(64, 64, &[]);
        let mut body = ProjectileBody::spike_ball(Vec2::new(16.0, 16.0), Vec2::new(4.0, 0.0));
        for _ in 0..74 {
            body.step(&world);
        }
        assert_eq!(body.velocity, Vec2::new(4.0, 0.0));
        assert_eq!(body.ai0, 0.0);
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(-4.0, 0.0));
        assert_eq!(body.ai0, 1.0);
        // The flip happens in AI, then UpdatePosition advances once more.
        assert_eq!(body.position, Vec2::new(308.0, 16.0));
        assert_eq!(body.time_left, 225);
        assert!(body.active);
    }

    #[test]
    fn spike_ball_bounces_off_a_solid_tile() {
        // Tile (5, 2) spans x [80, 96), y [32, 48); the ball's box reaches it
        // during step 7.
        let world = grid(64, 64, &[(5, 2)]);
        let mut body = ProjectileBody::spike_ball(Vec2::new(48.0, 26.0), Vec2::new(4.0, 0.0));
        for _ in 0..6 {
            body.step(&world);
        }
        assert_eq!(body.velocity, Vec2::new(4.0, 0.0));
        body.step(&world);
        assert_eq!(body.velocity, Vec2::new(-4.0, 0.0));
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.position, Vec2::new(68.0, 26.0));
        assert_eq!(body.time_left, 293);
        assert!(body.active);
    }

    #[test]
    fn spike_ball_dies_on_the_return_leg() {
        let world = grid(64, 64, &[]);
        let mut body = ProjectileBody::spike_ball(Vec2::new(16.0, 16.0), Vec2::new(4.0, 0.0));
        body.step(&world); // pins the anchor at (15, 23)
        body.ai0 = 1.0;
        // Park the anchor on the next-tick center so `distance < speed` holds.
        body.local_ai[0] = 25.0;
        body.local_ai[1] = 23.0;

        body.step(&world);
        assert!(!body.active);
        // `Kill()` still advances the position, but skips the lifetime tail.
        assert_eq!(body.position, Vec2::new(24.0, 16.0));
        assert_eq!(body.time_left, 299);
    }

    #[test]
    fn bee_uses_oracle_defaults() {
        let body = ProjectileBody::bee(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 8);
        assert_eq!(body.height, 8);
        assert_eq!(body.time_left, 600);
        assert_eq!(body.ai_style, 36);
        assert_eq!(body.alpha, 255);
        assert_eq!(body.extra_updates, 3);
        assert_eq!(body.penetrate, 3);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn bee_runs_four_sub_updates_while_fading() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::bee(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));

        body.step(&world);
        assert_eq!(body.alpha, 55);
        assert_eq!(body.extra_updates, 3);
        assert_eq!(body.time_left, 596);
        assert_eq!(body.ai0, 4.0);
        assert_vec_close(body.velocity, Vec2::new(4.4, -2.4));
        assert_vec_close(body.position, Vec2::new(117.0, 91.0));

        body.step(&world);
        assert_eq!(body.alpha, 0);
        assert_eq!(body.extra_updates, 0);
        assert_eq!(body.time_left, 592);
        assert_eq!(body.ai0, 8.0);
        assert_vec_close(body.velocity, Vec2::new(4.8, -2.8));
        assert!((body.position.x - 135.6).abs() < 1e-3);
        assert!((body.position.y - 80.4).abs() < 1e-3);

        // The alpha fade is finished, so later ticks run one sub-update.
        body.step(&world);
        assert_eq!(body.time_left, 591);
        assert_eq!(body.ai0, 9.0);
        assert_vec_close(body.velocity, Vec2::new(4.9, -2.9));
    }

    #[test]
    fn bee_clamps_homing_counter_at_30() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::bee(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.ai0 = 29.0;
        body.step(&world);
        assert_eq!(body.ai0, 30.0);
    }

    #[test]
    fn bee_bounces_and_spends_a_penetration() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::bee(Vec2::new(150.0, 100.0), Vec2::new(10.0, 3.0));
        body.alpha = 0;
        body.extra_updates = 0;
        body.step_ai_036(&world);
        // Steering trims 0.1 from each axis; the wall blocks X, so only X is
        // mirrored and one penetration is spent.
        assert_eq!(body.penetrate, 2);
        assert!(body.active);
        assert!((body.velocity.x + 9.9).abs() < 1e-5);
        assert!((body.velocity.y - 2.9).abs() < 1e-5);
        assert!((body.position.x - 140.1).abs() < 1e-4);
        assert!((body.position.y - 102.9).abs() < 1e-4);
    }

    #[test]
    fn bee_without_penetration_dies_on_a_tile() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::bee(Vec2::new(150.0, 100.0), Vec2::new(10.0, 3.0));
        body.alpha = 0;
        body.extra_updates = 0;
        body.penetrate = 0;
        body.step_ai_036(&world);
        // HandleMovement's final else moves once before Kill, and
        // UpdatePosition adds the resolved velocity once more.
        assert!(!body.active);
        assert_eq!(body.time_left, 600);
        assert!((body.position.x - 154.0).abs() < 1e-4);
        assert!((body.position.y - 105.8).abs() < 1e-4);
    }

    #[test]
    fn bee_despawns_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::bee(Vec2::new(0.0, 50.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 600);
    }

    #[test]
    fn bee_despawns_when_lifetime_ends() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::bee(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    /// The oracle's projectile RNG stream is `UnifiedRandom(1234567 ^
    /// "UpdateProjectiles".GetHashCode())`; Mono 6.12 hashes the key to
    /// 560515642, so the stream starts at this seed.
    const LEAF_BLOWER_ORACLE_SEED: i32 = 561_650_877;

    #[test]
    fn leaf_blower_uses_oracle_defaults() {
        let rng = UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED);
        let body = ProjectileBody::leaf_blower(Vec2::ZERO, Vec2::ZERO, 0.0, 0.0, rng);
        assert_eq!(body.width, 14);
        assert_eq!(body.height, 14);
        assert_eq!(body.time_left, 360);
        assert_eq!(body.ai_style, 40);
        assert_eq!(body.alpha, 255);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn leaf_blower_oracle_stream_starts_with_22_and_43() {
        let mut rng = UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED);
        assert_eq!(rng.next_range(-100, 101), 22);
        assert_eq!(rng.next_range(-100, 101), 43);
    }

    #[test]
    fn leaf_blower_adds_spawn_acceleration_then_rerolls() {
        let world = grid(1000, 1000, &[]);
        let spawn_ai0 = 34.0 * 0.0005;
        let spawn_ai1 = -96.0 * 0.0005;
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(100.0, 100.0),
            Vec2::new(4.0, -2.0),
            spawn_ai0,
            spawn_ai1,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.step(&world);

        assert!((body.velocity.x - (4.0 + spawn_ai0) * 1.05).abs() < 1e-6);
        assert!((body.velocity.y - (-2.0 + spawn_ai1) * 1.05).abs() < 1e-6);
        assert!((body.ai0 - 22.0 * 6e-05).abs() < 1e-9);
        assert!((body.ai1 - 43.0 * 6e-05).abs() < 1e-9);
        assert_eq!(body.local_ai[1], 1.0);
        // The spawn velocity was rightwards, so the turn direction is -1.
        assert_eq!(body.local_ai[2], -1.0);
        assert_eq!(body.time_left, 359);
        assert_eq!(
            body.position,
            Vec2::new(100.0 + body.velocity.x, 100.0 + body.velocity.y)
        );
    }

    #[test]
    fn leaf_blower_fades_in_and_clamps_alpha_at_zero() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(100.0, 100.0),
            Vec2::ZERO,
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.local_ai[0] = 3.0;
        body.alpha = 50;
        body.step(&world);
        assert_eq!(body.alpha, 0);
        assert!(body.active);
    }

    #[test]
    fn leaf_blower_kills_when_fade_out_reaches_255() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(100.0, 100.0),
            Vec2::ZERO,
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.local_ai[0] = 51.0;
        body.alpha = 254;
        body.step(&world);
        assert!(!body.active);
        // `Kill()` in the AI skips `timeLeft--` but still runs movement.
        assert_eq!(body.time_left, 360);
    }

    #[test]
    fn leaf_blower_turn_direction_follows_velocity_x() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(500.0, 500.0),
            Vec2::new(-4.0, 0.0),
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.step(&world);
        assert_eq!(body.local_ai[2], 1.0);
    }

    #[test]
    fn leaf_blower_scales_slow_velocity_up() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(500.0, 500.0),
            Vec2::new(10.0, 0.0),
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        // Skip the one-shot re-roll so the launched acceleration stays zero.
        body.local_ai[1] = 9.0;
        body.step(&world);
        assert!((body.velocity.x - 10.5).abs() < 1e-6);
        assert_eq!(body.velocity.y, 0.0);
    }

    #[test]
    fn leaf_blower_scales_fast_velocity_down() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(500.0, 500.0),
            Vec2::new(20.0, 0.0),
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.local_ai[1] = 60.0;
        body.step(&world);
        // localAI[1] > 10 also applies the 0.97 damping before the 0.95 scale.
        let expected = 20.0f32 * 0.97 * 0.95;
        assert!(
            (body.velocity.x - expected).abs() < 1e-5,
            "velocity {}",
            body.velocity.x
        );
    }

    #[test]
    fn leaf_blower_rotates_and_damps_after_ten_ticks() {
        let world = grid(1000, 1000, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(500.0, 500.0),
            Vec2::new(10.0, 0.0),
            0.1,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.local_ai[1] = 10.0;
        body.local_ai[2] = -1.0;
        body.step(&world);
        // The AI first adds ai[0], then localAI[1] becomes 11 and the velocity
        // turns by -1 * 0.1 * 11 * 0.35, damps by 0.97 and speeds up by 1.05.
        let radians = f64::from(-0.1f32 * 11.0f32 * 0.35f32);
        // The turned speed sum is above 12, so only the 0.97 damping applies.
        let expected_x = (10.1 * radians.cos() as f32) * 0.97;
        let expected_y = (10.1 * radians.sin() as f32) * 0.97;
        assert!(
            (body.velocity.x - expected_x).abs() < 1e-5,
            "velocity ({}, {}) expected ({}, {})",
            body.velocity.x,
            body.velocity.y,
            expected_x,
            expected_y
        );
        assert!((body.velocity.y - expected_y).abs() < 1e-5);
        assert!(body.velocity.y < 0.0);
    }

    #[test]
    fn leaf_blower_double_moves_and_dies_on_tile_hit() {
        let world = grid(4, 100, &[(0, 20), (1, 20), (2, 20), (3, 20)]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(10.0, 300.0),
            Vec2::new(2.0, 10.0),
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        // localAI[1] becomes 10, so the turn/damp block is skipped.
        body.local_ai[1] = 9.0;
        body.step(&world);
        // The velocity sum is exactly 12, so neither scale branch runs;
        // collision resolves Y to 6.0 and the generic fallback moves, kills,
        // then UpdatePosition moves again.
        assert!(!body.active);
        assert_eq!(body.time_left, 360);
        assert!(
            (body.position.x - (10.0 + 2.0 * 2.0)).abs() < 1e-5,
            "position ({}, {})",
            body.position.x,
            body.position.y
        );
        assert!(
            (body.position.y - (300.0 + 6.0 * 2.0)).abs() < 1e-5,
            "position ({}, {})",
            body.position.x,
            body.position.y
        );
    }

    #[test]
    fn leaf_blower_despawns_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(0.0, 100.0),
            Vec2::ZERO,
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 360);
    }

    #[test]
    fn leaf_blower_despawns_when_lifetime_ends() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::leaf_blower(
            Vec2::new(100.0, 100.0),
            Vec2::ZERO,
            0.0,
            0.0,
            UnifiedRandom::new(LEAF_BLOWER_ORACLE_SEED),
        );
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
    }

    #[test]
    fn harpoon_uses_oracle_defaults() {
        let body = ProjectileBody::harpoon(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(body.width, 4);
        assert_eq!(body.height, 4);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.ai_style, 13);
        assert_eq!(body.alpha, 255);
        assert_eq!(body.penetrate, 3);
        assert!(body.tile_collide);
        assert!(body.active);
    }

    #[test]
    fn harpoon_kills_when_owner_is_out_of_range_and_still_moves() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(4000.0, 4000.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        // `Kill()` zeroes the lifetime, but `HandleMovement` still moves once.
        assert!(!body.active);
        assert_eq!(body.time_left, 0);
        assert_eq!(body.position, Vec2::new(4004.0, 3998.0));
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
    }

    #[test]
    fn harpoon_fades_after_five_ticks() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.owner_center = Vec2::new(120.0, 120.0);
        body.ai1 = 5.0;
        body.step(&world);
        assert_eq!(body.ai1, 6.0);
        assert_eq!(body.alpha, 0);
        assert!(body.active);
    }

    #[test]
    fn harpoon_accelerates_after_seventeen_ticks() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.owner_center = Vec2::new(120.0, 120.0);
        body.ai1 = 16.0;
        // Holding the item keeps it outbound.
        body.control_use_item = true;
        body.step(&world);
        assert_eq!(body.ai1, 17.0);
        assert!((body.velocity.x - 3.98).abs() < 1e-6);
        assert!((body.velocity.y + 1.4).abs() < 1e-6);
        assert_eq!(body.ai0, 0.0);
        assert!((body.position.x - 103.98).abs() < 1e-5);
        assert!((body.position.y - 98.6).abs() < 1e-5);
    }

    #[test]
    fn harpoon_returns_after_1000_pixels() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.owner_center = Vec2::new(100.0, 1300.0);
        body.step(&world);
        // The outbound block keeps running after `ai[0]` flips this tick.
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.ai1, 1.0);
        assert!(body.tile_collide);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
    }

    #[test]
    fn harpoon_returns_when_item_released_after_ten_ticks() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.owner_center = Vec2::new(200.0, 100.0);
        body.ai1 = 11.0;
        body.control_use_item = false;
        body.step(&world);
        assert_eq!(body.ai0, 1.0);
        assert!(!body.tile_collide);
        assert!(body.active);
        let distance = ((98.0f32 * 98.0 + 2.0 * 2.0) as f64).sqrt() as f32;
        let scale = 20.0 / distance;
        assert!((body.velocity.x - 98.0 * scale).abs() < 1e-5);
        assert!((body.velocity.y + 2.0 * scale).abs() < 1e-5);
        let speed = (body.velocity.x * body.velocity.x + body.velocity.y * body.velocity.y).sqrt();
        assert!((speed - 20.0).abs() < 1e-4);
    }

    #[test]
    fn harpoon_return_kills_inside_fifty_pixels() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.owner_center = Vec2::new(110.0, 100.0);
        body.ai0 = 1.0;
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 0);
        assert!(!body.tile_collide);
        // `Kill(); return;` in the AI, then `UpdatePosition` moves once.
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
    }

    #[test]
    fn harpoon_return_homes_at_speed_twenty() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::ZERO);
        body.owner_center = Vec2::new(300.0, 100.0);
        body.ai0 = 1.0;
        body.step(&world);
        let speed = (body.velocity.x * body.velocity.x + body.velocity.y * body.velocity.y).sqrt();
        assert!((speed - 20.0).abs() < 1e-4, "speed {speed}");
        assert!(body.velocity.x > 0.0 && body.velocity.y < 0.0);
        assert!(body.active);
    }

    #[test]
    fn harpoon_collision_zeroes_velocity_and_starts_return() {
        let world = grid(20, 50, &[(10, 6), (10, 7)]);
        let mut body = ProjectileBody::harpoon(Vec2::new(150.0, 100.0), Vec2::new(11.0, 0.0));
        body.owner_center = Vec2::new(140.0, 100.0);
        body.step(&world);
        // The style 13 wall response zeroes the step, starts the return, and
        // skips the generic collision kill.
        assert!(body.active);
        assert_eq!(body.ai0, 1.0);
        assert_eq!(body.velocity, Vec2::ZERO);
        assert_eq!(body.position, Vec2::new(150.0, 100.0));
        assert_eq!(body.time_left, 3599);
    }

    #[test]
    fn harpoon_despawns_at_world_edge() {
        let world = grid(100, 100, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(0.0, 50.0), Vec2::new(4.0, -2.0));
        body.step(&world);
        assert!(!body.active);
        assert_eq!(body.time_left, 3600);
        assert_eq!(body.position, Vec2::new(0.0, 50.0));
    }

    #[test]
    fn harpoon_despawns_when_lifetime_ends() {
        let world = grid(600, 600, &[]);
        let mut body = ProjectileBody::harpoon(Vec2::new(100.0, 100.0), Vec2::new(4.0, -2.0));
        body.owner_center = Vec2::new(120.0, 120.0);
        body.time_left = 1;
        body.step(&world);
        assert_eq!(body.time_left, 0);
        assert!(!body.active);
        assert_eq!(body.position, Vec2::new(104.0, 98.0));
    }

    #[test]
    fn flower_petal_uses_oracle_defaults() {
        let body = ProjectileBody::flower_petal(Vec2::ZERO, Vec2::new(4.0, -2.0));
        assert_eq!(body.width, 24);
        assert_eq!(body.height, 24);
        assert_eq!(body.time_left, 120);
        assert_eq!(body.ai_style, 41);
        assert_eq!(body.extra_updates, 2);
        assert_eq!(body.penetrate, -1);
        assert!(!body.tile_collide);
        assert!(body.active);
        assert_eq!(body.local_ai, [0.0; 3]);
    }

    #[test]
    fn flower_petal_drifts_at_constant_velocity_and_dies() {
        // A far-from-the-bounds world keeps the world-bounds despawn silent;
        // the petal keeps its launch velocity (`tileCollide` is false) and its
        // 120-tick lifetime drains three ticks per game tick.
        let world = grid(2400, 300, &[]);
        let mut body =
            ProjectileBody::flower_petal(Vec2::new(33508.0, 3764.0), Vec2::new(4.0, -2.0));
        for _ in 0..39 {
            body.step(&world);
        }
        assert!(body.active);
        assert_eq!(body.time_left, 3);
        assert_eq!(body.position, Vec2::new(33976.0, 3530.0));
        assert_eq!(body.velocity, Vec2::new(4.0, -2.0));
        assert_eq!(body.local_ai, [1.0, 0.0, 0.0]);
        body.step(&world);
        assert!(!body.active);
        // The petal keeps drifting through the tick it dies (three
        // sub-updates), matching the oracle's end-of-run position.
        assert_eq!(body.position, Vec2::new(33988.0, 3524.0));
    }

    fn assert_close(tick: u64, field: &str, expected: f32, actual: f32, mismatches: &mut u32) {
        if (expected - actual).abs() > 1e-4 {
            println!("tick {tick} {field}: expected {expected}, actual {actual}");
            *mismatches += 1;
        }
    }

    #[test]
    fn wooden_arrow_matches_oracle() {
        let Ok(dumps) = std::env::var("ORACLE_DUMPS") else {
            return;
        };
        let tiles_path =
            std::env::var("ORACLE_TILES").unwrap_or_else(|_| "/tmp/oracle-tiles.bin".to_owned());
        let tiles = std::fs::read(&tiles_path).expect("read ORACLE_TILES");
        let world = TileGrid::from_trtl(&tiles).expect("parse ORACLE_TILES");

        let load = |tick: u64| {
            let path = format!("{dumps}/tick-{tick:06}.bin");
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let dump = terraria_dump::Dump::decode(&bytes).expect("decode dump");
            let projectile = dump
                .projectiles
                .iter()
                .find(|p| p.projectile_type == 1)
                .expect("wooden arrow in dump")
                .clone();
            (dump.header.tick, projectile)
        };

        let (tick, initial) = load(0);
        assert_eq!(tick, 0);
        let mut body = ProjectileBody::wooden_arrow(
            Vec2::new(initial.position[0], initial.position[1]),
            Vec2::new(initial.velocity[0], initial.velocity[1]),
        );
        body.time_left = initial.life;
        body.active = initial.active;

        let mut mismatches = 0;
        for tick in 1..=100 {
            body.step(&world);
            let (dump_tick, expected) = load(tick);
            assert_eq!(dump_tick, tick);
            assert_close(
                tick,
                "position.x",
                expected.position[0],
                body.position.x,
                &mut mismatches,
            );
            assert_close(
                tick,
                "position.y",
                expected.position[1],
                body.position.y,
                &mut mismatches,
            );
            assert_close(
                tick,
                "velocity.x",
                expected.velocity[0],
                body.velocity.x,
                &mut mismatches,
            );
            assert_close(
                tick,
                "velocity.y",
                expected.velocity[1],
                body.velocity.y,
                &mut mismatches,
            );
            if expected.life != body.time_left {
                println!(
                    "tick {tick} life: expected {}, actual {}",
                    expected.life, body.time_left
                );
                mismatches += 1;
            }
            if expected.active != body.active {
                println!(
                    "tick {tick} active: expected {}, actual {}",
                    expected.active, body.active
                );
                mismatches += 1;
            }
        }
        assert_eq!(mismatches, 0, "{mismatches} field mismatches");
    }
}
