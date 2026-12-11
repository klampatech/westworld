//! The posting icons (D137, roadmap F2): a seal per posting kind and an
//! icon per objective kind.
//!
//! This is the hero-overlay pipeline's second job after the store's painted
//! sign (D136): the generated sheets are committed as overlays under
//! `assets/overlays/`, `asset-gen` slices them, and the rule checks run on
//! the composite in `check::check_atlas` like every other tile. The base
//! atlas stays byte-reproducible from `materials.rs`; the overlays are
//! reviewable art and the composited result is what CI diffs.
//!
//! # What the sheets are
//!
//! - `post-seals.png` — a 3×2 grid of wax seals pressed on parchment. Only
//!   three of its cells are used: hammer (job), sheriff's star (bounty),
//!   longhorn skull (lost herd). The other three cells came out wrong — the
//!   coin too faint to read, the whisper curves too small in the tile, the
//!   bottom-right symbol unreadable — so notice, price and rumour each wear
//!   their own whole-frame generation instead (`notice-seal.png`,
//!   `price-seal.png`, `rumour-seal.png`).
//! - `objective-icons.png` — a 3×1 row of pictograms: buck's head (kill),
//!   tied bundle (deliver), flag on a post (reach). These are the objective
//!   kinds F2's server will name; the icons wait in the manifest until the
//!   server carries an objective to point one at.
//! - `wanted-poster.png` (D138, roadmap F3) — one whole-frame generation:
//!   an aged wanted poster nailed to a plank wall, WANTED over a charcoal
//!   outlaw's face over REWARD 500. The bounty's poster: the kind names
//!   the material (`poster_bounty`) and the manifest resolves it, the same
//!   contract the seals wear.
//! - `sheriff-badge.png` (D138, roadmap F3) — one whole-frame generation:
//!   the sheriff's star against the plank wall. The board wears it — the
//!   town's official notice bears the town's star — and F3's law standing
//!   will reuse the same tile.
//!
//! # The slice, not guessed
//!
//! The generation does not guarantee the seal sits dead-centre in its cell,
//! so each cell is cropped to its own content: the parchment's background
//! luminance is measured from a border ring, every pixel that departs from
//! it by more than [`CONTENT_DELTA`] is content, the content's bounding box
//! is padded by a share of its own size, squared about its centre, and
//! box-averaged down to one tile. The same pass serves the single-seal and
//! the row sheets — a grid cell and a whole frame are the same operation.

use crate::materials::TILE;

/// The committed overlays: the generated sheets, evidence and all, beside
/// the other generated art in `concept-art/`.
pub const SEAL_SHEET: &str = "assets/overlays/post-seals.png";
pub const NOTICE_SEAL: &str = "assets/overlays/notice-seal.png";
pub const PRICE_SEAL: &str = "assets/overlays/price-seal.png";
pub const RUMOUR_SEAL: &str = "assets/overlays/rumour-seal.png";
pub const OBJECTIVE_SHEET: &str = "assets/overlays/objective-icons.png";
pub const WANTED_POSTER: &str = "assets/overlays/wanted-poster.png";
pub const SHERIFF_BADGE: &str = "assets/overlays/sheriff-badge.png";

/// Every icon material, in atlas order. The name is the contract: the
/// client resolves a posting's seal through `seal_<kind>` and an objective's
/// icon through `obj_<kind>`, the same way it resolves a block item's icon
/// through the block table (D18).
pub const ICON_NAMES: [&str; 11] = [
    "seal_job",
    "seal_bounty",
    "seal_lost_herd",
    "seal_price",
    "seal_notice",
    "seal_rumour",
    "obj_kill",
    "obj_deliver",
    "obj_reach",
    "poster_bounty",
    "badge_sheriff",
];

/// How many icon tiles the atlas carries.
pub const COUNT: usize = ICON_NAMES.len();

/// A pixel departs from the parchment by this much luminance to count as
/// content — wax and ink are far darker than the paper, and the threshold
/// sits between them so a stain on the sheet is not the icon.
const CONTENT_DELTA: f64 = 40.0;

/// The padding around the content box, as a share of the box's own side.
/// 12%, not 8%: the flag's pole reaches the bottom of its generated cell,
/// and an 8% margin let it graze the tile's edge in the first contact sheet.
const MARGIN: f64 = 0.12;

/// Where the overlay lives, resolved against the repo root whether cargo is
/// run from there or from the crate.
fn overlay_path(rel: &str) -> std::path::PathBuf {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    here.join("../../").join(rel)
}

/// One decoded overlay: RGB pixels, row-major from the top.
pub(crate) struct Img {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) px: Vec<[u8; 3]>,
}

pub(crate) fn decode(rel: &str) -> Img {
    let path = overlay_path(rel);
    let file = std::fs::File::open(&path)
        .unwrap_or_else(|e| panic!("the committed overlay {:?} is missing: {e}", path));
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().expect("the overlay decodes");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("the overlay frame");
    let (w, h) = (info.width as usize, info.height as usize);
    assert!(
        matches!(info.color_type, png::ColorType::Rgb | png::ColorType::Rgba)
            && info.bit_depth == png::BitDepth::Eight,
        "the overlay is an RGB(A) 8-bit PNG"
    );
    buf.truncate(info.buffer_size());
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        _ => 4,
    };
    let mut px = Vec::with_capacity(w * h);
    for i in 0..w * h {
        px.push([
            buf[i * channels] as u8,
            buf[i * channels + 1] as u8,
            buf[i * channels + 2] as u8,
        ]);
    }
    Img { w, h, px }
}

/// The nine icon tiles, in [`ICON_NAMES`] order.
pub fn icon_tiles() -> Vec<Vec<u8>> {
    let seals = decode(SEAL_SHEET);
    let notice = decode(NOTICE_SEAL);
    let price = decode(PRICE_SEAL);
    let rumour = decode(RUMOUR_SEAL);
    let objectives = decode(OBJECTIVE_SHEET);
    let poster = decode(WANTED_POSTER);
    let badge = decode(SHERIFF_BADGE);

    // The seal sheet: 3 columns × 2 rows, and only its top row is used —
    // job (top-left), bounty (top-centre), lost herd (top-right). The
    // bottom row's cells came out wrong, and notice, price and rumour each
    // wear their own whole-frame generation instead.
    let (sw, sh) = (seals.w / 3, seals.h / 2);
    let mut tiles = Vec::with_capacity(COUNT);
    for (cx, cy) in [(0, 0), (1, 0), (2, 0)] {
        tiles.push(seal_tile(&seals, cx * sw, cy * sh, sw, sh));
    }
    // price, notice, rumour: the whole single-seal frames.
    tiles.push(seal_tile(&price, 0, 0, price.w, price.h));
    tiles.push(seal_tile(&notice, 0, 0, notice.w, notice.h));
    tiles.push(seal_tile(&rumour, 0, 0, rumour.w, rumour.h));
    // The objectives: one row, three cells.
    let ow = objectives.w / 3;
    for cx in 0..3 {
        tiles.push(seal_tile(&objectives, cx * ow, 0, ow, objectives.h));
    }
    // D138, roadmap F3: the wanted poster and the sheriff's badge, each a
    // whole-frame generation. The poster is portrait on a plank wall, and
    // squaring it (the seal's operation) would either crop the WANTED line
    // off the top or drag in the whole wall — the first contact sheet did
    // both, and the picture caught it. So the poster is letterboxed
    // instead: fit to its own height, the plank wall's tone filling the
    // sides. The badge is the star against the wall, and the seal's square
    // crop serves it exactly.
    tiles.push(poster_tile(&poster));
    tiles.push(seal_tile(&badge, 0, 0, badge.w, badge.h));
    tiles
}

/// The poster's tile: the poster's own content box, padded a little, fit
/// to the tile's height and centred — the plank wall's measured tone
/// letterboxing the sides. A portrait document squared is a document with
/// its headline cropped; a portrait document letterboxed is the document.
fn poster_tile(img: &Img) -> Vec<u8> {
    let lum = |p: &[u8; 3]| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;

    // The wall's tone, from the frame's border ring: the average colour,
    // not just the luminance, because the letterbox must be the wall's
    // own brown and not a grey of its average.
    let (mut rs, mut gs, mut bs, mut n) = (0.0f64, 0.0f64, 0.0f64, 0usize);
    for y in 0..img.h {
        for x in 0..img.w {
            let edge = x < 4 || y < 4 || x >= img.w - 4 || y >= img.h - 4;
            if edge {
                let p = &img.px[y * img.w + x];
                rs += p[0] as f64;
                gs += p[1] as f64;
                bs += p[2] as f64;
                n += 1;
            }
        }
    }
    let bg = [
        rs / n.max(1) as f64,
        gs / n.max(1) as f64,
        bs / n.max(1) as f64,
    ];

    // The poster's content box, the seal's own measurement.
    let bg_lum = 0.2126 * bg[0] + 0.7152 * bg[1] + 0.0722 * bg[2];
    let mut min_x = img.w;
    let mut min_y = img.h;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    for y in 0..img.h {
        for x in 0..img.w {
            if (lum(&img.px[y * img.w + x]) - bg_lum).abs() > CONTENT_DELTA {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    assert!(
        max_x >= min_x && max_y >= min_y,
        "the poster overlay holds no content — the generation is wrong"
    );

    // Pad the torn edges a hair (3% — they are the poster, but the wall
    // shows around them, and a hard edge reads as a sticker), then fit the
    // box to the tile's height and centre it; the wall's tone letterboxes
    // the sides. The box-average is the straddle rule sign.rs established.
    let bw = max_x - min_x + 1;
    let bh = max_y - min_y + 1;
    let pad = ((bw.max(bh) as f64) * 0.03).round() as usize;
    let sx0 = min_x.saturating_sub(pad);
    let sy0 = min_y.saturating_sub(pad);
    let sx1 = (max_x + pad + 1).min(img.w);
    let sy1 = (max_y + pad + 1).min(img.h);
    let src_w = sx1 - sx0;
    let src_h = sy1 - sy0;

    let mut out = vec![0u8; TILE * TILE * 4];
    for px in out.chunks_mut(4) {
        px.copy_from_slice(&[bg[0] as u8, bg[1] as u8, bg[2] as u8, 255]);
    }
    let dest_h = TILE;
    let dest_w = ((TILE as f64) * src_w as f64 / src_h as f64).round() as usize;
    let dest_w = dest_w.min(TILE);
    let dx0 = (TILE - dest_w) / 2;
    for dy in 0..dest_h {
        for dx in 0..dest_w {
            let fx0 = dx as f64 * src_w as f64 / dest_w as f64;
            let fx1 = (dx + 1) as f64 * src_w as f64 / dest_w as f64;
            let fy0 = dy as f64 * src_h as f64 / dest_h as f64;
            let fy1 = (dy + 1) as f64 * src_h as f64 / dest_h as f64;
            let ix0 = fx0.floor() as usize;
            let ix1 = (fx1.ceil() as usize).min(src_w);
            let iy0 = fy0.floor() as usize;
            let iy1 = (fy1.ceil() as usize).min(src_h);
            let mut acc = [0.0f64; 3];
            let mut n = 0usize;
            for sy2 in iy0..iy1 {
                for sx2 in ix0..ix1 {
                    let p = &img.px[(sy0 + sy2) * img.w + (sx0 + sx2)];
                    for k in 0..3 {
                        acc[k] += p[k] as f64;
                    }
                    n += 1;
                }
            }
            let i = (dy * TILE + dx0 + dx) * 4;
            for k in 0..3 {
                out[i + k] = (acc[k] / n.max(1) as f64).clamp(0.0, 255.0) as u8;
            }
            out[i + 3] = 255;
        }
    }
    out
}

/// One cell's icon tile: crop to the wax or the ink, pad, square, and
/// box-average down to [`TILE`]×[`TILE`].
pub(crate) fn seal_tile(img: &Img, x0: usize, y0: usize, cw: usize, ch: usize) -> Vec<u8> {
    let lum = |p: &[u8; 3]| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
    let at = |x: usize, y: usize| -> &[u8; 3] { &img.px[(y0 + y) * img.w + (x0 + x)] };

    // The parchment's own tone, from a border ring four pixels deep: the
    // background is the sheet, and the sheet varies across a generation, so
    // it is measured here rather than assumed from the palette.
    let mut bg_sum = 0.0f64;
    let mut bg_n = 0usize;
    for y in 0..ch {
        for x in 0..cw {
            let edge = x < 4 || y < 4 || x >= cw - 4 || y >= ch - 4;
            if edge {
                bg_sum += lum(at(x, y));
                bg_n += 1;
            }
        }
    }
    let bg = bg_sum / bg_n.max(1) as f64;

    // The content box.
    let mut min_x = cw;
    let mut min_y = ch;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    for y in 0..ch {
        for x in 0..cw {
            if (lum(at(x, y)) - bg).abs() > CONTENT_DELTA {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    assert!(
        max_x >= min_x && max_y >= min_y,
        "an icon cell holds no content — the overlay is wrong"
    );

    // Pad by a share of the box's own side, then square about the centre.
    let bw = max_x - min_x + 1;
    let bh = max_y - min_y + 1;
    let pad = ((bw.max(bh)) as f64 * MARGIN).round() as usize;
    let side = (bw.max(bh) + 2 * pad).min(cw.min(ch));
    let cx = (min_x + max_x) / 2;
    let cy = (min_y + max_y) / 2;
    let sx = cx.saturating_sub(side / 2).min(cw - side);
    let sy = cy.saturating_sub(side / 2).min(ch - side);

    // Box-average down to the tile, the straddle rule sign.rs established:
    // adjacent destination pixels share an edge source pixel's weight where
    // the source is not an exact multiple.
    let mut out = vec![0u8; TILE * TILE * 4];
    for dy in 0..TILE {
        for dx in 0..TILE {
            let fx0 = dx as f64 * side as f64 / TILE as f64;
            let fx1 = (dx + 1) as f64 * side as f64 / TILE as f64;
            let fy0 = dy as f64 * side as f64 / TILE as f64;
            let fy1 = (dy + 1) as f64 * side as f64 / TILE as f64;
            let ix0 = fx0.floor() as usize;
            let ix1 = (fx1.ceil() as usize).min(side);
            let iy0 = fy0.floor() as usize;
            let iy1 = (fy1.ceil() as usize).min(side);
            let mut acc = [0.0f64; 3];
            let mut n = 0usize;
            for sy2 in iy0..iy1 {
                for sx2 in ix0..ix1 {
                    let p = at(sx + sx2, sy + sy2);
                    for k in 0..3 {
                        acc[k] += p[k] as f64;
                    }
                    n += 1;
                }
            }
            let i = (dy * TILE + dx) * 4;
            for k in 0..3 {
                out[i + k] = (acc[k] / n.max(1) as f64).clamp(0.0, 255.0) as u8;
            }
            out[i + 3] = 255;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icons_are_eleven_tiles_of_the_right_size() {
        let tiles = icon_tiles();
        assert_eq!(tiles.len(), COUNT);
        assert_eq!(ICON_NAMES.len(), COUNT);
        for t in &tiles {
            assert_eq!(t.len(), TILE * TILE * 4);
        }
    }

    #[test]
    fn the_icons_are_not_flat_and_not_candy() {
        // The rule checks proper run on the composite in `check_atlas`; this
        // is the early warning that an overlay slice is wrong.
        for t in icon_tiles() {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
            assert!(mean > 20.0, "an icon tile is not black");
            assert!(var.sqrt() / mean > 0.035, "an icon tile is flat");
        }
    }

    #[test]
    fn every_icon_is_distinctive() {
        // Nine seals and pictograms that came out identical would read as
        // one icon worn nine ways; the hashes say they did not.
        let tiles = icon_tiles();
        let mut hashes = std::collections::HashSet::new();
        for t in &tiles {
            assert!(hashes.insert(t.clone()), "two icon tiles are identical");
        }
    }

    #[test]
    fn the_icons_are_deterministic() {
        assert_eq!(icon_tiles(), icon_tiles());
    }
}
