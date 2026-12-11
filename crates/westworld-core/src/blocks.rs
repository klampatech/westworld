//! The block table.
//!
//! A block id is a `u16` (spec § 5). The table is the single place that says
//! what a block *is*; the server sends it to the client, so the client never
//! decides for itself (D24).

use serde::{Deserialize, Serialize};

/// A block id. `0` is air and nothing else may be.
pub type BlockId = u16;

pub const AIR: BlockId = 0;
/// The drive's trail marker (D144, roadmap F8): a frontier post wearing a
/// painted bone blaze, laid out by the server as the drive's trail from the
/// town's west edge into the open country. Named here because the server's
/// trail lays it by name, the way the herd's brands are the atlas's own.
pub const TRAIL_MARKER: BlockId = 47;

/// What a block is made of, for the ear rather than the eye. Footsteps and
/// break sounds are chosen from this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sound {
    None,
    Sand,
    Stone,
    Wood,
    Dirt,
    Metal,
    Glass,
    Water,
}

/// One row of the block table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDef {
    pub id: BlockId,
    pub name: String,
    /// The atlas material this block's faces show. Resolved through the
    /// atlas manifest, never through a hardcoded tile index (D18).
    pub material: String,
    /// Does a body stop against it?
    pub solid: bool,
    /// Does it hide the faces of its neighbours and block the sun?
    pub opaque: bool,
    pub sound: Sound,
}

macro_rules! block {
    ($id:expr, $name:expr, $material:expr, $solid:expr, $opaque:expr, $sound:expr) => {
        BlockDef {
            id: $id,
            name: $name.to_string(),
            material: $material.to_string(),
            solid: $solid,
            opaque: $opaque,
            sound: $sound,
        }
    };
}

/// The block table, in id order. `BLOCKS[i].id == i` is a tested invariant.
pub fn block_table() -> Vec<BlockDef> {
    vec![
        block!(0, "air", "", false, false, Sound::None),
        block!(
            1,
            "red_sandstone",
            "sandstone_red",
            true,
            true,
            Sound::Stone
        ),
        block!(
            2,
            "strata_light",
            "sandstone_band_light",
            true,
            true,
            Sound::Stone
        ),
        block!(
            3,
            "strata_dark",
            "sandstone_band_dark",
            true,
            true,
            Sound::Stone
        ),
        block!(4, "cap_rock", "cap_rock", true, true, Sound::Stone),
        block!(5, "talus", "talus", true, true, Sound::Stone),
        block!(6, "desert_sand", "desert_sand", true, true, Sound::Sand),
        block!(7, "hardpan", "hardpan", true, true, Sound::Dirt),
        block!(8, "wash_gravel", "wash_gravel", true, true, Sound::Dirt),
        block!(9, "sage_ground", "sage_ground", true, true, Sound::Dirt),
        block!(10, "juniper_log", "juniper_bark", true, true, Sound::Wood),
        block!(
            11,
            "juniper_leaves",
            "juniper_needles",
            true,
            true,
            Sound::Wood
        ),
        block!(12, "plank", "weathered_planks", true, true, Sound::Wood),
        block!(13, "adobe", "adobe", true, true, Sound::Dirt),
        block!(14, "dark_stone", "dark_stone", true, true, Sound::Stone),
        block!(15, "water", "water", false, false, Sound::Water),
        block!(16, "field", "field_green", true, true, Sound::Dirt),
        block!(17, "tin", "rusty_tin", true, true, Sound::Metal),
        block!(18, "glass", "glass", true, false, Sound::Glass),
        block!(19, "lamp", "lamp_amber", true, true, Sound::Glass),
        block!(20, "road_dust", "road_dust", true, true, Sound::Sand),
        block!(
            21,
            "bleached_wood",
            "bleached_wood",
            true,
            true,
            Sound::Wood
        ),
        block!(
            22,
            "bleached_adobe",
            "bleached_adobe",
            true,
            true,
            Sound::Dirt
        ),
        block!(
            23,
            "weathered_stone",
            "weathered_stone",
            true,
            true,
            Sound::Stone
        ),
        // The general store's painted sign (D136, roadmap F1): the sign
        // board is six blocks wide, and the mesher repeats a tile once per
        // block, so the painted band is sliced six ways — one tile per
        // block of the board — and the band reads once, edge to edge. The
        // tiles are the hero overlay composited by asset-gen (`sign.rs`);
        // the blocks are how the boxes of the board wear them.
        block!(24, "store_sign_0", "store_sign_0", true, true, Sound::Wood),
        block!(25, "store_sign_1", "store_sign_1", true, true, Sound::Wood),
        block!(26, "store_sign_2", "store_sign_2", true, true, Sound::Wood),
        block!(27, "store_sign_3", "store_sign_3", true, true, Sound::Wood),
        block!(28, "store_sign_4", "store_sign_4", true, true, Sound::Wood),
        block!(29, "store_sign_5", "store_sign_5", true, true, Sound::Wood),
        // The town's ladder of standing (D141, roadmap F5): five struck town
        // badges, one per rank, and the blocks are how the town's standing
        // board wears them. The mesher repeats a tile once per block, so one
        // badge per box reads as one badge, not as a tile smeared over a face.
        block!(30, "rank_outlaw", "rank_outlaw", true, true, Sound::Wood),
        block!(31, "rank_suspect", "rank_suspect", true, true, Sound::Wood),
        block!(
            32,
            "rank_stranger",
            "rank_stranger",
            true,
            true,
            Sound::Wood
        ),
        block!(33, "rank_citizen", "rank_citizen", true, true, Sound::Wood),
        block!(34, "rank_friend", "rank_friend", true, true, Sound::Wood),
        // The saloon's back bar (D142, roadmap F6): the hero overlay behind
        // the bar — shelves, bottles, the mirror — sliced eight ways, one
        // tile per bay of the panel, and the blocks are how the panel's
        // boxes wear them. The mesher repeats a tile once per block, so one
        // bay per box reads as one bay, not as a tile smeared over a face.
        block!(35, "backbar_0", "backbar_0", true, true, Sound::Wood),
        block!(36, "backbar_1", "backbar_1", true, true, Sound::Wood),
        block!(37, "backbar_2", "backbar_2", true, true, Sound::Wood),
        block!(38, "backbar_3", "backbar_3", true, true, Sound::Wood),
        block!(39, "backbar_4", "backbar_4", true, true, Sound::Wood),
        block!(40, "backbar_5", "backbar_5", true, true, Sound::Wood),
        block!(41, "backbar_6", "backbar_6", true, true, Sound::Wood),
        block!(42, "backbar_7", "backbar_7", true, true, Sound::Wood),
        // The herd's brands (D143, roadmap F7): four ranch brands, sliced
        // from the committed generations and composited over the horse coat's
        // own tile. Their home is the decal the client composites onto the
        // herd ox's flank at the server's published brand; the blocks are how
        // a ranch would wear them in the world, the same grammar the standing
        // badges (D141) and the back bar (D142) landed with.
        block!(43, "brand_ring", "brand_ring", true, true, Sound::Wood),
        block!(44, "brand_bar", "brand_bar", true, true, Sound::Wood),
        block!(45, "brand_star", "brand_star", true, true, Sound::Wood),
        block!(46, "brand_cross", "brand_cross", true, true, Sound::Wood),
        // The drive's trail marker (D144, roadmap F8): a frontier post wearing
        // a painted bone blaze, laid out by the server as the drive's own
        // trail from the town's west gate into the open country. The blocks
        // are how the trail wears in the world — the same grammar the brands
        // (D143) and the standing badges (D141) landed with.
        block!(47, "trail_marker", "trail_marker", true, true, Sound::Wood),
    ]
}

/// The block table, built once.
pub fn blocks() -> &'static [BlockDef] {
    use std::sync::OnceLock;
    static TABLE: OnceLock<Vec<BlockDef>> = OnceLock::new();
    TABLE.get_or_init(block_table)
}

/// The definition of one block id. Unknown ids are air, which is the safe
/// answer: an unknown block must not become an invisible wall.
pub fn block_def(id: BlockId) -> &'static BlockDef {
    let table = blocks();
    table.get(id as usize).unwrap_or(&table[AIR as usize])
}

/// The id of a block by name. Panics on an unknown name: a typo in a
/// generator should fail loudly at the first call, not produce air.
pub fn block_id(name: &str) -> BlockId {
    blocks()
        .iter()
        .find(|b| b.name == name)
        .map(|b| b.id)
        .unwrap_or_else(|| panic!("unknown block name: {name}"))
}

pub fn is_solid(id: BlockId) -> bool {
    block_def(id).solid
}

pub fn is_opaque(id: BlockId) -> bool {
    block_def(id).opaque
}

/// The block table as the server sends it to the client (D24).
pub fn block_table_json() -> String {
    serde_json::to_string(&blocks()).expect("the block table serializes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_dense_and_in_order() {
        for (i, b) in blocks().iter().enumerate() {
            assert_eq!(b.id as usize, i, "block {} sits at index {}", b.name, i);
        }
    }

    #[test]
    fn air_is_zero_and_empty() {
        assert_eq!(AIR, 0);
        let air = block_def(AIR);
        assert!(!air.solid);
        assert!(!air.opaque);
        assert!(air.material.is_empty());
    }

    #[test]
    fn every_non_air_block_names_a_material() {
        for b in blocks().iter().skip(1) {
            assert!(!b.material.is_empty(), "{} has no material", b.name);
        }
    }

    #[test]
    fn an_unknown_id_is_air_not_a_wall() {
        assert_eq!(block_def(60_000).name, "air");
        assert!(!is_solid(60_000));
    }

    #[test]
    fn lookup_by_name_matches_the_table() {
        assert_eq!(block_id("cap_rock"), 4);
        assert_eq!(block_id("water"), 15);
    }

    #[test]
    fn water_is_not_solid_but_glass_is() {
        assert!(!is_solid(block_id("water")));
        assert!(is_solid(block_id("glass")));
        assert!(!is_opaque(block_id("glass")));
    }

    #[test]
    fn the_table_serializes_and_round_trips() {
        let json = block_table_json();
        let back: Vec<BlockDef> = serde_json::from_str(&json).expect("parses");
        assert_eq!(back.len(), blocks().len());
        assert_eq!(back[4].name, "cap_rock");
    }
}
