//! The palette and the painters.
//!
//! The art direction is five rules (`docs/ART-DIRECTION.md`), and this file is
//! where three of them become code: no saturated green on untended ground,
//! hand-painted textures rather than pixel art, and weathering in every
//! texture. `check.rs` measures the result; a material that breaks a rule
//! fails the build.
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

/// The palette. Twenty-seven materials, four variants each — 108 tiles.
pub const MATERIALS: [Material; 27] = [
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
        hex: 0xd8b98a,
        kind: Kind::CapRock,
        allows_green: false,
        note: "W2: the mesa's bone cap rock, never banded",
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
        note: "frontier boards",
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
        hex: 0xa8c0be,
        kind: Kind::Glass,
        allows_green: false,
        note: "window glass",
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
        hex: 0xdcc09a,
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
];

/// A material by name. The tests use it to check the table is what the
/// painters expect; nothing in the generator needs a lookup by name.
#[cfg(test)]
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
            let c = match m.kind {
                Kind::Rock => paint_rock(base, seed, u, v, true),
                Kind::CapRock => paint_rock(base, seed, u, v, false),
                Kind::Sand => paint_sand(base, seed, u, v),
                Kind::Gravel => paint_gravel(base, seed, u, v),
                Kind::Plank => paint_plank(base, seed, u, v),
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
/// as geology; the cap rock is painted without it (W2).
fn paint_rock(base: [f64; 3], seed: u64, u: f64, v: f64, banded: bool) -> [f64; 3] {
    let blotch = tile_fbm(seed, u, v, 3, 4, 4);
    let grain = tile_fbm(seed ^ 0x11, u, v, 14, 14, 3);
    let mut c = scale(base, 1.0 + 0.15 * blotch + 0.07 * grain);
    if banded {
        // Bands run horizontally, so the noise is stretched along u.
        let band = tile_fbm(seed ^ 0x22, u, v, 2, 9, 3);
        c = scale(c, 1.0 + 0.11 * band);
    }
    // Cracks: the ridged noise's valleys, thresholded to thin lines.
    let crack = tile_ridge(seed ^ 0x33, u, v, 5, 5);
    if crack > 0.94 {
        c = scale(c, 0.74);
    }
    // Weathering: darker runs down the face, and a paler dusty bloom.
    let run = tile_fbm(seed ^ 0x44, u, v, 9, 2, 3);
    if run > 0.3 {
        c = scale(c, 0.88);
    }
    let bloom = tile_fbm(seed ^ 0x55, u, v, 4, 4, 3);
    if bloom > 0.45 {
        c = mix(c, [0.93, 0.86, 0.76], (bloom - 0.45) * 0.5);
    }
    c
}

fn paint_sand(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let blotch = tile_fbm(seed, u, v, 3, 3, 4);
    let grain = tile_fbm(seed ^ 0x11, u, v, 18, 18, 2);
    // Wind ripples: a warped sine, which tiles because the phase is a whole
    // number of cycles across the tile.
    let warp = tile_fbm(seed ^ 0x22, u, v, 3, 3, 2);
    // The phase advances a whole number of cycles across the tile, so the
    // ripple wraps.
    let ripple = ((v * 5.0 + warp * 0.6) * TAU).sin() * 0.035;
    let mut c = scale(base, 1.0 + 0.10 * blotch + 0.06 * grain + ripple);
    // A few darker pebbles and a few pale ones.
    let pebble = tile_noise(seed ^ 0x33, u, v, 11, 11);
    if pebble > 0.72 {
        c = scale(c, 0.86);
    } else if pebble < -0.78 {
        c = mix(c, [0.95, 0.9, 0.82], 0.35);
    }
    c
}

fn paint_gravel(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let mut c = paint_sand(base, seed, u, v);
    // Pebbles: cells of a coarse lattice, each with its own tone.
    let cell = tile_noise(seed ^ 0x66, u, v, 7, 7);
    let tone = tile_noise(seed ^ 0x77, u, v, 13, 13);
    if cell > 0.25 {
        c = scale(c, 1.0 + 0.16 * tone);
        // A dark rim on the low side reads as a shadow under the pebble.
        if cell < 0.34 {
            c = scale(c, 0.82);
        }
    }
    c
}

fn paint_plank(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    const BOARDS: f64 = 4.0;
    let board = (v * BOARDS).floor();
    let within = v * BOARDS - board;
    // Each board has its own tone, so the wall is not one flat colour.
    let tone = tile_noise(seed ^ 0x11, 0.37, (board + 0.5) / BOARDS, 1, 4);
    let mut c = scale(base, 1.0 + 0.10 * tone);
    // Grain runs along the board.
    let grain = tile_fbm(seed ^ 0x22, u, v, 2, 26, 3);
    c = scale(c, 1.0 + 0.12 * grain);
    // The gap between boards.
    if within < 0.07 {
        c = scale(c, 0.55);
    } else if within < 0.13 {
        c = scale(c, 0.86);
    }
    // Nails near the ends of each board.
    let nail_u = (u - 0.09).abs().min((u - 0.91).abs());
    let nail_v = (within - 0.5).abs();
    if nail_u < 0.022 && nail_v < 0.12 {
        c = scale(c, 0.62);
    }
    // Sun fade and a stain.
    let fade = tile_fbm(seed ^ 0x33, u, v, 3, 3, 3);
    if fade > 0.35 {
        c = mix(c, [0.86, 0.8, 0.7], (fade - 0.35) * 0.45);
    }
    let stain = tile_fbm(seed ^ 0x44, u, v, 2, 2, 3);
    if stain < -0.45 {
        c = scale(c, 0.84);
    }
    c
}

fn paint_bark(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // Ridges run up the trunk.
    let ridge = tile_fbm(seed, u, v, 10, 2, 3);
    let furrow = tile_ridge(seed ^ 0x11, u, v, 9, 2);
    let mut c = scale(base, 1.0 + 0.16 * ridge);
    if furrow > 0.86 {
        c = scale(c, 0.66);
    }
    let flake = tile_fbm(seed ^ 0x22, u, v, 5, 5, 2);
    if flake > 0.4 {
        c = mix(c, [0.72, 0.62, 0.52], (flake - 0.4) * 0.5);
    }
    c
}

fn paint_foliage(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let clump = tile_fbm(seed, u, v, 5, 5, 3);
    let needle = tile_fbm(seed ^ 0x11, u, v, 16, 16, 2);
    let mut c = scale(base, 1.0 + 0.14 * clump + 0.10 * needle);
    // Gaps between the clumps read as shadow, not as black.
    if clump < -0.3 {
        c = scale(c, 0.68);
    } else if clump > 0.4 {
        c = mix(c, [0.62, 0.66, 0.48], (clump - 0.4) * 0.5);
    }
    c
}

fn paint_metal(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let sheet = tile_fbm(seed, u, v, 3, 3, 3);
    let mut c = scale(base, 1.0 + 0.10 * sheet);
    // Rust bleeds down the sheet.
    let rust = tile_fbm(seed ^ 0x11, u, v, 8, 2, 3);
    if rust > 0.05 {
        c = mix(c, [0.62, 0.33, 0.2], (rust - 0.05) * 0.75);
    }
    // A seam and its rivets.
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
    let dust = tile_fbm(seed, u, v, 3, 3, 3);
    let mut c = scale(base, 1.0 + 0.07 * dust);
    // A glint that runs diagonally and still tiles: the phase advances one
    // whole cycle across the tile in both directions.
    let glint = ((u + v) * TAU).sin();
    if glint > 0.9 {
        c = mix(c, [0.97, 0.97, 0.94], 0.45);
    }
    // Dust gathered in the pane, as a smooth bump that wraps.
    let grime = 0.5 - 0.5 * (v * TAU).cos();
    if grime > 0.55 {
        c = mix(c, [0.74, 0.68, 0.6], (grime - 0.55) * 0.9);
    }
    c
}

fn paint_lamp(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let flicker = tile_fbm(seed, u, v, 4, 4, 3);
    // The glow is brightest at the middle.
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
    let warp = tile_fbm(seed, u, v, 3, 3, 3);
    // Ripples: whole numbers of cycles, so the tile wraps.
    let ripple =
        ((u * 3.0 + warp * 0.9) * TAU).sin() * 0.06 + ((v * 4.0 + warp * 0.7) * TAU).sin() * 0.04;
    let depth = tile_fbm(seed ^ 0x11, u, v, 2, 2, 3);
    let mut c = scale(base, 1.0 + ripple + 0.10 * depth);
    // A pale sky reflection in bands.
    let glint = ((u * 2.0 + v * 3.0 + warp) * TAU).sin();
    if glint > 0.82 {
        c = mix(c, [0.86, 0.92, 0.9], 0.35);
    }
    c
}

fn paint_adobe(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let plaster = tile_fbm(seed, u, v, 3, 3, 4);
    let mut c = scale(base, 1.0 + 0.12 * plaster);
    // Cracks in the plaster.
    let crack = tile_ridge(seed ^ 0x11, u, v, 4, 4);
    if crack > 0.93 {
        c = scale(c, 0.72);
    }
    // Straw flecks.
    let straw = tile_noise(seed ^ 0x22, u, v, 17, 17);
    if straw > 0.7 {
        c = mix(c, [0.88, 0.78, 0.56], 0.4);
    }
    // A patch where the plaster has come away.
    let patch = tile_fbm(seed ^ 0x33, u, v, 3, 3, 2);
    if patch > 0.5 {
        c = scale(c, 0.86);
    }
    c
}

fn paint_field(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    // Furrows: whole numbers of cycles across the tile.
    let furrow = (v * 8.0 * TAU).sin();
    let crop = tile_fbm(seed, u, v, 12, 12, 2);
    let mut c = scale(base, 1.0 + 0.10 * furrow + 0.10 * crop);
    // Bare soil between the rows.
    if furrow < -0.55 {
        c = mix(c, [0.55, 0.42, 0.3], 0.55);
    }
    c
}

/// An animal's coat. The hair lies along the body, so the noise is stretched
/// along `v`; the dappling is the low-frequency tone a groomed coat has, and
/// the dust is the trail.
fn paint_hide(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let hair = tile_fbm(seed, u, v, 14, 3, 3);
    let dapple = tile_fbm(seed ^ 0x11, u, v, 4, 4, 3);
    let mut c = scale(base, 1.0 + 0.11 * hair + 0.10 * dapple);
    // The undercoat shows where the dappling is deepest.
    if dapple < -0.45 {
        c = scale(c, 0.84);
    }
    // Trail dust: a paler bloom that a horse picks up and never loses.
    let dust = tile_fbm(seed ^ 0x22, u, v, 3, 3, 3);
    if dust > 0.4 {
        c = mix(c, [0.80, 0.70, 0.60], (dust - 0.4) * 0.4);
    }
    c
}

/// Cloth and leather: two crossed thread directions, a sun fade and a stain.
/// It tiles because both thread directions have a whole number of cycles
/// across the tile.
fn paint_cloth(base: [f64; 3], seed: u64, u: f64, v: f64) -> [f64; 3] {
    let warp = tile_noise(seed, u, v, 16, 2);
    let weft = tile_noise(seed ^ 0x11, u, v, 2, 16);
    let wear = tile_fbm(seed ^ 0x22, u, v, 4, 4, 3);
    let mut c = scale(base, 1.0 + 0.08 * warp + 0.08 * weft + 0.09 * wear);
    // Sun fade on the high side, a darker crease on the low side.
    if wear > 0.42 {
        c = mix(c, [0.86, 0.80, 0.72], (wear - 0.42) * 0.4);
    } else if wear < -0.5 {
        c = scale(c, 0.84);
    }
    // A scuff: a thin dark line, as a rein or a buckle leaves.
    let scuff = tile_ridge(seed ^ 0x33, u, v, 5, 5);
    if scuff > 0.95 {
        c = scale(c, 0.76);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_twenty_seven_materials() {
        assert_eq!(MATERIALS.len(), 27);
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
}
