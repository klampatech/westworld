//! The town's ladder of standing (D141, roadmap F5).
//!
//! F5's art half is "reputation seals/badges in the panel, the town's notice
//! board showing standing". This is the first half: five struck town badges,
//! one per rank, committed as whole-frame generations under
//! `assets/overlays/` and sliced here into atlas tiles by the same content
//! crop [`crate::icons::seal_tile`] uses for the posting seals.
//!
//! # Why five whole frames and not one sheet
//!
//! D137's lesson, learned the hard way on `post-seals.png`: a sheet can come
//! out right in the cells that were asked for and wrong in the ones that were
//! not, and a wrong cell is a fraction of the set that is unusable while the
//! rest ships. A five-rank ladder has no spare fraction — every rank is a
//! rung, and a rung that reads wrong teaches the player to stop reading the
//! ladder. So each rank is its own generation, reviewed on its own, and the
//! two passes that came back wrong were re-rolled rather than patched:
//!
//! - the first `outlaw` grew lettering around the rim the prompt forbade, a
//!   stray rope knot on the plank beside the badge, and a corner watermark;
//! - the first `stranger` came back as a **hand**, because "a boot print"
//!   read as a handprint — an impression is what the model turned into a
//!   hand, so the second pass asked for a boot, an object;
//! - the first `citizen` carried a corner watermark.
//!
//! The rule that fell out: **a generation that succeeds is not a generation
//! that reads.** Every frame here was looked at before it was committed.
//!
//! # The names are the contract
//!
//! `rank_<standing>`. The client resolves a standing through the manifest the
//! same way it resolves a posting's seal through `seal_<kind>` (D137) and a
//! bounty's poster through `poster_<kind>` (D138), and it draws no badge the
//! server's country did not name. The blocks are how the town's own board
//! wears them.

use crate::icons::decode;
use crate::materials::TILE;

/// How far above the plank a pixel must be to count as badge. Measured, not
/// guessed: across the five committed frames the plank's own median luminance
/// runs 16 to 65 and the badge's raised metal sits well clear of it, while the
/// plank's grain and its cast shadow do not survive a 55-point gap.
const BADGE_DELTA: f64 = 55.0;
/// The search window. The badge is struck in the middle of the frame and the
/// plank's sunlit grain runs to the edges, so the search is restricted to the
/// central 76% — wide enough to hold the whole badge at its measured 70% fill,
/// narrow enough to leave the frame's bright grain out of the box.
const WINDOW: f64 = 0.76;
/// The plank margin kept around the badge once its box is found.
const MARGIN: f64 = 0.12;

/// The committed overlays, in ladder order — worst standing first, so the
/// board reads as a ladder and not as a row.
pub const STANDING: [(&str, &str); 5] = [
    ("rank_outlaw", "assets/overlays/standing-outlaw.png"),
    ("rank_suspect", "assets/overlays/standing-suspect.png"),
    ("rank_stranger", "assets/overlays/standing-stranger.png"),
    ("rank_citizen", "assets/overlays/standing-citizen.png"),
    ("rank_friend", "assets/overlays/standing-friend.png"),
];

/// How many standing tiles the atlas carries.
pub const COUNT: usize = STANDING.len();

/// The five badges' tiles, in [`STANDING`] order.
///
/// Each is a whole frame cropped to its own content: the plank's luminance is
/// measured from a border ring, every pixel that departs from it by more than
/// the content delta is the badge, the box is padded and squared
/// about its centre, and the square is box-averaged down to one tile. The same
/// operation D138 used on the sheriff's star — a round struck badge against a
/// plank wall is exactly what that crop was built for.
pub fn standing_tiles() -> Vec<Vec<u8>> {
    // The atlas counts the ladder by `COUNT`; this keeps the two from
    // disagreeing in a build that never runs the tests.
    debug_assert_eq!(STANDING.len(), COUNT);
    STANDING
        .iter()
        .map(|(_, rel)| badge_tile(&decode(rel)))
        .collect()
}

/// One struck badge, isolated from the plank it is nailed to.
///
/// # Why not the seal's crop
///
/// [`crate::icons::seal_tile`] measures the sheet's tone from a four-pixel
/// border ring and calls every pixel that departs from it by more than its
/// delta *content*. On a parchment seal that is exactly right: the sheet is
/// flat, so the only thing that departs from it is the stamp.
///
/// On a plank wall it is wrong, and the first contact sheet proved it. A plank
/// is not flat — it carries grain, a knot, a weathered streak and the badge's
/// own cast shadow — so nearly the whole frame departs from the border ring's
/// mean, the content box becomes the frame, and squaring the frame leaves the
/// badge sitting small in the middle of a tile of dark wood. The picture said
/// it plainly: *"too much dark background around each emblem … the emblems
/// also occupy relatively little of each 32×32 tile."*
///
/// So the badge is found the way it is actually struck: the plank's tone is
/// measured from a border ring as before, but the search for the badge is
/// confined to the central window, a pixel counts only if it is really bright
/// rather than merely different, and the box is squared about **the badge's
/// own centre** — not the frame's. The margin is kept, because a badge cropped
/// to its rim is a badge with no edge.
fn badge_tile(img: &crate::icons::Img) -> Vec<u8> {
    let lum = |p: &[u8; 3]| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
    let at = |x: usize, y: usize| -> &[u8; 3] { &img.px[y * img.w + x] };

    // The plank's own tone, from a border ring four pixels deep.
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

    // The badge's box, inside the central window.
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
            if lum(at(x, y)) - bg > BADGE_DELTA {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(x);
            }
        }
    }
    assert!(
        max_x >= min_x && max_y >= min_y,
        "a standing badge holds no bright metal — the overlay is wrong"
    );

    // Square about the badge's own centre, with the plank's margin kept.
    let box_side = (max_x - min_x + 1).max(max_y - min_y + 1) as f64;
    let side = ((box_side * (1.0 + MARGIN)).round() as usize).min(w.min(h));
    let cx = (min_x + max_x) / 2;
    let cy = (min_y + max_y) / 2;
    let sx = cx.saturating_sub(side / 2).min(w - side);
    let sy = cy.saturating_sub(side / 2).min(h - side);

    // Box-average down to the tile, the straddle rule sign.rs established.
    let mut out = vec![0u8; TILE * TILE * 4];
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
    use crate::materials::TILE;

    #[test]
    fn the_ladder_is_five_tiles_of_the_right_size() {
        let tiles = standing_tiles();
        assert_eq!(tiles.len(), COUNT);
        for t in &tiles {
            assert_eq!(t.len(), TILE * TILE * 4);
        }
    }

    #[test]
    fn every_rank_is_distinctive() {
        // Five rungs that came out identical would read as one badge worn
        // five ways, and the ladder would teach nothing.
        let mut hashes = std::collections::HashSet::new();
        for t in standing_tiles() {
            assert!(hashes.insert(t), "two standing badges are identical");
        }
    }

    #[test]
    fn no_rank_is_flat_and_none_is_candy() {
        // The rule checks proper run on the composite in `check_atlas`; this
        // is the early warning that an overlay slice is wrong.
        for t in standing_tiles() {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
            assert!(mean > 20.0, "a standing tile is not black");
            assert!(
                var.sqrt() / mean > 0.035,
                "a standing tile is flat — the crop missed the badge"
            );
        }
    }

    #[test]
    fn the_badge_fills_its_tile() {
        // The defect the first contact sheet showed: a tile of dark plank with
        // the badge sitting small in the middle of it. The crop squares about
        // the badge's own centre now, so the badge has to reach most of the
        // tile or the board will wear a smudge.
        for t in standing_tiles() {
            let lum: Vec<f64> = t
                .chunks(4)
                .map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64)
                .collect();
            let mean = lum.iter().sum::<f64>() / lum.len() as f64;
            let bright = lum.iter().filter(|l| **l > mean + 40.0).count();
            let fill = bright as f64 / lum.len() as f64;
            assert!(
                fill > 0.18,
                "a standing badge fills only {fill:.2} of its tile — the crop missed it"
            );
        }
    }

    #[test]
    fn the_ladder_is_deterministic() {
        assert_eq!(standing_tiles(), standing_tiles());
    }
}
