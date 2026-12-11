//! The atlas manifest: which rectangle of the atlas belongs to which
//! material.
//!
//! The manifest is the contract between the asset pipeline and the game
//! (D18). The game never hardcodes a tile index; it asks the manifest.
//!
//! **Coordinates are measured from the top of the atlas**, and the atlas is
//! uploaded without a flip, so the client's texture coordinates must not be
//! flipped either — doing both samples the wrong half of the atlas and the
//! world renders black (the trap recorded in `docs/SPEC.md` § 7).
//!
//! The rectangle in the manifest is the **inner** one: every tile carries a
//! gutter of its own edge pixels, and the gutter is deliberately left out of
//! the texture coordinates, so a linear sampler at a tile's edge reads the
//! tile's own colour and never its neighbour's (D41).

use serde::{Deserialize, Serialize};

/// The drive's dust puff (D144, roadmap F8): the atlas's one tile that
/// carries an alpha shape — solid at the heart, gone at the rim — and the
/// only material in the atlas the client draws with blending. Named here
/// because the client's dust module resolves it through the manifest the
/// way every other surface does (D18).
pub const MATERIAL_DUST_PUFF: &str = "dust_puff";
/// The drive's trail marker (D144, roadmap F8): frontier boards wearing a
/// painted bone blaze. Named here the same way: the server lays the trail
/// with it, and the block table carries it by name.
pub const MATERIAL_TRAIL_MARKER: &str = "trail_marker";

/// One tile's inner rectangle, in atlas pixels, origin at the top-left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tile {
    /// The slot in the atlas grid, row-major from the top-left.
    pub index: u32,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Every tile of one material. A material carries several variants and the
/// game picks between them by hashing the block's world position, so a cliff
/// face is not a wall of identical pictures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialTiles {
    pub name: String,
    /// May this material carry saturated green? The art direction reserves
    /// green for water, irrigation and cultivation (rule 1), so a material
    /// has to say so explicitly and the checks enforce it.
    pub allows_green: bool,
    pub tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtlasManifest {
    pub width: u32,
    pub height: u32,
    pub tile_size: u32,
    /// The width in pixels of each tile's own-edge gutter.
    pub gutter: u32,
    pub materials: Vec<MaterialTiles>,
}

impl AtlasManifest {
    /// The tiles of a material, or `None` when the manifest does not know it.
    pub fn material(&self, name: &str) -> Option<&MaterialTiles> {
        self.materials.iter().find(|m| m.name == name)
    }

    /// The tile a block at this world position shows.
    ///
    /// The variant is a hash of the position, so the same block always shows
    /// the same picture and neighbouring blocks differ.
    pub fn tile_at(&self, material: &str, x: i32, y: i32, z: i32) -> Option<Tile> {
        let m = self.material(material)?;
        if m.tiles.is_empty() {
            return None;
        }
        let h = position_hash(x, y, z);
        Some(m.tiles[(h % m.tiles.len() as u64) as usize])
    }
}

/// The position hash the variant choice uses. It is deliberately cheap and
/// deliberately not the world generator's stream: the variant is a
/// presentation choice, and a change to the terrain must not repaint every
/// surface in the world.
pub fn position_hash(x: i32, y: i32, z: i32) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for v in [x as i64, y as i64, z as i64] {
        for b in v.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01B3);
        }
    }
    h ^ (h >> 29)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> AtlasManifest {
        AtlasManifest {
            width: 512,
            height: 512,
            tile_size: 32,
            gutter: 2,
            materials: vec![MaterialTiles {
                name: "cap_rock".into(),
                allows_green: false,
                tiles: (0..4)
                    .map(|i| Tile {
                        index: i,
                        x: i * 32 + 2,
                        y: 2,
                        w: 28,
                        h: 28,
                    })
                    .collect(),
            }],
        }
    }

    #[test]
    fn the_variant_is_stable_for_a_position() {
        let m = manifest();
        assert_eq!(
            m.tile_at("cap_rock", 3, 9, -4),
            m.tile_at("cap_rock", 3, 9, -4)
        );
    }

    #[test]
    fn neighbouring_positions_are_not_all_the_same_tile() {
        let m = manifest();
        let mut seen = std::collections::HashSet::new();
        for x in 0..32 {
            for z in 0..32 {
                seen.insert(m.tile_at("cap_rock", x, 64, z).unwrap().index);
            }
        }
        assert!(seen.len() > 1, "the variant hash collapsed to one tile");
    }

    #[test]
    fn an_unknown_material_has_no_tile() {
        assert!(manifest().tile_at("no_such_material", 0, 0, 0).is_none());
    }

    #[test]
    fn the_position_hash_spreads() {
        let a = position_hash(0, 0, 0);
        let b = position_hash(1, 0, 0);
        let c = position_hash(0, 0, 1);
        assert_ne!(a, b);
        assert_ne!(a, c);
    }
}
