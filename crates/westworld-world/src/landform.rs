//! The landform generator: **discrete features, not a noise field** (D19).
//!
//! A deterministic generator places mesas and buttes; each one has a flat
//! top, a steep riser, an optional erosion bench and a talus slope, and the
//! plain beneath them is a gentle fractal field. The generator can be asked
//! for a mesa *here*, *that wide*, with *a bench at that height* — which a
//! single tuned noise field cannot do.
//!
//! Three world rules from `docs/ART-DIRECTION.md` live here:
//!
//! - **W1 — green follows the water.** Green grows where the ground is lower
//!   than its surroundings (a drainage), and nowhere else.
//! - **W2 — every mesa wears a pale cap rock.** The top is bone-coloured
//!   sandstone and is never banded.
//! - **W3 — the strata are tilted.** Band boundaries are displaced by a slow
//!   warp, so a cliff face shows geology rather than a painted stripe.

use std::collections::HashMap;

use westworld_core::rng::SplitMix64;
use westworld_core::{block_id, BlockId};

use crate::noise::{fbm, hash2};

/// The plain's mean height. Everything else is measured from it.
pub const PLAIN_HEIGHT: f64 = 64.0;

/// Features are placed on a grid of this many blocks, so the world can be
/// generated for any coordinate without a global plan.
pub const FEATURE_CELL: i32 = 192;

/// How far a feature's influence reaches, as a multiple of its radius. The
/// talus slope ends at 2.4 radii, so a 3x3 neighbourhood of cells is always
/// enough to answer a column's height.
const REACH: f64 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureKind {
    /// Wide, flat-topped, with an erosion bench.
    Mesa,
    /// Narrow and tall, with no bench.
    Butte,
}

/// One landform feature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feature {
    pub kind: FeatureKind,
    pub x: f64,
    pub z: f64,
    /// The radius of the flat top.
    pub radius: f64,
    /// Height of the top above the plain.
    pub top: f64,
    /// Height of the erosion bench above the plain, when there is one.
    pub bench: Option<f64>,
}

impl Feature {
    /// The feature's height above the plain at normalised distance `t`
    /// (distance over radius), and which part of the profile that is.
    fn profile(&self, t: f64) -> (f64, Zone) {
        let top = self.top;
        match self.kind {
            FeatureKind::Butte => {
                if t <= 1.0 {
                    (top, Zone::Top)
                } else if t <= 1.18 {
                    // A sheer riser.
                    let k = (t - 1.0) / 0.18;
                    (top * (1.0 - k) + 4.0 * k, Zone::Riser)
                } else if t <= REACH {
                    // Talus: a slope down to the plain.
                    let k = (t - 1.18) / (REACH - 1.18);
                    (4.0 * (1.0 - k), Zone::Talus)
                } else {
                    (0.0, Zone::Plain)
                }
            }
            FeatureKind::Mesa => {
                let bench = self.bench.unwrap_or(top * 0.55);
                let talus_top = (bench * 0.35).max(2.0);
                if t <= 1.0 {
                    (top, Zone::Top)
                } else if t <= 1.12 {
                    let k = (t - 1.0) / 0.12;
                    (top * (1.0 - k) + bench * k, Zone::Riser)
                } else if t <= 1.38 {
                    (bench, Zone::Bench)
                } else if t <= 1.5 {
                    let k = (t - 1.38) / 0.12;
                    (bench * (1.0 - k) + talus_top * k, Zone::Riser)
                } else if t <= REACH {
                    let k = (t - 1.5) / (REACH - 1.5);
                    (talus_top * (1.0 - k), Zone::Talus)
                } else {
                    (0.0, Zone::Plain)
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    Plain,
    Talus,
    Riser,
    Bench,
    Top,
}

/// What a column is, which decides its surface material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    Plain,
    /// A wash: the ground is lower than its surroundings (W1).
    Drainage,
    /// The floor of a wash deep enough to hold water.
    Water,
    /// The irrigated strip beside the water — the only place a field grows.
    Field,
    Talus,
    Bench,
    MesaTop,
}

/// One column of the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    /// The y of the topmost solid block.
    pub top: u32,
    pub kind: ColumnKind,
    /// The material of the topmost solid block.
    pub surface: BlockId,
    /// How far below the plain this column was carved, in blocks.
    pub carve: f64,
}

/// How far below the surface of a column that holds groundwater the water
/// table sits (D58). Three blocks: dig the surface and two sub-surface
/// blocks dry, and the fourth weeps. The number is the whole of the well
/// mechanic's depth; it is a constant with a test that fails if it is
/// changed to break the contract.
pub const GROUNDWATER_DEPTH: i32 = 3;

impl Column {
    /// The y of this column's groundwater table: the highest y whose cell
    /// weeps when a player digs it out. `None` for the high and dry ground
    /// — talus, benches, mesa tops — where the water is not. The low ground
    /// of the plain holds it: plains, drains, washes and the irrigated
    /// strip beside a wash.
    pub fn groundwater_table(&self) -> Option<i32> {
        match self.kind {
            ColumnKind::Plain | ColumnKind::Drainage | ColumnKind::Water | ColumnKind::Field => {
                Some(self.top as i32 - GROUNDWATER_DEPTH)
            }
            ColumnKind::Talus | ColumnKind::Bench | ColumnKind::MesaTop => None,
        }
    }
}

/// A juniper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub x: i32,
    pub z: i32,
    /// The y of the lowest log block.
    pub base: u32,
    /// How many log blocks, from `base` upward.
    pub trunk: u32,
}

/// The landform generator.
#[derive(Clone, Debug)]
pub struct Landform {
    seed: u64,
    features: HashMap<(i32, i32), Vec<Feature>>,
    /// The levelled ground the town stands on, when there is a town.
    pad: Option<Pad>,
}

impl Landform {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            features: HashMap::new(),
            pad: None,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Level a pad for the town, or take it away again. A world with no
    /// town has no pad: `--no-town` is the negative control for every
    /// picture of the town (D38).
    pub fn set_pad(&mut self, pad: Option<Pad>) {
        self.pad = pad;
    }

    pub fn pad(&self) -> Option<Pad> {
        self.pad
    }

    /// The features whose cell is `(i, j)`. Deterministic in the seed.
    fn cell_features(&self, i: i32, j: i32) -> Vec<Feature> {
        let mut rng = SplitMix64::new(hash2(self.seed ^ 0x51ED_270B, i as i64, j as i64));
        let mut out = Vec::new();
        let centre_x = (i as f64 + 0.5) * FEATURE_CELL as f64;
        let centre_z = (j as f64 + 0.5) * FEATURE_CELL as f64;

        // The origin cell carries the first slice's landmarks, placed by
        // hand so the player has something to walk toward from the first
        // second: a butte close enough to read, and two mesas behind it. The
        // spawn point itself stays on open ground.
        if i == 0 && j == 0 {
            return vec![
                Feature {
                    kind: FeatureKind::Butte,
                    x: -34.0,
                    z: -28.0,
                    radius: 12.0,
                    top: 34.0,
                    bench: None,
                },
                Feature {
                    kind: FeatureKind::Mesa,
                    x: 78.0,
                    z: -66.0,
                    radius: 32.0,
                    top: 30.0,
                    bench: Some(17.0),
                },
                Feature {
                    kind: FeatureKind::Mesa,
                    x: -96.0,
                    z: 70.0,
                    radius: 36.0,
                    top: 26.0,
                    bench: Some(14.0),
                },
            ];
        }

        // One mesa per cell, most of the time.
        let near_origin = false;
        let roll = rng.below(100);
        if !near_origin && roll < 78 {
            let radius = rng.range_f64(24.0, 40.0);
            let top = rng.range_f64(22.0, 38.0);
            let bench = if rng.below(100) < 70 {
                Some(top * rng.range_f64(0.45, 0.62))
            } else {
                None
            };
            out.push(Feature {
                kind: FeatureKind::Mesa,
                x: centre_x + rng.range_f64(-40.0, 40.0),
                z: centre_z + rng.range_f64(-40.0, 40.0),
                radius,
                top,
                bench,
            });
        }
        // And sometimes a butte beside it.
        if !near_origin && rng.below(100) < 34 {
            out.push(Feature {
                kind: FeatureKind::Butte,
                x: centre_x + rng.range_f64(-70.0, 70.0),
                z: centre_z + rng.range_f64(-70.0, 70.0),
                radius: rng.range_f64(8.0, 14.0),
                top: rng.range_f64(30.0, 46.0),
                bench: None,
            });
        }
        out
    }

    /// Every feature that can reach the column at `(x, z)`.
    pub fn features_near(&mut self, x: i32, z: i32) -> Vec<Feature> {
        let ci = x.div_euclid(FEATURE_CELL);
        let cj = z.div_euclid(FEATURE_CELL);
        let mut out = Vec::new();
        for di in -1..=1 {
            for dj in -1..=1 {
                let key = (ci + di, cj + dj);
                if !self.features.contains_key(&key) {
                    let f = self.cell_features(key.0, key.1);
                    self.features.insert(key, f);
                }
                if let Some(f) = self.features.get(&key) {
                    out.extend(f.iter().copied());
                }
            }
        }
        out
    }

    /// The plain's height at `(x, z)`, before any feature or wash.
    fn plain_height(&self, x: f64, z: f64) -> f64 {
        let broad = fbm(self.seed ^ 0x0A11, x * 0.011, z * 0.011, 4);
        let detail = fbm(self.seed ^ 0x0B22, x * 0.07, z * 0.07, 3);
        PLAIN_HEIGHT + broad * 3.5 + detail * 1.1
    }

    /// How deep a wash cuts here, in blocks. Zero means "not a wash".
    fn wash_depth(&self, x: f64, z: f64) -> f64 {
        // A ridged field: the wash runs along the zero crossing of a slow
        // noise, which is what makes it a *line* through the country rather
        // than a blotch.
        let v = fbm(self.seed ^ 0x0C33, x * 0.0075, z * 0.0075, 3);
        let d = (-v - 0.12).max(0.0);
        (d * 26.0).min(3.2)
    }

    /// The strata band a block at this height belongs to (W3).
    ///
    /// The band index depends only on the height and a slow warp, so a band
    /// is continuous across a cliff face and across a chunk border. The warp
    /// is a gentle uniform tilt plus a slow noise: together they displace
    /// every band boundary by a couple of blocks across a cliff face, so the
    /// strata read as geology that has been tilted and eroded rather than as
    /// a layer cake of perfectly level painted stripes (W3).
    pub fn strata(&self, x: i32, y: i32, z: i32) -> BlockId {
        let warp = fbm(self.seed ^ 0x0D44, x as f64 * 0.005, z as f64 * 0.005, 2) * 13.0
            + x as f64 * 0.16
            + z as f64 * 0.10;
        let band = ((y as f64 + warp) / 3.0).floor() as i64;
        // The band *sequence* is a function of the band index alone, so the
        // same band is the same rock everywhere.
        let pick = hash2(self.seed ^ 0x0E55, band, 0) % 100;
        let red = block_id("red_sandstone");
        let light = block_id("strata_light");
        let dark = block_id("strata_dark");
        if pick < 52 {
            red
        } else if pick < 78 {
            light
        } else {
            dark
        }
    }

    /// One column of the world.
    pub fn column(&mut self, x: i32, z: i32) -> Column {
        let features = self.features_near(x, z);
        self.column_with(x, z, &features)
    }

    /// One column, given the features that can reach it. Chunk generation
    /// gathers the features once and calls this for every column.
    pub fn column_with(&self, x: i32, z: i32, features: &[Feature]) -> Column {
        let fx = x as f64;
        let fz = z as f64;
        let plain = self.plain_height(fx, fz);
        let wash = self.wash_depth(fx, fz);

        // The feature's height above the plain, and the zone it falls in.
        let mut lift = 0.0f64;
        let mut zone = Zone::Plain;
        for f in features {
            let dx = fx - f.x;
            let dz = fz - f.z;
            let dist = (dx * dx + dz * dz).sqrt();
            // A warped distance, so the outline is not a circle.
            let warp = fbm(self.seed ^ 0x0F66, fx * 0.045, fz * 0.045, 3) * 0.22;
            let t = (dist / f.radius) * (1.0 + warp);
            if t > REACH {
                continue;
            }
            let (h, z_) = f.profile(t);
            if h > lift {
                lift = h;
                zone = z_;
            }
        }

        // A wash does not cut through a mesa: it is a feature of the plain.
        let mut carve = if zone == Zone::Plain { wash } else { 0.0 };

        // The pad: inside it the ground is level and nothing is carved; in
        // the margin the country eases into it.
        let weight = self.pad.map_or(0.0, |p| p.weight(x, z));
        if weight > 0.0 {
            carve *= 1.0 - weight;
        }

        let natural = plain + lift - carve;
        let height = match self.pad {
            Some(pad) if weight > 0.0 => natural + (pad.height as f64 - natural) * weight,
            _ => natural,
        };
        let top = height.floor().max(1.0) as u32;

        let mut kind = match zone {
            Zone::Top => ColumnKind::MesaTop,
            Zone::Bench => ColumnKind::Bench,
            Zone::Riser => ColumnKind::Talus,
            Zone::Talus => ColumnKind::Talus,
            Zone::Plain => {
                if carve > 2.4 {
                    ColumnKind::Water
                } else if carve > 0.35 {
                    ColumnKind::Drainage
                } else if self.in_irrigated_strip(x, z, carve) {
                    ColumnKind::Field
                } else {
                    ColumnKind::Plain
                }
            }
        };
        // Inside the pad the ground is the town's own: no wash, no field, no
        // water — the street and the boardwalks are laid on it instead.
        if weight >= 1.0 {
            kind = ColumnKind::Plain;
            carve = 0.0;
        }

        let mut surface = match kind {
            ColumnKind::MesaTop => block_id("cap_rock"),
            ColumnKind::Bench => block_id("red_sandstone"),
            ColumnKind::Talus => block_id("talus"),
            ColumnKind::Water => block_id("wash_gravel"),
            ColumnKind::Drainage => {
                if carve > 1.2 {
                    block_id("sage_ground")
                } else {
                    block_id("wash_gravel")
                }
            }
            ColumnKind::Field => block_id("field"),
            ColumnKind::Plain => {
                // Alkali hardpan in patches, sand elsewhere.
                let patch = fbm(self.seed ^ 0x1077, fx * 0.02, fz * 0.02, 3);
                if patch > 0.28 {
                    block_id("hardpan")
                } else {
                    block_id("desert_sand")
                }
            }
        };
        if let Some(pad) = self.pad {
            if weight >= 1.0 {
                surface = pad.surface;
            }
        }

        Column {
            top,
            kind,
            surface,
            carve,
        }
    }

    /// Is this plain column in the irrigated strip beside a wash?
    ///
    /// Green is a mechanic, not a colour: it means water means life means you
    /// found the valley (D31). The strip is a *contiguous band* along the
    /// wash, in furrows, and nowhere else.
    fn in_irrigated_strip(&self, x: i32, z: i32, carve: f64) -> bool {
        if carve > 0.35 {
            return false;
        }
        // Only the valley around the spawn is irrigated in the first slice.
        let dx = x as f64 - 8.0;
        let dz = z as f64 - 8.0;
        if dx * dx + dz * dz > 60.0 * 60.0 {
            return false;
        }
        // The strip is where the wash is *about* to start: the field sits on
        // the bank, one step above the water.
        let near = self.wash_depth(x as f64 + 3.0, z as f64)
            + self.wash_depth(x as f64 - 3.0, z as f64)
            + self.wash_depth(x as f64, z as f64 + 3.0)
            + self.wash_depth(x as f64, z as f64 - 3.0);
        near > 0.5 && z.rem_euclid(3) != 0
    }

    /// The juniper at this grid cell, if there is one.
    ///
    /// Trees are placed on a coarse grid with a jitter, so two trees never
    /// share a cell and a chunk can find every tree that touches it by
    /// looking at the cells around it.
    pub fn tree_in_cell(&mut self, gx: i32, gz: i32) -> Option<Tree> {
        let h = hash2(self.seed ^ 0x1188, gx as i64, gz as i64);
        if h % 100 >= 24 {
            return None;
        }
        let x = gx * TREE_CELL + ((h >> 8) % TREE_CELL as u64) as i32;
        let z = gz * TREE_CELL + ((h >> 20) % TREE_CELL as u64) as i32;
        // A juniper does not grow through a boardwalk.
        if self.pad.is_some_and(|p| p.weight(x, z) > 0.0) {
            return None;
        }
        let col = self.column(x, z);
        // Junipers grow on the plain and on the banks of a wash — never on a
        // mesa top, never in the water, never in a field.
        match col.kind {
            ColumnKind::Plain | ColumnKind::Drainage => {}
            _ => return None,
        }
        if col.carve > 1.2 {
            return None;
        }
        // W1: the juniper follows the water. It grows on the wash and its
        // banks — within a few blocks of the wash line — and nowhere on the
        // open plain. Green scattered across the desert is a meadow in
        // disguise and reads as nothing; green beside the water means life,
        // and the player can read it as the place to find water. The wash is
        // a line through the country, so the check samples the wash depth at
        // the cell and a ring around it: if the wash runs within ~6 blocks,
        // one of those samples is on it.
        let xf = x as f64;
        let zf = z as f64;
        let mut near_water = self.wash_depth(xf, zf);
        for (dx, dz) in [
            (6.0, 0.0),
            (-6.0, 0.0),
            (0.0, 6.0),
            (0.0, -6.0),
            (4.25, 4.25),
            (-4.25, 4.25),
            (4.25, -4.25),
            (-4.25, -4.25),
        ] {
            near_water = near_water.max(self.wash_depth(xf + dx, zf + dz));
        }
        if near_water < 0.05 {
            return None;
        }
        let trunk = 2 + ((h >> 32) % 2) as u32;
        Some(Tree {
            x,
            z,
            base: col.top + 1,
            trunk,
        })
    }
}

/// The grid trees are placed on.
pub const TREE_CELL: i32 = 7;

/// How far a tree's leaves reach from its trunk.
pub const TREE_REACH: i32 = 2;

/// A flattened pad: the ground a town stands on.
///
/// A town cannot sit on rolling country — a boardwalk that steps, a door
/// half buried, a street that climbs. So the generator levels a rectangle
/// and eases the surrounding ground into it over `margin` blocks, which
/// keeps the pad from being a cliff. The pad is part of the *generator*
/// (D35): it is a function of the seed and the position, so the country
/// comes back with the town on it and no edit log has to remember it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pad {
    /// The pad's rectangle, inclusive.
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
    /// The y of the topmost ground block everywhere inside the pad.
    pub height: u32,
    /// How many blocks outside the rectangle the ground takes to ease in.
    pub margin: i32,
    /// The material of the pad's own ground.
    pub surface: BlockId,
}

impl Pad {
    /// How much of the pad this column is: `1.0` inside it, easing to `0.0`
    /// at `margin` blocks outside it. The easing is smoothstep, so the
    /// ground meets the pad tangentially rather than with a crease.
    pub fn weight(&self, x: i32, z: i32) -> f64 {
        let dx = (self.x0 - x).max(x - self.x1).max(0);
        let dz = (self.z0 - z).max(z - self.z1).max(0);
        if dx == 0 && dz == 0 {
            return 1.0;
        }
        let d = ((dx * dx + dz * dz) as f64).sqrt();
        if d >= self.margin as f64 {
            return 0.0;
        }
        let t = 1.0 - d / self.margin as f64;
        t * t * (3.0 - 2.0 * t)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    const SEED: u64 = westworld_core::DEFAULT_SEED;

    #[test]
    fn a_column_is_a_pure_function_of_its_position() {
        let mut a = Landform::new(SEED);
        let mut b = Landform::new(SEED);
        for i in 0..200 {
            let (x, z) = (i * 7 - 300, i * -5 + 120);
            assert_eq!(a.column(x, z), b.column(x, z));
        }
    }

    #[test]
    fn a_different_seed_is_a_different_country() {
        let mut a = Landform::new(SEED);
        let mut b = Landform::new(SEED + 1);
        let differs = (0..400).any(|i| a.column(i * 3, i * -11) != b.column(i * 3, i * -11));
        assert!(differs);
    }

    #[test]
    fn the_country_has_mesas_and_they_are_tall() {
        let mut l = Landform::new(SEED);
        let mut tallest = 0u32;
        for x in (-600..600).step_by(4) {
            for z in (-600..600).step_by(4) {
                tallest = tallest.max(l.column(x, z).top);
            }
        }
        assert!(
            tallest as f64 > PLAIN_HEIGHT + 20.0,
            "the tallest column is only {tallest}"
        );
    }

    #[test]
    fn a_mesa_top_is_flat_and_wears_cap_rock() {
        let mut l = Landform::new(SEED);
        // Find a mesa top and check the cap rock rule (W2).
        let mut checked = 0;
        for x in (-400..400).step_by(3) {
            for z in (-400..400).step_by(3) {
                let c = l.column(x, z);
                if c.kind == ColumnKind::MesaTop {
                    assert_eq!(c.surface, block_id("cap_rock"));
                    checked += 1;
                }
            }
        }
        assert!(checked > 50, "only {checked} mesa-top columns found");
    }

    #[test]
    fn cap_rock_is_never_one_of_the_banded_strata() {
        let l = Landform::new(SEED);
        let cap = block_id("cap_rock");
        for y in 0..200 {
            for x in [-500, -17, 0, 33, 400] {
                assert_ne!(l.strata(x, y, 0), cap);
            }
        }
    }

    #[test]
    fn the_strata_are_tilted_not_level() {
        // W3: the same height is not the same band everywhere.
        let l = Landform::new(SEED);
        let y = 70;
        let mut seen = std::collections::HashSet::new();
        for x in (-600..600).step_by(2) {
            seen.insert(l.strata(x, y, 0));
        }
        assert!(
            seen.len() > 1,
            "the strata at y={y} are one band everywhere"
        );
    }

    #[test]
    fn the_strata_are_continuous_over_a_short_distance() {
        // A band boundary is a slow warp, not noise: two columns a block
        // apart are nearly always the same rock.
        let l = Landform::new(SEED);
        let mut same = 0;
        let mut total = 0;
        for x in (-300..300).step_by(3) {
            for y in 40..90 {
                total += 1;
                if l.strata(x, y, 0) == l.strata(x + 1, y, 0) {
                    same += 1;
                }
            }
        }
        assert!(
            same as f64 / total as f64 > 0.85,
            "only {same}/{total} neighbouring columns share a band"
        );
    }

    #[test]
    fn green_is_rare_and_follows_the_water() {
        // W1: under 16% of the surface, and every bit of it near a wash.
        let mut l = Landform::new(SEED);
        let mut green = 0;
        let mut total = 0;
        let mut green_far_from_water = 0;
        for x in (-400..400).step_by(2) {
            for z in (-400..400).step_by(2) {
                let c = l.column(x, z);
                total += 1;
                let is_green =
                    c.surface == block_id("sage_ground") || c.surface == block_id("field");
                if is_green {
                    green += 1;
                    if c.kind == ColumnKind::Plain {
                        green_far_from_water += 1;
                    }
                }
            }
        }
        let share = green as f64 / total as f64;
        assert!(share < 0.16, "green covers {share:.3} of the surface");
        assert!(share > 0.0, "there is no green at all");
        assert_eq!(green_far_from_water, 0, "green grew on open plain");
    }

    #[test]
    fn junipers_follow_the_water() {
        // W1: the juniper is the only green, and it follows the water. Every
        // juniper must stand on or beside a wash; none may take root on the
        // open plain. Green scattered across the desert is a meadow in
        // disguise and means nothing — green beside the water means life, and
        // the player reads it as the place to find water.
        let mut l = Landform::new(SEED);
        let mut total = 0;
        let mut on_open_plain = 0;
        for gx in -40..40 {
            for gz in -40..40 {
                let Some(t) = l.tree_in_cell(gx, gz) else {
                    continue;
                };
                total += 1;
                let tx = t.x as f64;
                let tz = t.z as f64;
                // The wash must cut the ground within a few blocks of the trunk.
                let wash_nearby = (-8..=8).any(|dx| {
                    (-8..=8).any(|dz| l.wash_depth(tx + dx as f64, tz + dz as f64) > 0.0)
                });
                if !wash_nearby {
                    on_open_plain += 1;
                }
            }
        }
        assert!(total > 0, "there are no junipers at all");
        assert_eq!(
            on_open_plain, 0,
            "{on_open_plain} junipers stood on the open plain, away from every wash"
        );
    }

    #[test]
    fn a_wash_is_lower_than_its_banks() {
        let mut l = Landform::new(SEED);
        let mut found = None;
        for x in (-300..300).step_by(2) {
            for z in (-300..300).step_by(2) {
                let c = l.column(x, z);
                if c.kind == ColumnKind::Water {
                    found = Some((x, z, c));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        let (x, z, water) = found.expect("there is no water anywhere in the first slice");
        // A wash is a line, so some of the ring around it is the wash itself;
        // what matters is that the *banks* are higher. At least a third of a
        // ring eight blocks out must be above the water.
        let mut higher = 0;
        let mut total = 0;
        for k in 0..16 {
            let a = k as f64 * std::f64::consts::TAU / 16.0;
            let (dx, dz) = ((a.cos() * 8.0) as i32, (a.sin() * 8.0) as i32);
            total += 1;
            if l.column(x + dx, z + dz).top > water.top {
                higher += 1;
            }
        }
        assert!(
            higher * 3 >= total,
            "only {higher} of {total} points around the wash are above it"
        );
        // And the water really is the floor: it was carved, not lifted.
        assert!(water.carve > 2.4);
    }

    #[test]
    fn trees_grow_on_the_plain_and_not_on_mesa_tops() {
        let mut l = Landform::new(SEED);
        let mut trees = 0;
        for gx in -40..40 {
            for gz in -40..40 {
                if let Some(t) = l.tree_in_cell(gx, gz) {
                    trees += 1;
                    let c = l.column(t.x, t.z);
                    assert!(matches!(c.kind, ColumnKind::Plain | ColumnKind::Drainage));
                    assert_eq!(t.base, c.top + 1);
                }
            }
        }
        assert!(trees > 20, "only {trees} trees in 6400 cells");
    }

    #[test]
    fn no_column_is_above_the_section_height() {
        let mut l = Landform::new(SEED);
        for x in (-900..900).step_by(7) {
            for z in (-900..900).step_by(7) {
                let top = l.column(x, z).top;
                assert!(top < 200, "column at {x},{z} reaches {top}");
            }
        }
    }
}
