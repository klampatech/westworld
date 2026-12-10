//! Shared vocabulary for westworld: the block table, the chunk wire format
//! and the atlas manifest.
//!
//! Nothing in this crate knows what a revolver, a horse or a town is. Layer 2
//! content registers into the tables here; the core never learns what it is
//! (D2, and the registry seam described in `docs/SPEC.md` § 7).

pub mod atlas;
pub mod blocks;
pub mod crafting;
pub mod edits;
pub mod items;
pub mod model;
pub mod rng;
pub mod wire;

pub use atlas::{AtlasManifest, Tile};
pub use blocks::{
    block_def, block_id, block_table, block_table_json, blocks, is_opaque, is_solid, BlockDef,
    BlockId, Sound, AIR,
};
pub use crafting::{
    cell_name, match_grid, recipe_by_id, recipe_table_json, recipes, refusal, Grid, RecipeDef,
    ShapeCell, GRID_SIDE,
};
pub use edits::{EditRecord, EDIT_BYTES};
pub use items::{
    item_def, item_for_block, item_table_json, items, ItemDef, ItemId, COIN, FIRST_FREE_ITEM,
    RAW_MEAT, RAW_MEAT_FOOD,
};
pub use model::{Frame, Mat3, Model, Part};
pub use rng::SplitMix64;
pub use wire::{Chunk, DetailBox, WireError, CHUNK_H, CHUNK_W, WIRE_MAGIC, WIRE_VERSION};

/// The world is 16x16 columns, 256 blocks tall (spec § 5).
pub const SECTION_VOLUME: usize = CHUNK_W * CHUNK_W * CHUNK_H;

/// The seed of the default world: the date the clean-room rebuild was
/// ported, read as a number. Written with digit groups because that is what
/// `clippy::inconsistent_digit_grouping` asks for; it is one constant so
/// that every crate and every test uses the same country.
pub const DEFAULT_SEED: u64 = 20_261_203;
