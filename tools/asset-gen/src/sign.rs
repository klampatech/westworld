//! The hero overlay: the general store's painted sign (D136, roadmap F1).
//!
//! This is the one place a **generated** image reaches the atlas, and it
//! follows the runbook § 3's rule exactly: the generated sign
//! (`assets/overlays/store-sign.png`, committed, never regenerated) is
//! **composited over the generated base** — a painted bleached-wood tile —
//! and the rule checks run on the composite (`check::check_atlas` measures
//! every overlay tile like any other). The base atlas stays byte-reproducible
//! from `materials.rs`; the overlay is reviewable art, and the composited
//! result is what CI diffs.
//!
//! # Why six tiles
//!
//! The mesher repeats a tile once per block (`mesh.rs`: "The tile is
//! repeated once a block"), so a six-block sign board wearing one material
//! would show the same tile six times. The store's board is six blocks wide,
//! and the sign is sliced into six 32×32 tiles — one per block of the board —
//! so the painted band reads once, edge to edge. Each slice wears its own
//! material (`store_sign_0`..`store_sign_5`) and its own block.
//!
//! # The rotation, derived not guessed
//!
//! The board faces the street on the west row's front wall, which faces
//! **east**: the text lives on the box's `+x` face. In `FACES`, that face is
//! `n=[1,0,0], u=[0,1,0], v=[0,0,1]`, and the mesher's UVs run `q0` along
//! `u` (the box's height) and `q1` along `v` (the box's length, +z), and the
//! shader samples `uv = tile + fract(q)·tile_uv` with the atlas uploaded
//! **unflipped** (`UNPACK_FLIP_Y_WEBGL = 0`), so image row 0 is `q = 0`.
//!
//! The camera's right is `cross(forward, up)` (`game.rs`'s own basis): a
//! viewer in the street looks along −x with up +y, so the viewer's right is
//! **−z** — not +z; the first render proved that the hard way (the sign came
//! out mirrored). Reading the mapping:
//!
//! - texture column (q0) runs up the wall: image column 0 is the board's
//!   **bottom** edge, the last column its **top**;
//! - texture row (q1) runs along +z, which is the viewer's **left**: image
//!   row 0 (q1 = 0, at −z) is the viewer's **right**, the last row the
//!   viewer's **left**.
//!
//! So the painted band must be turned 90° **and** read against its own
//! direction: the text reads up the tile's rows (right to left for the
//! viewer's image, which is left to right on the wall) and the letters' tops
//! point at the tile's last columns (up for the viewer). For the sub-band of
//! columns `[32i, 32i+32)` that becomes slice `i`:
//!
//! ```text
//! slice[r][c] = band[31 - c][32*i + (31 - r)]
//! ```
//!
//! The proof is the picture — `docs/proofs/d136-store-sign-after.png` — not
//! the algebra.

use crate::materials::{paint, MATERIALS, TILE};

/// The committed overlay: the generated sign, evidence and all, beside the
/// other generated art in `concept-art/`.
pub const OVERLAY: &str = "assets/overlays/store-sign.png";
/// The sign board is six blocks wide (the store's board is capped at three
/// blocks each side of the door), so the band is sliced six ways.
pub const SLICES: usize = 6;
/// The band's pixel width: one tile per slice.
pub const BAND_W: usize = TILE * SLICES;
/// The band's pixel height: one tile tall.
pub const BAND_H: usize = TILE;

/// The crop, as shares of the overlay's own size. The overlay was generated
/// as a 1024×512 sign board that nearly fills the frame; the slivers of
/// background around its edges are cropped away (5% in), and the text band
/// sits slightly below the middle of the board (52% down) — measured off the
/// picture, not off the prompt. The band is a 6:1 strip, which is exactly
/// the sign board's own proportion.
const CROP_INSET: f64 = 0.05;
const BAND_CENTRE_V: f64 = 0.52;

/// Where the overlay lives, resolved against the repo root whether cargo is
/// run from there or from the crate.
fn overlay_path() -> std::path::PathBuf {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    here.join("../../").join(OVERLAY)
}

/// The six sign tiles, in board order: slice 0 is the leftmost block of the
/// board as the street reads it.
pub fn sign_tiles() -> Vec<Vec<u8>> {
    let band = band_pixels();
    let base = base_tile();
    (0..SLICES)
        .map(|i| {
            let mut tile = vec![0u8; TILE * TILE * 4];
            for r in 0..TILE {
                for c in 0..TILE {
                    // The rotation, derived above: text reads up the rows
                    // (the viewer's image is the wall's mirror), letter tops
                    // point at the last columns.
                    let src =
                        &band[((BAND_H - 1 - c) * BAND_W + i * TILE + (BAND_H - 1 - r)) * 4..];
                    let bi = (r * TILE + c) * 4;
                    let f = base_factor(&base, bi);
                    for k in 0..3 {
                        let v = src[k] as f64 * f;
                        tile[bi + k] = (v.clamp(0.0, 255.0)) as u8;
                    }
                    tile[bi + 3] = 255;
                }
            }
            tile
        })
        .collect()
}

/// The painted band, cropped from the committed overlay and downsampled to
/// `BAND_W × BAND_H` — deterministic, and no image library.
fn band_pixels() -> Vec<u8> {
    let path = overlay_path();
    let file = std::fs::File::open(&path)
        .unwrap_or_else(|e| panic!("the committed sign overlay {:?} is missing: {e}", path));
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().expect("the overlay decodes");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("the overlay frame");
    let (w, h) = (info.width as usize, info.height as usize);
    assert_eq!(
        (info.color_type, info.bit_depth),
        (png::ColorType::Rgb, png::BitDepth::Eight),
        "the overlay is an RGB 8-bit PNG"
    );
    buf.truncate(info.buffer_size());
    let src = |x: usize, y: usize| -> [f64; 3] {
        let i = (y * w + x) * 3;
        [buf[i] as f64, buf[i + 1] as f64, buf[i + 2] as f64]
    };

    // The crop rectangle: inset from every edge, a 6:1 band centred a little
    // below the middle.
    let x0 = (w as f64 * CROP_INSET).round() as usize;
    let x1 = (w as f64 * (1.0 - CROP_INSET)).round() as usize;
    let crop_w = x1 - x0;
    let band_h_src = (crop_w as f64 / (BAND_W as f64 / BAND_H as f64)).round() as usize;
    let cy = (h as f64 * BAND_CENTRE_V).round() as usize;
    let y0 = cy - band_h_src / 2;
    let y1 = y0 + band_h_src;
    assert!(x0 < x1 && y0 < y1 && y1 <= h, "the crop fits the overlay");

    // Box-average downsample: every destination pixel is the mean of its
    // source box, the box's edges taken at the floor and the ceiling of the
    // fractional bounds. The source is not an exact multiple of the
    // destination, so adjacent boxes share an edge pixel's weight — a
    // straddle, deterministic and dependency-free.
    let mut out = vec![0u8; BAND_W * BAND_H * 4];
    for dy in 0..BAND_H {
        for dx in 0..BAND_W {
            let sx0 = dx as f64 * crop_w as f64 / BAND_W as f64;
            let sx1 = (dx + 1) as f64 * crop_w as f64 / BAND_W as f64;
            let sy0 = dy as f64 * band_h_src as f64 / BAND_H as f64;
            let sy1 = (dy + 1) as f64 * band_h_src as f64 / BAND_H as f64;
            let ix0 = sx0.floor() as usize;
            let ix1 = (sx1.ceil() as usize).min(crop_w);
            let iy0 = sy0.floor() as usize;
            let iy1 = (sy1.ceil() as usize).min(band_h_src);
            let mut acc = [0.0f64; 3];
            let mut n = 0usize;
            for sy in iy0..iy1 {
                for sx in ix0..ix1 {
                    let p = src(x0 + sx, y0 + sy);
                    for k in 0..3 {
                        acc[k] += p[k];
                    }
                    n += 1;
                }
            }
            let i = (dy * BAND_W + dx) * 4;
            for k in 0..3 {
                out[i + k] = (acc[k] / n.max(1) as f64).clamp(0.0, 255.0) as u8;
            }
            out[i + 3] = 255;
        }
    }
    out
}

/// The generated base the overlay composites over: the bleached-wood tile the
/// sign boards already wear. The composite multiplies the overlay by the
/// base's own tonal drift, so the paint takes the wood's grain instead of
/// floating above it.
fn base_tile() -> Vec<u8> {
    let m = MATERIALS
        .iter()
        .find(|m| m.name == "bleached_wood")
        .expect("the bleached wood the sign boards wear is in the palette");
    paint(m, 0)
}

/// The base's tonal factor at one pixel: the tile's own brightness against
/// its mean, bounded so the paint is modulated, never crushed.
fn base_factor(base: &[u8], i: usize) -> f64 {
    let lum = |p: &[u8]| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
    let here = lum(&base[i..i + 3]);
    let mean: f64 = base.chunks(4).map(lum).sum::<f64>() / (base.len() / 4) as f64;
    (here / mean.max(1.0)).clamp(0.75, 1.25)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_is_six_tiles_of_the_board() {
        let tiles = sign_tiles();
        assert_eq!(tiles.len(), SLICES);
        for t in &tiles {
            assert_eq!(t.len(), TILE * TILE * 4);
        }
    }

    #[test]
    fn the_tiles_are_not_flat_and_not_candy() {
        // The rule checks proper run on the composite in `check_atlas`; this
        // is the early warning that the overlay itself is wrong.
        let tiles = sign_tiles();
        for t in &tiles {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
            assert!(mean > 20.0, "the sign tile is not black");
            assert!(var.sqrt() / mean > 0.035, "the sign tile is flat");
        }
    }

    #[test]
    fn the_sign_is_deterministic() {
        assert_eq!(sign_tiles(), sign_tiles());
    }
}
