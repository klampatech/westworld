//! Chunk generation, lighting and the landform generator for westworld.
//!
//! The world is **generated from a seed**, not stored (D35). This crate is
//! the generator: it turns `(seed, cx, cz)` into a chunk, and it lights that
//! chunk from its neighbourhood so the seam between chunks is invisible
//! (D26).

pub mod landform;
pub mod noise;
pub mod region;
pub mod town;
pub mod weathering;
pub mod world;

pub use landform::{Column, ColumnKind, Feature, FeatureKind, Landform, Pad, Tree};
pub use region::Region;
pub use town::{Building, HitchingPost, Side, Town, TownPlan, TOWN_GROUND};
pub use world::World;
