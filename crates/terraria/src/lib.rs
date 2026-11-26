//! Behavioural port of Terraria 1.4.6.1.
//!
//! The port is verified against dumps from the C# oracle. Simulation code must
//! not read the clock, the filesystem, or any other nondeterministic source.

pub mod data;
pub mod ids;
pub mod math;
pub mod mining;
pub mod npc;
pub mod placement;
pub mod player;
pub mod projectile;
pub mod utilities;
pub mod game;
pub mod world;
pub mod worldgen;
