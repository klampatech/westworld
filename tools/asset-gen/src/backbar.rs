//! The saloon's back bar (D142, roadmap F6): the hero overlay behind the
//! bar — shelves, bottles, the mirror — sliced eight ways, one tile per bay
//! of the panel.
//!
//! This is the second place a **generated** image reaches the atlas, and it
//! follows the runbook § 3's rule exactly as D136's store sign did: the
//! generated band (`assets/overlays/saloon-backbar.png`, committed, never
//! regenerated) is **composited over the generated base** — a painted plank
//! tile — and the rule checks run on the composite. The base atlas stays
//! byte-reproducible from `materials.rs`; the overlay is reviewable art, and
//! the composited result is what CI diffs.
//!
//! # Why eight tiles
//!
//! The mesher repeats a tile once per block (`mesh.rs`: "The tile is
//! repeated once a block"), so a panel of eight one-block bays wearing one
//! material would show the same tile eight times. The back bar's panel runs
//! eight blocks along the back wall, and the band is sliced eight ways — one
//! 32×32 tile per bay — so the shelving reads once, bay by bay, with the
//! mirror landing in the middle bays.
//!
//! # The rotation, derived not guessed
//!
//! The panel hangs on the inside face of the saloon's back wall, and the
//! face a player standing in the room sees is the box's `+x` face — the same
//! face, with the same view basis, as the store's sign board (D136): the
//! mesher's UVs run `q0` along `u` (the box's height) and `q1` along `v`
//! (the box's length, +z), and the atlas is uploaded unflipped. A viewer in
//! the room looks along −x, so the viewer's right is **−z** — the same
//! derivation as the sign's, tile for tile:
//!
//! ```text
//! slice[r][c] = band[31 - c][32*i + (31 - r)]
//! ```
//!
//! The band itself was asked for as a single continuous horizontal strip —
//! one back bar, straight on — so the eight slices read as one run of
//! shelving, not as eight copies of a motif. The proof is the picture: the
//! tile contact sheet and the in-room render, not the algebra.

use crate::materials::{paint, MATERIALS, TILE};

/// The saturation tame. The overlay's lantern light is hot — the generated
/// band's brightest bays run a mean saturation past the rulebook's 0.80 cap
/// (rule 3, "muted, not candy") — and the country's palette is muted. Every
/// pixel whose saturation runs past the tame is mixed toward its own grey by
/// the factor that lands it exactly on the cap (derived at the site below),
/// so the light stays and the candy goes. Deterministic, dependency-free,
/// and `check_atlas` measures the result like any other tile.
const SAT_TAME: f64 = 0.70;

/// The committed overlay: the generated back bar, evidence and all, beside
/// the other generated art in `concept-art/`.
pub const OVERLAY: &str = "assets/overlays/saloon-backbar.png";
/// The panel is eight bays wide, so the band is sliced eight ways.
pub const SLICES: usize = 8;
/// The band's pixel width: one tile per slice.
pub const BAND_W: usize = TILE * SLICES;
/// The band's pixel height: one tile tall.
pub const BAND_H: usize = TILE;

/// The crop, as shares of the overlay's own size. The overlay was generated
/// as a 1024×512 back bar that fills the frame; the slivers of dark wall at
/// the edges are cropped away (3% in), and the strip cuts the shelving at
/// the height the bottles are densest and brightest — measured off the
/// picture's own luminance rows, not off the prompt: the first roll's band
/// came back dark and muddy (the strip sat in shadow), and the committed
/// roll's brightest 128-pixel window runs y 198..326 of 512, so the band is
/// centred at v 0.51. The band is an 8:1 strip, which is exactly the panel's
/// own proportion.
const CROP_INSET: f64 = 0.03;
const BAND_CENTRE_V: f64 = 0.51;

/// Where the overlay lives, resolved against the repo root whether cargo is
/// run from there or from the crate.
fn overlay_path() -> std::path::PathBuf {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    here.join("../../").join(OVERLAY)
}

/// The eight back bar tiles, in panel order: slice 0 is the southernmost bay
/// of the panel as the room reads it.
pub fn backbar_tiles() -> Vec<Vec<u8>> {
    let band = band_pixels();
    let base = base_tile();
    (0..SLICES)
        .map(|i| {
            let mut tile = vec![0u8; TILE * TILE * 4];
            for r in 0..TILE {
                for c in 0..TILE {
                    // The rotation, derived above — the sign's mapping, tile
                    // for tile, because the face and the view are the sign's.
                    let src =
                        &band[((BAND_H - 1 - c) * BAND_W + i * TILE + (BAND_H - 1 - r)) * 4..];
                    let bi = (r * TILE + c) * 4;
                    let f = base_factor(&base, bi);
                    let mut px = [
                        (src[0] as f64 * f).clamp(0.0, 255.0),
                        (src[1] as f64 * f).clamp(0.0, 255.0),
                        (src[2] as f64 * f).clamp(0.0, 255.0),
                    ];
                    // The tame: mix toward the pixel's own grey until its
                    // saturation sits under the cap. The mix factor is solved
                    // for the cap, not guessed: mixing toward a grey darker
                    // than the max channel *raises* saturation at a fixed
                    // mix, so the factor that lands S exactly on the cap is
                    // `a = T·g / (max·(s−T) + T·g)` with `g` the pixel's own
                    // luminance — derived, measured by the test below, and
                    // bounded so a black pixel is never touched.
                    let max = px[0].max(px[1]).max(px[2]);
                    let min = px[0].min(px[1]).min(px[2]);
                    if max > 0.0 {
                        let s = (max - min) / max;
                        if s > SAT_TAME {
                            let grey = 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];
                            let a = SAT_TAME * grey / (max * (s - SAT_TAME) + SAT_TAME * grey);
                            px = [
                                px[0] * a + grey * (1.0 - a),
                                px[1] * a + grey * (1.0 - a),
                                px[2] * a + grey * (1.0 - a),
                            ];
                        }
                    }
                    tile[bi..bi + 3].copy_from_slice(&[px[0] as u8, px[1] as u8, px[2] as u8]);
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
        .unwrap_or_else(|e| panic!("the committed back bar overlay {:?} is missing: {e}", path));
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

    // The crop rectangle: inset from every edge, an 8:1 band centred where
    // the bottles are densest.
    let x0 = (w as f64 * CROP_INSET).round() as usize;
    let x1 = (w as f64 * (1.0 - CROP_INSET)).round() as usize;
    let crop_w = x1 - x0;
    let band_h_src = (crop_w as f64 / (BAND_W as f64 / BAND_H as f64)).round() as usize;
    let cy = (h as f64 * BAND_CENTRE_V).round() as usize;
    let y0 = cy - band_h_src / 2;
    let y1 = (y0 + band_h_src).min(h);
    assert!(x0 < x1 && y0 < y1, "the crop fits the overlay");

    // Box-average downsample: every destination pixel is the mean of its
    // source box, the straddle rule sign.rs established.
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

/// The generated base the overlay composites over: the weathered plank tile
/// the bar and its panel stand against. The composite multiplies the overlay
/// by the base's own tonal drift, so the paint takes the wood's grain instead
/// of floating above it.
fn base_tile() -> Vec<u8> {
    let m = MATERIALS
        .iter()
        .find(|m| m.name == "weathered_planks")
        .expect("the weathered plank the back bar stands against is in the palette");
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
    fn the_back_bar_is_eight_tiles_of_the_panel() {
        let tiles = backbar_tiles();
        assert_eq!(tiles.len(), SLICES);
        for t in &tiles {
            assert_eq!(t.len(), TILE * TILE * 4);
        }
    }

    #[test]
    fn the_tiles_are_not_flat_and_not_candy() {
        // The rule checks proper run on the composite in `check_atlas`; this
        // is the early warning that the overlay itself is wrong.
        let tiles = backbar_tiles();
        for t in &tiles {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
            assert!(mean > 20.0, "a back bar tile is not black");
            assert!(var.sqrt() / mean > 0.035, "a back bar tile is flat");
        }
    }

    #[test]
    fn no_tile_is_candy() {
        // The tame's guarantee: every tile's mean saturation sits under the
        // rulebook's cap, so `check_atlas` passes the composite by
        // construction and not by luck of the roll.
        let saturation = |p: &[u8]| -> f64 {
            let (r, g, b) = (p[0] as f64, p[1] as f64, p[2] as f64);
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            if max <= 0.0 {
                0.0
            } else {
                (max - min) / max
            }
        };
        for t in backbar_tiles() {
            let mean: f64 = t.chunks(4).map(saturation).sum::<f64>() / (t.len() / 4) as f64;
            assert!(
                mean <= 0.72,
                "a back bar tile runs mean saturation {mean:.3}"
            );
        }
    }

    #[test]
    fn the_back_bar_is_deterministic() {
        assert_eq!(backbar_tiles(), backbar_tiles());
    }
}
