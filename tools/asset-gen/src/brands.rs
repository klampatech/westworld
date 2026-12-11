//! The herd's brands (D143, roadmap F7).
//!
//! F7's art half is "the branding iron, the brand mark, the cattleman's hat".
//! This is the brand mark: four classic ranch brands, committed as whole-frame
//! generations under `assets/overlays/` and sliced here into atlas tiles by
//! the same content crop [`crate::standing`] uses for the badges — inverted,
//! because a badge is bright metal struck ON a plank while a brand is dark
//! char burned INTO a hide.
//!
//! # Why the composite is the coat, not the hide
//!
//! The brand's home in the game is the herd ox's own flank: the decal that
//! wears the tile is composited onto the animal at the server's published
//! position, and the barrel around it wears the `horse_coat` tile. A tile
//! whose background were the generation's own mottled hide would sit on the
//! barrel as a square of a different brown — a patch, not a brand. So the
//! symbol is what is taken from the generation, and the background is the
//! `horse_coat` tile's own pixels: every pixel that is not char keeps the
//! coat's grain exactly, and the char blends in by ink amount. The patch
//! therefore reads as the coat with a brand burned into it, from any distance,
//! and the same tile worn as a block reads as a branded hide.
//!
//! # The names are the contract
//!
//! `brand_<symbol>`. The decal GLBs' materials wear these names and the
//! client's `atlas_material()` passes them through unchanged, the same way
//! `rank_<standing>` (D141) and `poster_<kind>` (D138) resolve. The blocks
//! are how a ranch would wear them in the world.

use crate::icons::decode;
use crate::materials::{paint, MATERIALS, TILE};

/// The committed overlays, in brand order.
pub const BRANDS: [(&str, &str); 4] = [
    ("brand_ring", "assets/overlays/brand-ring.png"),
    ("brand_bar", "assets/overlays/brand-bar.png"),
    ("brand_star", "assets/overlays/brand-star.png"),
    ("brand_cross", "assets/overlays/brand-cross.png"),
];

/// How many brand tiles the atlas carries.
pub const COUNT: usize = BRANDS.len();

/// How far below the hide a pixel must be to count as char. Measured off the
/// committed rolls, not guessed: the hide's own median luminance runs 110 to
/// 150 with mottling and scratches a few tens of points dark, while the char
/// sits near black — a 55-point gap holds the char and leaves the mottling
/// out, the same reasoning the badge's delta was measured with (D141).
const CHAR_DELTA: f64 = 55.0;
/// The search window. The brand is burned in the middle of the hide and the
/// hide's mottling runs to the edges, so the search is restricted to the
/// central 90% — wide enough to hold the symbol at its measured fill, narrow
/// enough to leave the frame's edge grain out of the box.
const WINDOW: f64 = 0.90;
/// The hide margin kept around the symbol once its box is found. A brand
/// cropped to its char is a brand with no edge; the margin is the hide the
/// fire radiated into.
const MARGIN: f64 = 0.10;

/// The four brands' tiles, in [`BRANDS`] order.
pub fn brand_tiles() -> Vec<Vec<u8>> {
    // The atlas counts the brands by `COUNT`; this keeps the two from
    // disagreeing in a build that never runs the tests.
    debug_assert_eq!(BRANDS.len(), COUNT);
    let base = coat_tile();
    BRANDS
        .iter()
        .map(|(_, rel)| char_tile(&decode(rel), &base))
        .collect()
}

/// One burned brand, isolated from the hide it was burned into and composited
/// over the coat the decal will sit on.
fn char_tile(img: &crate::icons::Img, base: &[u8]) -> Vec<u8> {
    let lum = |p: &[u8; 3]| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
    let at = |x: usize, y: usize| -> &[u8; 3] { &img.px[y * img.w + x] };

    // The hide's own tone, from a border ring four pixels deep.
    let (w, h) = (img.w, img.h);
    let mut bg_sum = 0.0f64;
    let mut bg_n = 0usize;
    for y in 0..h {
        for x in 0..w {
            if x < 4 || y < 4 || x >= w - 4 || y >= h - 4 {
                bg_sum += lum(at(x, y));
                bg_n += 1;
            }
        }
    }
    let bg = bg_sum / bg_n.max(1) as f64;

    // The char's box, inside the central window: a pixel counts when it is
    // really dark rather than merely mottled.
    let (x0, y0) = (
        ((w as f64 * (1.0 - WINDOW) / 2.0).floor()) as usize,
        ((h as f64 * (1.0 - WINDOW) / 2.0).floor()) as usize,
    );
    let (x1, y1) = (
        (w as f64 * (1.0 + WINDOW) / 2.0).ceil() as usize,
        (h as f64 * (1.0 + WINDOW) / 2.0).ceil() as usize,
    );
    let mut min_x = x1;
    let mut min_y = y1;
    let mut max_x = x0;
    let mut max_y = y0;
    for y in y0..y1 {
        for x in x0..x1 {
            if bg - lum(at(x, y)) > CHAR_DELTA {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    assert!(
        max_x >= min_x && max_y >= min_y,
        "a brand holds no char — the overlay is wrong"
    );

    // Square about the symbol's own centre, with the hide's margin kept.
    let box_side = (max_x - min_x + 1).max(max_y - min_y + 1) as f64;
    let side = ((box_side * (1.0 + MARGIN)).round() as usize).min(w.min(h));
    let cx = (min_x + max_x) / 2;
    let cy = (min_y + max_y) / 2;
    let sx = cx.saturating_sub(side / 2).min(w - side);
    let sy = cy.saturating_sub(side / 2).min(h - side);

    // Box-average down to one tile, the straddle rule sign.rs established.
    let mut crop = vec![0u8; TILE * TILE * 3];
    for dy in 0..TILE {
        for dx in 0..TILE {
            let ix0 = (dx as f64 * side as f64 / TILE as f64).floor() as usize;
            let ix1 = (((dx + 1) as f64 * side as f64 / TILE as f64).ceil() as usize).min(side);
            let iy0 = (dy as f64 * side as f64 / TILE as f64).floor() as usize;
            let iy1 = (((dy + 1) as f64 * side as f64 / TILE as f64).ceil() as usize).min(side);
            let mut acc = [0.0f64; 3];
            let mut n = 0usize;
            for yy in iy0..iy1 {
                for xx in ix0..ix1 {
                    let p = at(sx + xx, sy + yy);
                    for k in 0..3 {
                        acc[k] += p[k] as f64;
                    }
                    n += 1;
                }
            }
            let i = (dy * TILE + dx) * 3;
            for k in 0..3 {
                crop[i + k] = (acc[k] / n.max(1) as f64).clamp(0.0, 255.0) as u8;
            }
        }
    }

    // The crop's own tone range: the hide it was burned into (its border
    // ring) and the deepest char in it. Ink is the linear ramp between the
    // two, so the halo and the feathered edges of the burn survive as
    // partial ink instead of dying at a threshold.
    let crop_lum = |i: usize| {
        0.2126 * crop[i] as f64 + 0.7152 * crop[i + 1] as f64 + 0.0722 * crop[i + 2] as f64
    };
    let mut ring_sum = 0.0f64;
    let mut ring_n = 0usize;
    let mut darkest = f64::MAX;
    for y in 0..TILE {
        for x in 0..TILE {
            let i = (y * TILE + x) * 3;
            let l = crop_lum(i);
            darkest = darkest.min(l);
            if x < 2 || y < 2 || x >= TILE - 2 || y >= TILE - 2 {
                ring_sum += l;
                ring_n += 1;
            }
        }
    }
    let crop_bg = ring_sum / ring_n.max(1) as f64;
    let span = (crop_bg - darkest).max(1.0);

    // The composite: the coat's own pixels under the char's ink.
    let mut out = vec![0u8; TILE * TILE * 4];
    for i in 0..TILE * TILE {
        let ink = ((crop_bg - crop_lum(i * 3)) / span).clamp(0.0, 1.0);
        for k in 0..3 {
            let v = base[i * 4 + k] as f64 * (1.0 - ink) + crop[i * 3 + k] as f64 * ink;
            out[i * 4 + k] = v.clamp(0.0, 255.0) as u8;
        }
        out[i * 4 + 3] = 255;
    }
    out
}

/// The generated base the brands composite over: the `horse_coat` tile the
/// herd ox's barrel wears, so the decal's background IS the coat's grain.
fn coat_tile() -> Vec<u8> {
    MATERIALS
        .iter()
        .find(|m| m.name == "horse_coat")
        .map(|m| paint(m, 0))
        .expect("the horse coat the herd wears is in the palette")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::materials::TILE;

    #[test]
    fn the_herd_is_four_tiles_of_the_right_size() {
        let tiles = brand_tiles();
        assert_eq!(tiles.len(), COUNT);
        for t in &tiles {
            assert_eq!(t.len(), TILE * TILE * 4);
        }
    }

    #[test]
    fn every_brand_is_distinctive() {
        // Four brands that came out identical would read as one symbol worn
        // four ways, and the herd would say nothing.
        let mut hashes = std::collections::HashSet::new();
        for t in brand_tiles() {
            assert!(hashes.insert(t), "two brands are identical");
        }
    }

    #[test]
    fn no_brand_is_flat() {
        // The rule checks proper run on the composite in `check_atlas`; this
        // is the early warning that an overlay slice is wrong.
        for t in brand_tiles() {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
            assert!(mean > 20.0, "a brand tile is not black");
            assert!(
                var.sqrt() / mean > 0.035,
                "a brand tile is flat — the crop missed the char"
            );
        }
    }

    #[test]
    fn the_symbol_fills_its_tile() {
        // The defect the contact sheet showed on the badges (D141): a tile of
        // background with the symbol sitting small in the middle of it. The
        // crop squares about the char's own centre, so the char has to reach
        // most of the tile or the flank will wear a smudge.
        for t in brand_tiles() {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let dark = lum.iter().filter(|l| **l < mean - 40.0).count();
            // The bar is a thin stroke and the ring is hollow, so the floor is
            // a smudge's floor, not a fill's: a crop that missed the char
            // leaves a near-uniform tile, and this catches that.
            assert!(
                dark > lum.len() / 40,
                "a brand's char fills too little of its tile: {dark} dark pixels"
            );
        }
    }

    #[test]
    fn the_composites_keep_the_coats_own_background() {
        // The whole point of the composite: every pixel that is not char is
        // the horse coat's own pixel, so the decal on the flank reads as the
        // coat with a brand burned into it and not as a square patch of a
        // different brown. The border ring is hide-margin by construction, so
        // it must be pure coat.
        let base = coat_tile();
        for t in brand_tiles() {
            let mut sum = 0i64;
            let mut n = 0i64;
            let mut worst = 0i64;
            for (x, y) in (0..TILE)
                .flat_map(|y| (0..TILE).map(move |x| (x, y)))
                .filter(|(x, y)| *x < 2 || *y < 2 || *x >= TILE - 2 || *y >= TILE - 2)
            {
                let i = (y * TILE + x) * 4;
                for k in 0..3 {
                    let d = (t[i + k] as i64 - base[i + k] as i64).abs();
                    sum += d;
                    worst = worst.max(d);
                    n += 1;
                }
            }
            // The hide's own mottling grazes the margin's edge, so the bound
            // is the mean's, with a single-pixel ceiling: the border is the
            // coat with a breath of hide on it, never a patch of a different
            // brown.
            assert!(
                sum / n <= 8,
                "a brand tile's border drifts from the coat by {} on average",
                sum / n
            );
            assert!(
                worst <= 32,
                "a brand tile's border drifts by {worst} at one pixel"
            );
        }
    }
}
