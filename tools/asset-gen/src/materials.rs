//! The palette and the painters.
//!
//! The art direction is five rules (`docs/ART-DIRECTION.md`), and this file is
//! where three of them become code: no saturated green on untended ground,
//! hand-painted textures rather than pixel art, and weathering in every
//! texture. `check.rs` measures the result; a material that breaks a rule
//! fails the build.
//!
//! Every tile is painted in **three layers**, and the layer order is the
//! whole argument of rule 2 ("brush-stroke irregularity, not a texel grid"):
//!
//! 1. **The wash** — a broad tonal drift, one or two cycles across the whole
//!    tile. A hand does not hold steady pressure, and a swatch without the
//!    drift reads as printed, not as painted (the 08 material proof's own
//!    swatches darken toward one edge; none is a flat field).
//! 2. **The strokes** — the material's structure: directional, connected
//!    features at the scale of the *stroke* (three to eight pixels on a
//!    thirty-two-pixel tile), each modulated by a slow pressure so its
//!    strength varies along its length and the brush lifts at the end.
//! 3. **The tooth** — one fine octave, small enough that it reads as the
//!    grain of the surface rather than as the pattern itself.
//!
//! The rule the layers exist to satisfy is measured, not judged: `check.rs`
//! computes each material's **structure** — the share of its tonal variance
//! that survives a step back, as a 4×4 box average — and a tile whose
//! structure falls under [`crate::check::STRUCTURE_FLOOR`] is a texel grid,
//! and fails the build. An independent pixel lattice keeps one sixteenth of
//! its variance at that scale; only strokes and washes keep more.
//!
//! Every painter is **tileable** and **deterministic**: the same material and
//! variant always produce the same pixels, on every machine.

use crate::noise::{tile_fbm, tile_noise, tile_ridge};

const TAU: f64 = std::f64::consts::TAU;

/// The tile size in pixels.
pub const TILE: usize = 32;

/// How many variants of each material the atlas carries. One tile per
/// material makes a cliff face a wall of identical bricks, so the game picks
/// between variants by hashing the block's world position.
pub const VARIANTS: u32 = 4;

/// The amplitude of the wash: the broad tonal drift, as a share of the
/// tile's own brightness. Broad enough that the drift survives a step back,
/// which is the point — the drift is what a painted surface has and a noise
/// field does not.
const WASH: f64 = 0.14;

/// The amplitude of the tooth: the fine octave. Small on purpose — the tooth
/// is the grain of the surface, never the pattern itself.
const TOOTH: f64 = 0.045;

/// How a material is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Banded sandstone: the strata micro-banding is in the texture.
    Rock,
    /// Sandstone without banding — the cap rock, which is a weathered
    /// surface rather than a section through rock (W2).
    CapRock,
    /// Loose sand and dust.
    Sand,
    /// A wash floor: sand with pebbles.
    Gravel,
    /// Boards, with gaps, grain, nails and fade.
    Plank,
    /// Tree bark.
    Bark,
    /// Juniper needles.
    Foliage,
    /// Sheet metal with rust bleed.
    Metal,
    /// Window glass.
    Glass,
    /// A lamp.
    Lamp,
    /// Standing water.
    Water,
    /// Plastered adobe.
    Adobe,
    /// A tilled field.
    Field,
    /// An animal's coat: short hair lying along the body.
    Hide,
    /// Woven cloth or tanned leather: two crossed thread directions.
    Cloth,
}

/// One material of the palette.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub name: &'static str,
    /// The base colour, as `0xRRGGBB`.
    pub hex: u32,
    pub kind: Kind,
    /// May this material carry saturated green? Rule 1 reserves green for
    /// water, irrigation and cultivation, so a material has to say so
    /// explicitly and justify it.
    pub allows_green: bool,
    pub note: &'static str,
}

/// The palette. Twenty-nine materials, four variants each — 116 tiles.
pub const MATERIALS: [Material; 29] = [
    Material {
        name: "sandstone_red",
        hex: 0xb5502b,
        kind: Kind::Rock,
        allows_green: false,
        note: "the canyon red the art direction measures against",
    },
    Material {
        name: "sandstone_band_light",
        hex: 0xcf8a58,
        kind: Kind::Rock,
        allows_green: false,
        note: "the pale band in the strata",
    },
    Material {
        name: "sandstone_band_dark",
        hex: 0x7d3a26,
        kind: Kind::Rock,
        allows_green: false,
        note: "the dark band in the strata",
    },
    Material {
        name: "cap_rock",
        // The concept palette's own pale sandstone (concepts 01/09/10,
        // `concept-art/palette-report.json`: intended #e6c08a, measured
        // #e4c28b, 16% of the strata-mesa render). The old #d8b98a was
        // within one RGB unit of desert_sand's #d9b48a, so the cap could
        // never read apart from the plain it stands on (D69, W2).
        hex: 0xe6c08a,
        kind: Kind::CapRock,
        allows_green: false,
        note: "W2: the mesa's bone cap rock, the concept's pale sandstone, never banded",
    },
    Material {
        name: "talus",
        hex: 0xa8694a,
        kind: Kind::Rock,
        allows_green: false,
        note: "the scree under a riser",
    },
    Material {
        name: "desert_sand",
        hex: 0xd9b48a,
        kind: Kind::Sand,
        allows_green: false,
        note: "untended ground: straw and ochre",
    },
    Material {
        name: "hardpan",
        hex: 0xe2d0b2,
        kind: Kind::Sand,
        allows_green: false,
        note: "alkali white",
    },
    Material {
        name: "wash_gravel",
        hex: 0xb39a82,
        kind: Kind::Gravel,
        allows_green: false,
        note: "the floor of a wash",
    },
    Material {
        name: "sage_ground",
        hex: 0x9c9a7c,
        kind: Kind::Sand,
        allows_green: false,
        note: "sage: the muted green-grey the rulebook allows on untended ground",
    },
    Material {
        name: "juniper_bark",
        hex: 0x6b4a35,
        kind: Kind::Bark,
        allows_green: false,
        note: "juniper trunk",
    },
    Material {
        name: "juniper_needles",
        hex: 0x6f7a56,
        kind: Kind::Foliage,
        allows_green: false,
        note: "a living plant painted olive on purpose: rule 1 keeps saturated green for water and cultivation",
    },
    Material {
        name: "weathered_planks",
        hex: 0x8a6a4a,
        kind: Kind::Plank,
        allows_green: false,
        note: "frontier boards — four structural grammars, one per variant (D132)",
    },
    Material {
        name: "adobe",
        hex: 0xc08a5e,
        kind: Kind::Adobe,
        allows_green: false,
        note: "plastered adobe",
    },
    Material {
        name: "dark_stone",
        hex: 0x5a4a44,
        kind: Kind::Rock,
        allows_green: false,
        note: "the bottom of the world",
    },
    Material {
        name: "water",
        hex: 0x4f8a8c,
        kind: Kind::Water,
        allows_green: true,
        note: "green is a mechanic: this is the water that makes the valley green",
    },
    Material {
        name: "field_green",
        hex: 0x6a9a44,
        kind: Kind::Field,
        allows_green: true,
        note: "rule 1: cultivated ground, in contiguous strips and nowhere else",
    },
    Material {
        name: "rusty_tin",
        hex: 0x8a6252,
        kind: Kind::Metal,
        allows_green: false,
        note: "sheet metal with rust bleed",
    },
    Material {
        name: "glass",
        // D119: the panes were the sky's own teal (#a8c0be), and indoors
        // they read as cool cyan rectangles against the warm room — Kyle
        // saw them as artifacts. A window is glass, not sky: warmed toward
        // the horizon gold and kept muted, it reads as a pane catching the
        // day, and it still stands apart from the bleached-wood walls
        // (#c9b79a) by being the brighter, goldier of the two.
        hex: 0xd8c294,
        kind: Kind::Glass,
        allows_green: false,
        note: "window glass — warm pane, not sky",
    },
    Material {
        name: "lamp_amber",
        hex: 0xe0a040,
        kind: Kind::Lamp,
        allows_green: false,
        note: "a lamp's glow",
    },
    Material {
        name: "road_dust",
        // D119: at #dcc09a the sunlit street read creamy and washed out
        // under full light — the glare against the plum shadows was what
        // made the quantised shadow edges read as glitches. Deepened a few
        // units along the same warm hue: the street is still the palest
        // ground in town, but it holds colour and texture in full sun.
        hex: 0xd2b189,
        kind: Kind::Sand,
        allows_green: false,
        note: "the pale dust of a street",
    },
    Material {
        name: "bleached_wood",
        hex: 0xc9b79a,
        kind: Kind::Plank,
        allows_green: false,
        note: "sun-bleached boards and posts",
    },
    Material {
        name: "horse_coat",
        hex: 0x7a4a2e,
        kind: Kind::Hide,
        allows_green: false,
        note: "a bay coat: the horse's body, and the reason a horse is not a plank",
    },
    Material {
        name: "horse_dark",
        hex: 0x2b1d16,
        kind: Kind::Hide,
        allows_green: false,
        note: "mane, tail, ears and hooves",
    },
    Material {
        name: "skin",
        hex: 0xc68a63,
        kind: Kind::Cloth,
        allows_green: false,
        note: "a face and a pair of hands",
    },
    Material {
        name: "cloth_light",
        hex: 0x9a8f7c,
        kind: Kind::Cloth,
        allows_green: false,
        note: "an undyed shirt, sun-faded",
    },
    Material {
        name: "cloth_dark",
        hex: 0x3d352e,
        kind: Kind::Cloth,
        allows_green: false,
        note: "trousers",
    },
    Material {
        name: "leather",
        hex: 0x5a3b26,
        kind: Kind::Cloth,
        allows_green: false,
        note: "saddle, boots and a hat",
    },
    Material {
        name: "bleached_adobe",
        hex: 0xd9b890,
        kind: Kind::Adobe,
        allows_green: false,
        note: "plaster the sun has chalked pale — the adobe facades' own weather (D108), the adobe painter's own cracks and straw showing through the fade; the step from adobe is deliberately wide (luminance 149 -> 189) because the street-distance read is the bar D107 set, and adobe starts light so the whole step is this far",
    },
    Material {
        name: "weathered_stone",
        hex: 0x4a362b,
        kind: Kind::Rock,
        allows_green: false,
        note: "the base course the water and the years have stained — iron-run brown, darker and warmer than dark_stone (D109); stone wears by chip and stain, not fade, so the step is DOWN (luminance 77 -> 57), as far as a dark stone goes before the stain reads as a hole; the rock painter's own cracks and runs carry the chip read",
    },
];

/// A material by name. The tests use it to check the table is what the
/// painters expect, and the drive's trail marker (D144) is cut from the
/// town's own frontier boards — a lookup by name is how a tile borrows
/// another material's paint.
pub fn material(name: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|m| m.name == name)
}

fn rgb(hex: u32) -> [f64; 3] {
    [
        ((hex >> 16) & 0xFF) as f64 / 255.0,
        ((hex >> 8) & 0xFF) as f64 / 255.0,
        (hex & 0xFF) as f64 / 255.0,
    ]
}

fn scale(c: [f64; 3], k: f64) -> [f64; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn clamp8(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The seed a material's variant draws from.
fn seed_for(m: &Material, variant: u32) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in m.name.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100_0000_01B3);
    }
    h ^ (variant as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// The wash: the broad tonal drift, in `[-1, 1]`. One or two cycles across
/// the whole tile, which is what makes it survive a step back — the drift is
/// the first thing a painted surface has and a noise field does not.
fn wash(seed: u64, u: f64, v: f64) -> f64 {
    tile_fbm(seed ^ 0x5A77_3B19, u, v, 1, 1, 2)
}

/// The tooth: the fine octave, in `[-1, 1]`. One octave at eight cycles, at
/// an amplitude small enough that it reads as the grain of the surface rather
/// than as the pattern.
fn tooth(seed: u64, u: f64, v: f64) -> f64 {
    tile_fbm(seed ^ 0xA53E_77C1, u, v, 8, 8, 1)
}

/// A stroke field: anisotropic noise whose fast axis is `across` and slow axis
/// is `along`, so the features are elongated along `along` — a stroke, not a
/// blotch — times a slow pressure of its own, so the stroke's strength varies
/// along its length and the brush lifts at the end.
///
/// The pressure is a broad field (one to two cycles), which is why the stroke
/// layer counts as structure: a stroke that fades out halfway across the tile
/// is variance at the scale of the block, not at the scale of the texel.
fn stroke(seed: u64, u: f64, v: f64, along: u32, across: u32) -> f64 {
    let line = tile_fbm(seed, u, v, along, across, 2);
    let pressure = 0.35 + 0.65 * (0.5 + 0.5 * tile_fbm(seed ^ 0x1F77_42D3, u, v, 1, 2, 2));
    line * pressure
}

/// Paint one tile of a material: `TILE` x `TILE` RGBA pixels, row-major from
/// the top.
pub fn paint(m: &Material, variant: u32) -> Vec<u8> {
    let base = rgb(m.hex);
    let seed = seed_for(m, variant);
    let mut out = vec![0u8; TILE * TILE * 4];
    for py in 0..TILE {
        for px in 0..TILE {
            let u = (px as f64 + 0.5) / TILE as f64;
            let v = (py as f64 + 0.5) / TILE as f64;
            let mut c = match m.kind {
                Kind::Rock => paint_rock(base, seed, u, v, true),
                Kind::CapRock => paint_rock(base, seed, u, v, false),
                Kind::Sand => paint_sand(base, seed, u, v),
                Kind::Gravel => paint_gravel(base, seed, u, v),
                Kind::Plank => paint_plank(base, seed, variant, u, v),
                Kind::Bark => paint_bark(base, seed, u, v),
                Kind::Foliage => paint_foliage(base, seed, u, v),
                Kind::Metal => paint_metal(base, seed, u, v),
                Kind::Glass => paint_glass(base, seed, u, v),
                Kind::Lamp => paint_lamp(base, seed, u, v),
                Kind::Water => paint_water(base, seed, u, v),
                Kind::Adobe => paint_adobe(base, seed, u, v),
                Kind::Field => paint_field(base, seed, u, v),
                Kind::Hide => paint_hide(base, seed, u, v),
                Kind::Cloth => paint_cloth(base, seed, u, v),
            };
            // The two layers every material hangs on: the broad drift and the
            // fine grain, in that order, both multiplicative — a hand pressing
            // harder darkens the pigment, it does not whiten it.
            c = scale(c, 1.0 + WASH * wash(seed, u, v));
            c = scale(c, 1.0 + TOOTH * tooth(seed, u, v));
            let i = (py * TILE + px) * 4;
            out[i] = clamp8(c[0]);
            out[i + 1] = clamp8(c[1]);
            out[i + 2] = clamp8(c[2]);
            out[i + 3] = 255;
        }
    }
    out
}

/// Sandstone. `banded` adds the micro-banding that makes a cliff face read
/// as geology; the cap rock is painted without it (W2) — a weathered surface
/// rather than a section through rock, so it gets the cracked-plaster read
/// instead: broad patches, a crack network, and a dusty bloom.
fn paint_rock(base: [f64; 3], seed: u64, u: f64, v: f64, banded: bool) -> [f64; 3] {
    let mut c = base;
    if banded {
        // The strata: horizontal strokes at two rates, the second at a
        // different period so the banding is not one sine. A band boundary is
        // where the stroke fades, which is why the pressure varies along the
        // stroke.
        c = scale(c, 1.0 + 0.13 * stroke(seed ^ 0x22, u, v, 2, 7));
        c = scale(c, 1.0 + 0.07 * stroke(seed ^ 0x2C, u, v, 3, 5));
    }
    // A crack network at two scales: the wide crack is a thresholded ridge,
    // so its dark core is deepest where the ridge is deepest and the crack
    // thins where it shallows — the crack is thicker where the rock was
    // weaker.
    let crack = tile_ridge(seed ^ 0x33, u, v, 3, 3);
    if crack > 0.86 {
        c = scale(c, 0.58 + 0.30 * crack);
    }
    let hair = tile_ridge(seed ^ 0x3B, u, v, 7, 7);
    if hair > 0.92 {
        c = scale(c, 0.78);
    }
    // Weathering: darker runs down the face (vertical strokes), and a pale
    // dusty bloom in the broad patches.
    let run = stroke(seed ^ 0x44, u, v, 5, 2);
    if run > 0.15 {
        c = scale(c, 1.0 - 0.16 * run);
    }
    let bloom = tile_fbm(seed ^ 0x55, u, v, 2, 2, 2);
    if bloom > 0.25 {
        c = mix(c, [0.93, 0.86, 0.76], (bloom - 0.25) * 0.45);
    }
    c
}

fn paint_sand(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // Broad patches of tone: the sand has its own weather.
    let mut c = scale(base, 1.0 + 0.09 * tile_fbm(seed, u, v, 2, 2, 2));
    // Wind ripples: a warped sine, which tiles because the phase advances a
    // whole number of cycles across the tile. The ripple is the stroke of the
    // sand — the wind laid it down in coherent bands, not in pixels.
    let warp = tile_fbm(seed ^ 0x22, u, v, 2, 2, 2);
    let ripple = ((v * 4.0 + warp * 0.8) * TAU).sin();
    c = scale(c, 1.0 + 0.055 * ripple);
    // Pebbles: coarse lattice cells, each with its own tone, and a dark rim
    // on the low side that reads as a shadow under the pebble.
    let cell = tile_noise(seed ^ 0x33, u, v, 5, 5);
    let tone = tile_noise(seed ^ 0x77, u, v, 3, 3);
    if cell > 0.15 {
        c = scale(c, 1.0 + 0.13 * tone);
        if cell < 0.30 {
            c = scale(c, 0.84);
        }
    }
    c
}

fn paint_gravel(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let mut c = paint_sand(base, seed, u, v);
    // Pebbles, harder: a coarse lattice at four to five cycles, each cell with
    // its own tone and a shadow under its low side. A wash floor is made of
    // stones, and a stone is eight pixels wide, not one.
    let cell = tile_noise(seed ^ 0x66, u, v, 4, 4);
    let tone = tile_noise(seed ^ 0x77, u, v, 5, 5);
    if cell > 0.10 {
        c = scale(c, 1.0 + 0.18 * tone);
        if cell < 0.28 {
            c = scale(c, 0.80);
        }
    }
    c
}

fn paint_plank(base: [f64; 3], seed: u64, variant: u32, u: f64, v: f64) -> [f64; 3] {
    // Four grammars, one per variant (D132). The wall used to stamp: every
    // variant carried the same four boards, the same gap heights and nails at
    // the same u, so the only difference between neighbouring blocks was a
    // noise seed — and the facade read as a grid of identical panels with the
    // dark nail marks repeated in the same arrangement (the D118 fourth open
    // item Kyle saw). The structure is now the variant's own: the board count,
    // the gap depth, the nail rhythm, the knots and the board-end seams. Only
    // the grain and the bleach stay noise.
    //
    // Every variant is a whole number of boards per tile, and the gap is drawn
    // at the head of every board, so the boards still tile seamlessly across
    // block boundaries: the tile's edges fall on a board boundary, and two
    // neighbouring blocks each draw their own gap line — the same picture real
    // siding makes where one board meets the next.
    let (boards, gap_hard, gap_soft): (f64, f64, f64) = match variant % 4 {
        1 => (3.0, 0.09, 0.16), // broad sawn boards, wide shadow gap
        // Narrow lining boards. The gap is 0.19 of a board — at 32 px a tile
        // and six boards, that is exactly one dark pixel row per gap, the same
        // weight the four-board gap carries; a tighter gap falls below the
        // pixel and the boards dissolve into one another.
        2 => (6.0, 0.19, 0.30),
        _ => (4.0, 0.07, 0.13), // the original four-board wall
    };
    let board = (v * boards).floor();
    let within = v * boards - board;
    // Each board has its own tone, so the wall is not one flat colour.
    let tone = tile_noise(seed ^ 0x11, 0.37, (board + 0.5) / boards, 1, 4);
    let mut c = scale(base, 1.0 + 0.12 * tone);
    // Grain: strokes along the board at two rates. The grain is the plank's
    // structure — long coherent lines the saw left behind — and the pressure
    // varies along the board, so a line fades out before the board ends.
    c = scale(c, 1.0 + 0.14 * stroke(seed ^ 0x22, u, v, 2, 9));
    c = scale(c, 1.0 + 0.06 * stroke(seed ^ 0x28, u, v, 3, 13));
    // The gap between boards.
    if within < gap_hard {
        c = scale(c, 0.55);
    } else if within < gap_soft {
        c = scale(c, 0.86);
    }
    // The nails: their rhythm belongs to the grammar. Two near the ends
    // (original), two set in from the ends (broad), one per narrow board, one
    // at the centre of each board — a different row of fasteners per variant.
    let nail_us: &[f64] = match variant % 4 {
        1 => &[0.20, 0.80],
        2 => &[0.09],
        3 => &[0.50],
        _ => &[0.09, 0.91],
    };
    let nail_v = (within - 0.5).abs();
    for &nu in nail_us {
        if (u - nu).abs() < 0.022 && nail_v < 0.12 {
            c = scale(c, 0.62);
        }
    }
    // The board-end seams (grammars 2 and 3): the end of a board lands
    // mid-tile — one seam on a seeded board for the narrow lining, a staggered
    // seam on every board for the short-board wall. The u stays clear of the
    // tile edge (0.25..0.75) so two neighbouring blocks never double a seam
    // into one thick line. A seam is a vertical dark line across the board's
    // own face, stopping at the gap.
    if variant % 4 >= 2 {
        let per_board = variant % 4 == 3;
        let seam_board = if per_board {
            board
        } else {
            let r = tile_noise(seed ^ 0x55, 0.61, 0.61, 1, 1) * 0.5 + 0.5;
            (r * boards).floor().min(boards - 1.0)
        };
        if board == seam_board && within > gap_soft {
            let frac = board_hash(seed, board);
            let seam_u = 0.25 + 0.50 * frac;
            if (u - seam_u).abs() < 0.012 {
                c = scale(c, 0.55);
            }
        }
    }
    // The knots (grammars 1 and 3): a dark core, a tight ring, and a soft halo
    // where the grain swells around it. The radius is 5.5 cm in both axes — a
    // knot is round in the wood, not in the tile — and the centre sits at the
    // board's middle, so it never crosses a gap or a tile edge.
    if variant % 4 == 1 || variant % 4 == 3 {
        let knot_count = if variant % 4 == 3 { 2 } else { 1 };
        for k in 0..knot_count {
            let r = board_hash(seed ^ (0x100 + k as u64), k as f64);
            let knot_board = (r * boards).floor().min(boards - 1.0);
            if board == knot_board {
                let ku = 0.32 + 0.36 * board_hash(seed ^ (0x200 + k as u64), k as f64);
                c = plank_knot(c, u, within, ku, boards);
            }
        }
    }
    // Sun fade: broad patches of bleach, and a stain where the water sat. The
    // silvered grammar (3) wears more bleach at a lower threshold — boards the
    // sun has greyed — which is a tone change inside the palette, not a new
    // colour.
    let silvered = variant % 4 == 3;
    let fade = tile_fbm(seed ^ 0x33, u, v, 2, 2, 2);
    let (fade_at, fade_k) = if silvered { (0.05, 0.75) } else { (0.15, 0.45) };
    if fade > fade_at {
        c = mix(c, [0.86, 0.8, 0.7], (fade - fade_at) * fade_k);
    }
    let stain = tile_fbm(seed ^ 0x44, u, v, 2, 3, 2);
    if stain < -0.30 {
        c = scale(c, 0.84);
    }
    c
}

/// A deterministic per-(seed, board) fraction in [0, 1): the stagger of a
/// board-end seam and the placement of a knot. SplitMix64, the same mixer the
/// variant hash uses, so the sequence differs per variant and per board.
fn board_hash(seed: u64, board: f64) -> f64 {
    let mut h = seed ^ (board as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h % 1000) as f64 / 1000.0
}

/// One knot on a board: `u` in tile units, `within` in board units (0 at the
/// board's head gap, 1 at its far edge), `ku` the knot's u centre, `boards`
/// the tile's board count so the knot stays round in metres.
fn plank_knot(c: [f64; 3], u: f64, within: f64, ku: f64, boards: f64) -> [f64; 3] {
    let du = (u - ku) / 0.055;
    let dw = (within - 0.55) / (0.055 * boards);
    let d = (du * du + dw * dw).sqrt();
    if d < 0.45 {
        scale(c, 0.50)
    } else if d < 1.0 {
        scale(c, 0.70 + 0.12 * d)
    } else if d < 1.5 {
        scale(c, 0.90)
    } else {
        c
    }
}

fn paint_bark(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // Ridges run up the trunk: vertical strokes at two rates, each with its
    // own pressure, so no two ridges are the same depth.
    let mut c = scale(base, 1.0 + 0.15 * stroke(seed, u, v, 5, 2));
    c = scale(c, 1.0 + 0.08 * stroke(seed ^ 0x2C, u, v, 7, 3));
    // Furrows: the dark valleys between ridges, deepest where the ridge is
    // shallowest.
    let furrow = tile_ridge(seed ^ 0x11, u, v, 5, 2);
    if furrow > 0.84 {
        c = scale(c, 0.66 + 0.20 * furrow);
    }
    // Flaking: pale patches where the bark has come away.
    let flake = tile_fbm(seed ^ 0x22, u, v, 3, 3, 2);
    if flake > 0.20 {
        c = mix(c, [0.72, 0.62, 0.52], (flake - 0.20) * 0.5);
    }
    c
}

fn paint_foliage(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // Clumps: coherent patches at the scale of a branch.
    let clump = tile_fbm(seed, u, v, 4, 4, 2);
    // Needles: directional strokes, the needle lying along the twig it grew
    // from, with the pressure of the clump behind it.
    let needle = stroke(seed ^ 0x11, u, v, 3, 8);
    let mut c = scale(base, 1.0 + 0.12 * clump + 0.10 * needle);
    // Gaps between the clumps read as shadow, not as black.
    if clump < -0.25 {
        c = scale(c, 0.68);
    } else if clump > 0.30 {
        c = mix(c, [0.62, 0.66, 0.48], (clump - 0.30) * 0.5);
    }
    c
}

fn paint_metal(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let sheet = tile_fbm(seed, u, v, 2, 2, 2);
    let mut c = scale(base, 1.0 + 0.10 * sheet);
    // Rust bleeds down the sheet: vertical strokes, broad where the bleed
    // started and finer below, which is why the pressure varies along it.
    let rust = stroke(seed ^ 0x11, u, v, 4, 2);
    if rust > -0.20 {
        c = mix(c, [0.62, 0.33, 0.2], (rust + 0.20) * 0.55);
    }
    // A seam and its rivets: a rolled sheet has a seam, and geometry is
    // allowed to be straight.
    if (v - 0.5).abs() < 0.03 {
        c = scale(c, 0.7);
    }
    let rivet_u = (u * 4.0).fract() - 0.5;
    let rivet_v = (v - 0.5) * 4.0;
    if rivet_u * rivet_u + rivet_v * rivet_v < 0.02 {
        c = scale(c, 1.18);
    }
    c
}

fn paint_glass(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // Dust gathers in coherent bands — a pane is cleaned from the bottom up,
    // and the grime stays where the hand does not reach.
    let dust = tile_fbm(seed, u, v, 2, 3, 2);
    let mut c = scale(base, 1.0 + 0.09 * dust);
    // A glint that runs diagonally and still tiles: the phase advances one
    // whole cycle across the tile in both directions.
    let glint = ((u + v) * TAU).sin();
    if glint > 0.85 {
        // D119: the glint was a cool white streak; warmed with the pane it
        // reads as daylight on glass instead of a cold artifact.
        c = mix(c, [0.99, 0.96, 0.88], 0.4);
    }
    // Dust gathered in the pane, as a smooth bump that wraps.
    let grime = 0.5 - 0.5 * (v * TAU).cos();
    if grime > 0.40 {
        c = mix(c, [0.74, 0.68, 0.6], (grime - 0.40) * 0.9);
    }
    c
}

fn paint_lamp(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let flicker = tile_fbm(seed, u, v, 2, 2, 2);
    // The glow is brightest at the middle: a radial field, the most coherent
    // structure a lamp has.
    let dx = u - 0.5;
    let dy = v - 0.5;
    let glow = (1.0 - (dx * dx + dy * dy) * 2.2).clamp(0.0, 1.0);
    let mut c = mix(scale(base, 0.72), scale(base, 1.14), glow);
    c = scale(c, 1.0 + 0.06 * flicker);
    // A dark frame so a lamp reads as an object.
    let edge = u.min(1.0 - u).min(v).min(1.0 - v);
    if edge < 0.07 {
        c = scale(c, 0.45);
    }
    c
}

fn paint_water(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let warp = tile_fbm(seed, u, v, 2, 2, 2);
    // Ripples: whole numbers of cycles, so the tile wraps. The ripple is the
    // water's structure — the wind laid it down in coherent bands.
    let ripple =
        ((u * 3.0 + warp * 0.9) * TAU).sin() * 0.06 + ((v * 4.0 + warp * 0.7) * TAU).sin() * 0.04;
    let depth = tile_fbm(seed ^ 0x11, u, v, 2, 2, 2);
    let mut c = scale(base, 1.0 + ripple + 0.10 * depth);
    // A pale sky reflection in bands.
    let glint = ((u * 2.0 + v * 3.0 + warp) * TAU).sin();
    if glint > 0.82 {
        c = mix(c, [0.86, 0.92, 0.9], 0.35);
    }
    c
}

fn paint_adobe(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let plaster = tile_fbm(seed, u, v, 2, 2, 2);
    let mut c = scale(base, 1.0 + 0.10 * plaster);
    // A crack network at two scales, the wide crack with a dark core that is
    // deepest where the ridge is deepest: the 08 swatch's cracked plaster,
    // and the reason the crack is a thresholded ridge and not a line.
    let crack = tile_ridge(seed ^ 0x11, u, v, 2, 2);
    if crack > 0.82 {
        c = scale(c, 0.58 + 0.28 * crack);
    }
    let hair = tile_ridge(seed ^ 0x18, u, v, 5, 5);
    if hair > 0.92 {
        c = scale(c, 0.78);
    }
    // Straw flecks: strokes in the matting's own direction, pale against the
    // plaster.
    let straw = stroke(seed ^ 0x22, u, v, 2, 8);
    if straw > 0.10 {
        c = mix(c, [0.88, 0.78, 0.56], (straw - 0.10) * 0.5);
    }
    // A patch where the plaster has come away.
    let patch = tile_fbm(seed ^ 0x33, u, v, 2, 2, 2);
    if patch > 0.20 {
        c = scale(c, 1.0 - 0.12 * patch);
    }
    c
}

fn paint_field(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // The soil between the rows: broad patches, the field's own weather. This
    // is the layer the eye reads from across the valley — a field is a
    // patchwork of tones before it is a pattern of lines — so it carries the
    // most weight of any layer here.
    let soil = tile_fbm(seed ^ 0x33, u, v, 2, 2, 2);
    // The rows a field is planted on. The furrow is a carrier — six cycles
    // across the tile — but its depth varies along the row and its phase
    // wanders with the soil, so it is a row of crops and not a printed grid.
    let depth = 0.40 + 0.60 * (0.5 + 0.5 * tile_fbm(seed ^ 0x44, u, v, 2, 2, 2));
    let wander = tile_fbm(seed, u, v, 2, 2, 2);
    let furrow = ((v * 6.0 + wander * 0.8) * TAU).sin();
    // Crops: strokes along the furrow, the pressure varying along the row, so
    // the crop thins where the soil gave out.
    let crop = stroke(seed ^ 0x11, u, v, 2, 6);
    let mut c = scale(
        base,
        1.0 + 0.13 * soil + (0.10 * crop + 0.06 * furrow) * depth,
    );
    // Bare soil between the rows.
    if furrow < -0.45 {
        c = mix(c, [0.55, 0.42, 0.3], 0.5);
    }
    c
}

/// An animal's coat. The hair lies along the body, so the strokes run along
/// `v` at two rates; the dappling is the low-frequency tone a groomed coat
/// has, and the dust is the trail.
fn paint_hide(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let mut c = scale(base, 1.0 + 0.12 * stroke(seed, u, v, 8, 2));
    c = scale(c, 1.0 + 0.07 * stroke(seed ^ 0x2C, u, v, 5, 3));
    // The undercoat shows where the dappling is deepest.
    let dapple = tile_fbm(seed ^ 0x11, u, v, 3, 3, 2);
    if dapple < -0.30 {
        c = scale(c, 0.84);
    }
    // Trail dust: a pale bloom that a horse picks up and never loses.
    let dust = tile_fbm(seed ^ 0x22, u, v, 2, 2, 2);
    if dust > 0.20 {
        c = mix(c, [0.80, 0.70, 0.60], (dust - 0.20) * 0.4);
    }
    c
}

/// Cloth and leather: two crossed thread directions, a sun fade and a stain.
/// It tiles because both thread directions have a whole number of cycles
/// across the tile.
fn paint_cloth(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // The weave: threads at eight cycles, which is a thread every four pixels
    // — fine, but coherent, and the wear below is what carries the structure.
    let warp = tile_noise(seed, u, v, 8, 2);
    let weft = tile_noise(seed ^ 0x11, u, v, 2, 8);
    let wear = tile_fbm(seed ^ 0x22, u, v, 2, 2, 2);
    let mut c = scale(base, 1.0 + 0.08 * warp + 0.08 * weft + 0.11 * wear);
    // Sun fade on the high side, a darker crease on the low side: broad
    // patches, because a garment fades where the sun reached it, not per
    // pixel.
    if wear > 0.20 {
        c = mix(c, [0.86, 0.8, 0.72], (wear - 0.20) * 0.45);
    } else if wear < -0.35 {
        c = scale(c, 0.84);
    }
    // A scuff: a thin dark line, as a rein or a buckle leaves.
    let scuff = tile_ridge(seed ^ 0x33, u, v, 4, 4);
    if scuff > 0.93 {
        c = scale(c, 0.76);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_twenty_nine_materials() {
        assert_eq!(MATERIALS.len(), 29);
    }

    #[test]
    fn material_names_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for m in MATERIALS.iter() {
            assert!(seen.insert(m.name), "{} appears twice", m.name);
        }
    }

    #[test]
    fn every_material_is_fully_opaque() {
        for m in MATERIALS.iter() {
            for variant in 0..VARIANTS {
                let px = paint(m, variant);
                assert_eq!(px.len(), TILE * TILE * 4);
                assert!(
                    px.chunks(4).all(|p| p[3] == 255),
                    "{} is not opaque",
                    m.name
                );
            }
        }
    }

    #[test]
    fn painting_is_deterministic() {
        for m in MATERIALS.iter() {
            let a = paint(m, 1);
            let b = paint(m, 1);
            assert_eq!(a, b, "{} is not deterministic", m.name);
        }
    }

    #[test]
    fn the_variants_differ() {
        for m in MATERIALS.iter() {
            let a = paint(m, 0);
            let b = paint(m, 1);
            assert_ne!(a, b, "{} paints the same tile for every variant", m.name);
        }
    }

    #[test]
    fn a_material_can_be_looked_up_by_name() {
        assert!(material("cap_rock").is_some());
        assert!(material("no_such_material").is_none());
    }

    /// The structure of a painted material: the share of its tonal variance
    /// that survives a step back, as a 4×4 box average, pooled over its
    /// variants — the same computation `check.rs` enforces. An independent
    /// pixel lattice keeps one sixteenth of its variance at that scale; a
    /// material painted in strokes and washes keeps most of it.
    fn structure(grids: &[Vec<f64>]) -> f64 {
        const K: usize = 4;
        let mut blocks = Vec::new();
        let mut lum = Vec::new();
        for g in grids {
            lum.extend_from_slice(g);
            let side = (g.len() as f64).sqrt() as usize;
            for by in 0..side / K {
                for bx in 0..side / K {
                    let mut s = 0.0;
                    for y in 0..K {
                        for x in 0..K {
                            s += g[(by * K + y) * side + bx * K + x];
                        }
                    }
                    blocks.push(s / (K * K) as f64);
                }
            }
        }
        let lmean = lum.iter().sum::<f64>() / lum.len() as f64;
        let bmean = blocks.iter().sum::<f64>() / blocks.len() as f64;
        let total = lum.iter().map(|l| (l - lmean) * (l - lmean)).sum::<f64>() / lum.len() as f64;
        let bvar = blocks
            .iter()
            .map(|b| (b - bmean) * (b - bmean))
            .sum::<f64>()
            / blocks.len() as f64;
        if total > 1e-9 {
            bvar / total
        } else {
            0.0
        }
    }

    fn luminance_grid(p: &[u8]) -> Vec<f64> {
        p.chunks(4)
            .map(|px| {
                (0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64) / 255.0
            })
            .collect()
    }

    #[test]
    fn no_material_is_a_fine_grid() {
        // Rule 2, measured: every material must carry its structure at the
        // scale of the block, not at the scale of the texel. The metric is
        // the one the build enforces (`check.rs`): the share of a material's
        // tonal variance that survives a step back, pooled over its variants.
        // An independent pixel lattice scores one sixteenth here, so the
        // floor is set above the worst a texel grid can score.
        for m in MATERIALS.iter() {
            let grids: Vec<Vec<f64>> = (0..VARIANTS)
                .map(|v| luminance_grid(&paint(m, v)))
                .collect();
            let s = structure(&grids);
            assert!(
                s >= crate::check::STRUCTURE_FLOOR,
                "{} scores {s:.3}: a texel grid fails rule 2",
                m.name
            );
        }
    }
}
