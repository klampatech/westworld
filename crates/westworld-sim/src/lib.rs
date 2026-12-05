//! The simulation: physics, the player's body, and the ground.
//!
//! This crate compiles to **both** native and `wasm32` (D12), so the client's
//! prediction and the server's simulation are the same code. That is the
//! whole reason Rapier was chosen.
//!
//! Two rules from the decisions log live here:
//!
//! - **The player is a body and the camera is its eyes** (D27). A dynamic
//!   capsule, with the horizontal velocity set outright and the vertical left
//!   to gravity — the way a walking character controller behaves, and the
//!   reason the ground feels like ground rather than like a boat.
//! - **The ground is a stack of runs, not a column** (D34). Air is air: a
//!   block floating in the air is a platform, a doorway is a doorway, and an
//!   arch is not a wall. Each run of solid blocks in a column is one
//!   collider, so flat ground costs one collider a column.

pub mod ground;
pub mod horse;
pub mod player;
pub mod sky;
pub mod survival;

pub use ground::{ChunkGround, GroundRun};
pub use horse::{
    centre_height, eye_height, HORSE_GALLOP_SPEED, HORSE_HEIGHT, HORSE_WALK_SPEED, RIDE_EYE_HEIGHT,
};
pub use player::{
    forward_vector, PlayerInput, PlayerState, Sim, EYE_HEIGHT, PLAYER_HEIGHT, SPRINT_SPEED,
    WALK_SPEED,
};
pub use sky::{daylight, is_night, NIGHT_FLOOR};
pub use survival::Survival;
pub use survival::{HEAT_THIRST_MULTIPLIER, HEAT_THRESHOLD, HEAT_TIME_SECONDS};

/// How many blocks of ground one full stride of a walking person's gait
/// covers. The gait is distance over stride (D47), so this is what makes a
/// walker's legs move with the ground it covers rather than with the clock:
/// a townsman who has stopped is not marching on the spot. The client's
/// mesher and the server's schedule both read this one number.
pub const NPC_STRIDE: f32 = 1.9;

/// The simulation's fixed timestep: 60 ticks a second, the same on both
/// sides of the wire.
pub const TICK: f32 = 1.0 / 60.0;

/// Gravity, in blocks a second squared. Stronger than the real thing, which
/// is what makes a jump feel like a jump in a world of one-metre blocks.
pub const GRAVITY: f32 = -22.0;
