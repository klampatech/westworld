//! The westworld browser client: the mesher, the renderer, input and the
//! local prediction of the player.
//!
//! The client **owns nothing** (D24). It fetches the atlas manifest, the
//! block table, the atlas pixels and the chunks, and turns them into
//! geometry. There is no offline path (D13): a single-player session is a
//! server session with one connected client, and the client cannot start
//! without the server's answer.

// The HUD is one `serde_json::json!` of some forty keys, which is past the
// default macro recursion limit; the limit is a compiler guard against
// runaway macros, not a style rule, and this is a fixed-size literal.
#![recursion_limit = "256"]

#[cfg(target_arch = "wasm32")]
pub mod app;
#[cfg(target_arch = "wasm32")]
pub mod audio;
pub mod dust;
pub mod game;
pub mod gltf;
#[cfg(target_arch = "wasm32")]
pub mod input;
pub mod math;
pub mod mesh;
pub mod model_mesh;
#[cfg(target_arch = "wasm32")]
pub mod net;
pub mod predict;
pub mod ray;
pub mod render;
pub mod sound_plan;
pub mod stream;
pub mod ui;
pub mod world;

pub use game::{AnimalEntity, Game};
pub use mesh::{mesh_chunk, Mesh, Sun, VERTEX_BYTES, VERTEX_FLOATS};
pub use model_mesh::{mesh_model, seat, Pose};
pub use ray::{ray_cast, Hit};
pub use world::ChunkStore;
