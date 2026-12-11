//! The atlas: every material's tiles, packed with a gutter, plus the
//! manifest that says where each one is.
//!
//! **The gutter is not decoration (D41).** The client samples the atlas
//! linearly, so without a gutter every texture edge takes a half-pixel of the
//! tile next door and the seam shimmers as the camera moves. Each tile
//! therefore carries a two-pixel border of *its own* edge pixels, and the
//! manifest's rectangle is the **inner** one — the gutter is deliberately
//! left out of the texture coordinates.

use sha2::{Digest, Sha256};
use westworld_core::atlas::{AtlasManifest, MaterialTiles, Tile};

use crate::backbar;
use crate::brands;
use crate::drive;
use crate::icons;
use crate::materials::{paint, MATERIALS, TILE, VARIANTS};
use crate::sign;
use crate::standing;

/// The atlas is a 512x512 image.
pub const ATLAS: usize = 512;
/// The gutter around each tile, in pixels.
pub const GUTTER: usize = 2;
/// The pitch of the grid: a tile plus its gutter on both sides.
pub const CELL: usize = TILE + GUTTER * 2;
/// How many cells fit along one edge.
pub const GRID: usize = ATLAS / CELL;

/// The built atlas: pixels plus the manifest that describes them.
pub struct Atlas {
    /// RGBA, row-major from the top.
    pub pixels: Vec<u8>,
    pub manifest: AtlasManifest,
}

impl Atlas {
    /// Build the whole atlas.
    pub fn build() -> Self {
        let mut pixels = vec![0u8; ATLAS * ATLAS * 4];
        let mut materials = Vec::new();

        let mut slot = 0usize;
        for m in MATERIALS.iter() {
            let mut tiles = Vec::new();
            for variant in 0..VARIANTS {
                let (cx, cy) = (slot % GRID, slot / GRID);
                let inner_x = cx * CELL + GUTTER;
                let inner_y = cy * CELL + GUTTER;
                let tile = paint(m, variant);
                blit_with_gutter(&mut pixels, inner_x, inner_y, &tile);
                tiles.push(Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                });
                slot += 1;
            }
            materials.push(MaterialTiles {
                name: m.name.to_string(),
                allows_green: m.allows_green,
                tiles,
            });
        }

        // The hero overlay (D136, roadmap F1): the general store's painted
        // sign, composited over the generated base by `sign.rs` and measured
        // by `check_atlas` like every other tile. One tile per slice — the
        // mesher repeats a tile once per block, so a six-block board wears
        // six slices and the band reads once.
        for (i, tile_px) in sign::sign_tiles().iter().enumerate() {
            let (cx, cy) = (slot % GRID, slot / GRID);
            let inner_x = cx * CELL + GUTTER;
            let inner_y = cy * CELL + GUTTER;
            blit_with_gutter(&mut pixels, inner_x, inner_y, tile_px);
            materials.push(MaterialTiles {
                name: format!("store_sign_{i}"),
                allows_green: false,
                tiles: vec![Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                }],
            });
            slot += 1;
        }

        // The posting icons (D137, roadmap F2): a seal per posting kind and
        // an icon per objective kind, sliced from the committed overlay
        // sheets by `icons.rs` and measured by `check_atlas` like every
        // other tile. These are UI tiles — the board's cards wear them —
        // and no block references them.
        for (i, tile_px) in icons::icon_tiles().iter().enumerate() {
            let (cx, cy) = (slot % GRID, slot / GRID);
            let inner_x = cx * CELL + GUTTER;
            let inner_y = cy * CELL + GUTTER;
            blit_with_gutter(&mut pixels, inner_x, inner_y, tile_px);
            materials.push(MaterialTiles {
                name: icons::ICON_NAMES[i].to_string(),
                allows_green: false,
                tiles: vec![Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                }],
            });
            slot += 1;
        }

        // The ladder of standing (D141, roadmap F5): one tile per rank, sliced
        // from the five committed whole-frame generations by `standing.rs` and
        // measured by `check_atlas` like every other tile. The town's own board
        // wears them as blocks, and the panel resolves a standing through the
        // same manifest.
        for (i, tile_px) in standing::standing_tiles().iter().enumerate() {
            let (cx, cy) = (slot % GRID, slot / GRID);
            let inner_x = cx * CELL + GUTTER;
            let inner_y = cy * CELL + GUTTER;
            blit_with_gutter(&mut pixels, inner_x, inner_y, tile_px);
            materials.push(MaterialTiles {
                name: standing::STANDING[i].0.to_string(),
                allows_green: false,
                tiles: vec![Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                }],
            });
            slot += 1;
        }

        // The saloon's back bar (D142, roadmap F6): one tile per bay of the
        // panel behind the bar, sliced from the committed whole-frame
        // generation by `backbar.rs` and measured by `check_atlas` like every
        // other tile. The town's own saloon wears them as blocks.
        for (i, tile_px) in backbar::backbar_tiles().iter().enumerate() {
            let (cx, cy) = (slot % GRID, slot / GRID);
            let inner_x = cx * CELL + GUTTER;
            let inner_y = cy * CELL + GUTTER;
            blit_with_gutter(&mut pixels, inner_x, inner_y, tile_px);
            materials.push(MaterialTiles {
                name: format!("backbar_{i}"),
                allows_green: false,
                tiles: vec![Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                }],
            });
            slot += 1;
        }

        // The herd's brands (D143, roadmap F7): one tile per brand, sliced
        // from the four committed whole-frame generations by `brands.rs` and
        // composited over the horse coat's own tile, so the decal the server's
        // herd wears reads as the coat with a brand burned into it. Measured
        // by `check_atlas` like every other tile.
        for (name, tile_px) in brands::BRANDS.iter().zip(brands::brand_tiles()) {
            let (cx, cy) = (slot % GRID, slot / GRID);
            let inner_x = cx * CELL + GUTTER;
            let inner_y = cy * CELL + GUTTER;
            blit_with_gutter(&mut pixels, inner_x, inner_y, &tile_px);
            materials.push(MaterialTiles {
                name: name.0.to_string(),
                allows_green: false,
                tiles: vec![Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                }],
            });
            slot += 1;
        }

        // The drive's tiles (D144, roadmap F8): the trail marker — frontier
        // boards wearing a painted bone blaze — and the dust puff, the one
        // tile in the atlas that carries an alpha shape, so the client's
        // drive dust is a puff and not a card. Both are painted by
        // `drive.rs`, measured by its own tests, and packed like every
        // other tile.
        for (name, tile_px) in drive::tiles() {
            let (cx, cy) = (slot % GRID, slot / GRID);
            let inner_x = cx * CELL + GUTTER;
            let inner_y = cy * CELL + GUTTER;
            blit_with_gutter(&mut pixels, inner_x, inner_y, &tile_px);
            materials.push(MaterialTiles {
                name: name.to_string(),
                allows_green: false,
                tiles: vec![Tile {
                    index: slot as u32,
                    x: inner_x as u32,
                    y: inner_y as u32,
                    w: TILE as u32,
                    h: TILE as u32,
                }],
            });
            slot += 1;
        }

        let manifest = AtlasManifest {
            width: ATLAS as u32,
            height: ATLAS as u32,
            tile_size: TILE as u32,
            gutter: GUTTER as u32,
            materials,
        };
        Self { pixels, manifest }
    }

    /// The pixels of one tile, inner rectangle only.
    pub fn tile_pixels(&self, tile: &Tile) -> Vec<u8> {
        let mut out = Vec::with_capacity((tile.w * tile.h * 4) as usize);
        for y in 0..tile.h {
            let row = (tile.y + y) as usize;
            let start = (row * ATLAS + tile.x as usize) * 4;
            out.extend_from_slice(&self.pixels[start..start + (tile.w as usize) * 4]);
        }
        out
    }

    /// The atlas as a PNG.
    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, ATLAS as u32, ATLAS as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("png header");
            writer
                .write_image_data(&self.pixels)
                .expect("png image data");
        }
        out
    }

    /// The manifest as JSON.
    pub fn manifest_json(&self) -> String {
        serde_json::to_string_pretty(&self.manifest).expect("the manifest serializes")
    }

    /// A SHA256 of the PNG, used to prove the generator is deterministic.
    pub fn sha256(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.png());
        format!("{:x}", hasher.finalize())
    }

    /// How many tiles the atlas holds.
    pub fn tile_count(&self) -> usize {
        self.manifest.materials.iter().map(|m| m.tiles.len()).sum()
    }
}

/// Write a tile into the atlas and give it a gutter of its own edge pixels.
fn blit_with_gutter(atlas: &mut [u8], inner_x: usize, inner_y: usize, tile: &[u8]) {
    for cy in 0..CELL {
        for cx in 0..CELL {
            // Clamp into the inner rectangle: the gutter repeats the tile's
            // own edge, so a linear sample at the edge reads the tile's own
            // colour and never its neighbour's.
            let sx = (cx as isize - GUTTER as isize).clamp(0, TILE as isize - 1) as usize;
            let sy = (cy as isize - GUTTER as isize).clamp(0, TILE as isize - 1) as usize;
            let src = (sy * TILE + sx) * 4;
            let dst = ((inner_y + cy - GUTTER) * ATLAS + (inner_x + cx - GUTTER)) * 4;
            atlas[dst..dst + 4].copy_from_slice(&tile[src..src + 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_atlas_holds_every_tile() {
        let atlas = Atlas::build();
        assert_eq!(
            atlas.tile_count(),
            MATERIALS.len() * VARIANTS as usize
                + sign::SLICES
                + icons::COUNT
                + standing::COUNT
                + backbar::SLICES
                + brands::COUNT
                + drive::COUNT
        );
        assert_eq!(atlas.tile_count(), 152);
    }

    #[test]
    fn every_tile_fits_inside_the_atlas() {
        let atlas = Atlas::build();
        for m in &atlas.manifest.materials {
            for t in &m.tiles {
                assert!(t.x as usize + t.w as usize <= ATLAS);
                assert!(t.y as usize + t.h as usize <= ATLAS);
                assert_eq!(t.w as usize, TILE);
                assert_eq!(t.h as usize, TILE);
            }
        }
    }

    #[test]
    fn the_manifest_rectangle_leaves_the_gutter_out() {
        // D41: the texture coordinates must not include the gutter.
        let atlas = Atlas::build();
        for m in &atlas.manifest.materials {
            for t in &m.tiles {
                assert_eq!((t.x as usize) % CELL, GUTTER);
                assert_eq!((t.y as usize) % CELL, GUTTER);
            }
        }
    }

    #[test]
    fn the_gutter_is_the_tiles_own_edge() {
        let atlas = Atlas::build();
        let t = atlas.manifest.materials[0].tiles[0];
        let inner = atlas.tile_pixels(&t);
        // The pixel just outside the inner rectangle, to the left, is the
        // tile's own first column.
        let outside = ((t.y as usize + 1) * ATLAS + (t.x as usize - 1)) * 4;
        let edge = TILE * 4;
        assert_eq!(
            &atlas.pixels[outside..outside + 4],
            &inner[edge..edge + 4],
            "the gutter is not the tile's own edge"
        );
    }

    #[test]
    fn the_empty_cells_are_transparent() {
        // A tile index past the last material samples nothing and renders
        // black — so the unused cells must be visibly empty, and the client
        // must never ask for them.
        let atlas = Atlas::build();
        let used = atlas.tile_count();
        let (cx, cy) = (used % GRID, used / GRID);
        let x = cx * CELL + GUTTER + 4;
        let y = cy * CELL + GUTTER + 4;
        let i = (y * ATLAS + x) * 4;
        assert_eq!(atlas.pixels[i + 3], 0, "an unused cell is not empty");
    }

    #[test]
    fn the_atlas_is_deterministic() {
        assert_eq!(Atlas::build().sha256(), Atlas::build().sha256());
    }

    #[test]
    fn the_png_is_a_png() {
        let png = Atlas::build().png();
        assert_eq!(
            &png[0..8],
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
        );
    }

    #[test]
    fn the_manifest_names_every_material() {
        let atlas = Atlas::build();
        for m in MATERIALS.iter() {
            let entry = atlas
                .manifest
                .material(m.name)
                .unwrap_or_else(|| panic!("{} is not in the manifest", m.name));
            assert_eq!(entry.tiles.len(), VARIANTS as usize);
            assert_eq!(entry.allows_green, m.allows_green);
        }
    }
}
