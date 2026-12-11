//! The drive's tiles (D144, roadmap F8): the trail marker and the dust puff.
//!
//! Two tiles, both painted here — no generation, no overlay — because both
//! are the country's own grammar rather than a picture of a thing:
//!
//! - **The trail marker** is a weathered plank post wearing a painted drive
//!   blaze: a pale bone diagonal stroke, chipped by the same noise that eats
//!   the paint everywhere else in this atlas, over the frontier boards the
//!   town's own joinery is cut from. The blaze stays inside the tile, so one
//!   marker block wears one stroke and the strokes of two neighbours never
//!   meet at a seam.
//! - **The dust puff** is the only tile in the atlas that carries an alpha
//!   shape: a soft irregular blob of road dust, opaque at the heart and
//!   gone at the rim, which is what lets the client's drive dust be a puff
//!   and not a card. Its colour is the road's own `road_dust`, modulated by
//!   the tile's noise so the puff is not a flat field.
//!
//! Both are deterministic: the same seed always paints the same pixels.

use crate::materials::{material, paint, TILE};
use crate::noise::tile_fbm;

/// The trail marker's material name in the manifest.
pub const TRAIL: &str = "trail_marker";
/// The dust puff's material name in the manifest.
pub const DUST: &str = "dust_puff";
/// How many tiles this module adds to the atlas.
pub const COUNT: usize = 2;

/// The drive blaze's own colours: the pale bone of the cap rock (the
/// atlas's palest tile — a stroke that reads against any board) and the
/// canyon's rust, bled under it as an old coat under a fresh one.
const BONE: [f64; 3] = [230.0 / 255.0, 192.0 / 255.0, 138.0 / 255.0];
const RUST: [f64; 3] = [181.0 / 255.0, 80.0 / 255.0, 43.0 / 255.0];
/// The dust puff's colour: the road's own dust (D25's `road_dust`).
const DUST_COLOUR: [f64; 3] = [220.0 / 255.0, 192.0 / 255.0, 154.0 / 255.0];

/// The drive's tiles, in atlas order: the trail marker and the dust puff.
/// This is the one place the module says how many tiles it adds, so the
/// atlas's own count and this module's count cannot drift apart.
pub fn tiles() -> Vec<(&'static str, Vec<u8>)> {
    let mut out = Vec::with_capacity(COUNT);
    out.push((TRAIL, trail_marker_tile()));
    out.push((DUST, dust_puff_tile()));
    out
}

/// Paint one tile of the trail marker: frontier boards with a painted
/// diagonal blaze over them.
pub fn trail_marker_tile() -> Vec<u8> {
    // The base is the town's own board, variant 0 — one structural grammar,
    // the same boards the boardwalks are cut from, so the marker reads as
    // country joinery and not as a foreign object dropped on it.
    let planks = material(TRAIL_BASE).expect("the trail marker's base board");
    let mut out = paint(planks, 0);
    let seed = 0x7B_1A11 ^ 0x4E0B;
    for py in 0..TILE {
        for px in 0..TILE {
            let u = (px as f64 + 0.5) / TILE as f64;
            let v = (py as f64 + 0.5) / TILE as f64;
            // The stroke: a diagonal from the lower left to the upper right,
            // kept inside the tile so one block wears one stroke. Distance to
            // the line u - v = 0 in the tile's own units.
            let d = ((u - v).abs() - 0.06).max(0.0);
            // The edge is eaten by the same noise that eats paint everywhere:
            // the stroke is not a printed band, it is a hand's stroke with
            // chips in it.
            let eat = tile_fbm(seed, u * 3.0, v * 3.0, 6, 6, 3);
            let half = 0.105 + 0.022 * eat;
            if d > half {
                continue; // off the stroke
            }
            // The chip: where the noise is low the paint is gone and the
            // board shows through.
            let chip = (tile_fbm(seed ^ 0x5151, u * 5.0, v * 5.0, 6, 6, 2) + 1.0) / 2.0;
            if chip < 0.40 {
                continue;
            }
            let i = (py * TILE + px) * 4;
            // The stroke is bone over rust: the rust bled out at the stroke's
            // own edge, a shade wider, so the stroke has an old coat under
            // its fresh one — but the heart of the stroke stays bone, or the
            // marker reads as a rust stain and not as a painted blaze.
            let edge = d > half - 0.055 && d < half + 0.045;
            let c = if edge && chip < 0.55 { RUST } else { BONE };
            // The paint presses unevenly: a hand does not hold steady.
            let press =
                0.82 + 0.36 * (tile_fbm(seed ^ 0xA11CE, u * 2.0, v * 2.0, 3, 3, 2) + 1.0) / 2.0;
            // And the paint goes ON the boards, not over them: the board's
            // own grain and its gaps show through the stroke, shaded by the
            // board's own luminance. A flat band of bone would be a printed
            // stripe — rule 2's own failure, and the structure floor measures
            // exactly that.
            let board_lum = (out[i] as f64 + out[i + 1] as f64 + out[i + 2] as f64) / 3.0 / 255.0;
            let show_through = (0.55 + 1.10 * board_lum).clamp(0.55, 1.12);
            for k in 0..3 {
                out[i + k] = (c[k] * press * show_through * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Paint the dust puff: a soft irregular blob of road dust, opaque at the
/// heart and gone at the rim. The alpha shape is the tile's whole purpose —
/// it is what lets the client's drive dust be a puff and not a card.
pub fn dust_puff_tile() -> Vec<u8> {
    let seed = 0xD057 ^ 0x4E0B;
    let mut out = vec![0u8; TILE * TILE * 4];
    for py in 0..TILE {
        for px in 0..TILE {
            let u = (px as f64 + 0.5) / TILE as f64;
            let v = (py as f64 + 0.5) / TILE as f64;
            let i = (py * TILE + px) * 4;
            // The heart: the main blob, plus two smaller ones pulled off
            // centre, so the puff is irregular and not a printed disc.
            let mut a = blob(u, v, 0.50, 0.50, 0.30);
            a = a.max(blob(u, v, 0.36, 0.60, 0.16));
            a = a.max(blob(u, v, 0.63, 0.40, 0.14));
            // The rim is torn by noise: a dust puff is not a circle.
            let tear = (tile_fbm(seed, u * 4.0, v * 4.0, 8, 8, 3) + 1.0) / 2.0;
            a *= 0.85 + 0.30 * tear;
            let a = a.clamp(0.0, 1.0);
            if a < 0.02 {
                continue; // fully transparent: leave the zeroed pixel
            }
            // The colour is the road's own dust, modulated by the tile's
            // noise so the puff is not a flat field.
            let modu =
                0.82 + 0.36 * (tile_fbm(seed ^ 0x0A57, u * 3.0, v * 3.0, 6, 6, 2) + 1.0) / 2.0;
            for k in 0..3 {
                out[i + k] = (DUST_COLOUR[k] * modu * 255.0).clamp(0.0, 255.0) as u8;
            }
            out[i + 3] = (a * 255.0) as u8;
        }
    }
    out
}

/// One soft blob: 1 at the heart, 0 outside `radius`, smooth in between.
fn blob(u: f64, v: f64, cu: f64, cv: f64, radius: f64) -> f64 {
    let d = (((u - cu) * (u - cu)) + ((v - cv) * (v - cv))).sqrt();
    let t = (radius - d) / (radius * 0.55);
    t.clamp(0.0, 1.0) * t.clamp(0.0, 1.0) * (3.0 - 2.0 * t.clamp(0.0, 1.0))
}

/// The base board the trail marker is cut from. Not a material of its own —
/// the marker wears the town's own frontier boards.
const TRAIL_BASE: &str = "weathered_planks";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trail_marker_is_boards_with_a_bone_blaze_on_them() {
        let tile = trail_marker_tile();
        assert_eq!(tile.len(), TILE * TILE * 4);
        // The stroke crosses the middle of the tile: the patch around the
        // diagonal is far brighter than a corner of plain board. Measured as
        // a patch, not one pixel — the chips are noise, and a single pixel
        // can land in one.
        let lum = |x: usize, y: usize| -> f64 {
            let i = (y * TILE + x) * 4;
            (tile[i] as f64 + tile[i + 1] as f64 + tile[i + 2] as f64) / 3.0 / 255.0
        };
        // The stroke's own core: the pixels within two of the diagonal.
        let mut s = 0.0;
        let mut n = 0usize;
        for y in 8..25 {
            for x in 8..25 {
                if (x as i64 - y as i64).abs() <= 2 {
                    s += lum(x, y);
                    n += 1;
                }
            }
        }
        let centre = s / n as f64;
        let corner = {
            let mut s = 0.0;
            let mut n = 0usize;
            for y in 24..31 {
                for x in 1..8 {
                    s += lum(x, y);
                    n += 1;
                }
            }
            s / n as f64
        };
        assert!(
            centre > corner + 0.10,
            "the blaze does not read against the board: {centre} vs {corner}"
        );
        // And the blaze is bone, not just bright: its red leads its blue.
        let mut red_above_blue = 0;
        let mut lit = 0;
        for y in 12..21 {
            for x in 12..21 {
                let i = (y * TILE + x) * 4;
                if tile[i + 3] > 0 && lum(x, y) > 0.55 {
                    lit += 1;
                    if tile[i] as f64 > tile[i + 2] as f64 {
                        red_above_blue += 1;
                    }
                }
            }
        }
        assert!(
            lit > 10 && red_above_blue as f64 / lit as f64 > 0.8,
            "the blaze is not the bone's own colour: {red_above_blue}/{lit}"
        );
    }

    #[test]
    fn the_dust_puff_is_opaque_at_the_heart_and_gone_at_the_rim() {
        let tile = dust_puff_tile();
        let alpha = |x: usize, y: usize| tile[(y * TILE + x) * 4 + 3];
        // The heart is solid dust...
        // The heart is solid dust — the tear never lets it fall under a share
        // that would read as a thin patch rather than a puff.
        assert!(
            alpha(16, 16) > 150,
            "the heart is not solid: {}",
            alpha(16, 16)
        );
        // ...and the rim is air, so the puff is a puff and not a card.
        assert!(alpha(0, 0) < 20 && alpha(31, 0) < 20, "the rim is not gone");
        assert!(alpha(0, 31) < 20 && alpha(31, 31) < 20);
        // The colour is the road's own dust: warm, red above blue.
        let i = (16 * TILE + 16) * 4;
        let (r, g, b) = (tile[i] as f64, tile[i + 1] as f64, tile[i + 2] as f64);
        assert!(
            r > g && g > b,
            "the dust is not the road's own colour: {r},{g},{b}"
        );
        // And it is not a flat field: the noise moves it.
        let mut lum = Vec::new();
        for y in 0..TILE {
            for x in 0..TILE {
                let j = (y * TILE + x) * 4;
                if tile[j + 3] > 128 {
                    lum.push(
                        (tile[j] as u32 + tile[j + 1] as u32 + tile[j + 2] as u32) as f64 / 3.0,
                    );
                }
            }
        }
        let mean = lum.iter().sum::<f64>() / lum.len() as f64;
        let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
        assert!(var.sqrt() / mean > 0.05, "the puff is a flat field");
    }

    #[test]
    fn the_tiles_are_deterministic() {
        assert_eq!(trail_marker_tile(), trail_marker_tile());
        assert_eq!(dust_puff_tile(), dust_puff_tile());
    }
}
