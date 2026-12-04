//! The rulebook, measured.
//!
//! A mood board cannot enforce anything; a build failure can
//! (`docs/ASSET-PIPELINE.md`). Each rule here is a measurement over the
//! generated pixels, and a material that breaks one fails the build.

use crate::atlas::Atlas;
use crate::materials::{MATERIALS, TILE};

/// The saturation cap (rule 3, "muted, not candy").
///
/// `docs/ASSET-PIPELINE.md` quotes 0.65, calibrated against the art
/// direction's hero palette. The approved canyon red `#b5502b` measures
/// **0.76** on its own, so a 0.65 cap would fail the very colour the
/// direction is built on. The cap is therefore set just above the palette's
/// most saturated approved colour: candy still fails, the canyon does not.
pub const SATURATION_CAP: f64 = 0.80;

/// How much worse the wrap seam may be than the roughest seam inside the
/// tile. 1.0 means the wrap is indistinguishable from the interior.
pub const SEAM_LIMIT: f64 = 1.25;

/// One material's measurements.
#[derive(Clone, Debug)]
pub struct MaterialReport {
    pub name: String,
    pub allows_green: bool,
    /// The share of pixels that are saturated green, 0..1.
    pub green: f64,
    /// Tonal variation relative to the tile's own brightness: the standard
    /// deviation of luminance over its mean. A flat material is ~0.
    pub variation: f64,
    /// Mean HSV saturation, 0..1.
    pub saturation: f64,
    /// How much worse the wrap seam is than an ordinary seam inside the
    /// tile. 1.0 means the wrap is indistinguishable from the interior.
    pub seam: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub materials: Vec<MaterialReport>,
    pub failures: Vec<String>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }

    /// The number of individual checks that ran.
    pub fn checks(&self) -> usize {
        // Four rules a material, plus one manifest check.
        self.materials.len() * 4 + 1
    }
}

fn luminance(p: &[u8]) -> f64 {
    (0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64) / 255.0
}

fn saturation(p: &[u8]) -> f64 {
    let (r, g, b) = (
        p[0] as f64 / 255.0,
        p[1] as f64 / 255.0,
        p[2] as f64 / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max <= 0.0 {
        0.0
    } else {
        (max - min) / max
    }
}

/// Is this pixel *saturated green*? Green is the dominant channel by a clear
/// margin and the pixel is bright enough to read as a colour rather than as
/// shadow.
pub fn is_saturated_green(p: &[u8]) -> bool {
    let (r, g, b) = (p[0] as f64, p[1] as f64, p[2] as f64);
    let max_other = r.max(b);
    g > 50.0 && g > max_other && (g - max_other) / g > 0.22
}

/// Run every rule over the atlas.
pub fn check_atlas(atlas: &Atlas) -> Report {
    let mut report = Report::default();

    for m in MATERIALS.iter() {
        let entry = atlas
            .manifest
            .material(m.name)
            .unwrap_or_else(|| panic!("{} is missing from the manifest", m.name));

        let mut green = 0usize;
        let mut pixels = 0usize;
        let mut lum = Vec::new();
        let mut sat_sum = 0.0;
        // The seam: the difference across the wrap, against the roughest
        // difference between two adjacent rows or columns *inside* the tile.
        // A structured texture (boards with gaps) has legitimate hard edges
        // inside it; what must not happen is the wrap being worse than the
        // worst of them.
        let mut seam_wrap = 0.0f64;
        let mut seam_inner = 0.0f64;

        for tile in &entry.tiles {
            let px = atlas.tile_pixels(tile);
            for p in px.chunks(4) {
                pixels += 1;
                if is_saturated_green(p) {
                    green += 1;
                }
                lum.push(luminance(p));
                sat_sum += saturation(p);
            }
            // The seam: the difference between the tile's first and last
            // column, against the difference between two ordinary adjacent
            // columns.
            let at = |x: usize, y: usize| -> [u8; 3] {
                let i = (y * TILE + x) * 4;
                [px[i], px[i + 1], px[i + 2]]
            };
            // Column pairs.
            let mut col_pairs = vec![0.0f64; TILE];
            for y in 0..TILE {
                for (x, pair) in col_pairs.iter_mut().enumerate().take(TILE - 1) {
                    *pair += diff(at(x, y), at(x + 1, y));
                }
                col_pairs[TILE - 1] += diff(at(TILE - 1, y), at(0, y));
            }
            for v in col_pairs.iter_mut() {
                *v /= TILE as f64;
            }
            let wrap_col = col_pairs[TILE - 1];
            let inner_col = col_pairs[..TILE - 1].iter().cloned().fold(0.0f64, f64::max);
            // Row pairs.
            let mut row_pairs = vec![0.0f64; TILE];
            for x in 0..TILE {
                for (y, pair) in row_pairs.iter_mut().enumerate().take(TILE - 1) {
                    *pair += diff(at(x, y), at(x, y + 1));
                }
                row_pairs[TILE - 1] += diff(at(x, TILE - 1), at(x, 0));
            }
            for v in row_pairs.iter_mut() {
                *v /= TILE as f64;
            }
            let wrap_row = row_pairs[TILE - 1];
            let inner_row = row_pairs[..TILE - 1].iter().cloned().fold(0.0f64, f64::max);
            seam_wrap = seam_wrap.max(wrap_col).max(wrap_row);
            seam_inner = seam_inner.max(inner_col).max(inner_row);
        }

        let mean = lum.iter().sum::<f64>() / lum.len() as f64;
        let var = lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f64>() / lum.len() as f64;
        let variation = if mean > 1e-6 { var.sqrt() / mean } else { 0.0 };
        let green_share = green as f64 / pixels as f64;
        let mean_sat = sat_sum / pixels as f64;
        let seam = seam_wrap / seam_inner.max(1e-6);

        if !m.allows_green && green > 0 {
            report.failures.push(format!(
                "{}: {} saturated-green pixels, and it is not allowed to be green ({})",
                m.name, green, m.note
            ));
        }
        if variation < 0.035 {
            report.failures.push(format!(
                "{}: tonal variation {variation:.4} — a flat material fails rule 2",
                m.name
            ));
        }
        if mean_sat > SATURATION_CAP {
            report.failures.push(format!(
                "{}: mean saturation {mean_sat:.3} is above the {SATURATION_CAP:.2} cap — candy fails rule 3",
                m.name
            ));
        }
        if seam > SEAM_LIMIT {
            report.failures.push(format!(
                "{}: the wrap seam is {seam:.2}x the roughest seam inside the tile — the texture does not tile",
                m.name
            ));
        }

        report.materials.push(MaterialReport {
            name: m.name.to_string(),
            allows_green: m.allows_green,
            green: green_share,
            variation,
            saturation: mean_sat,
            seam,
        });
    }

    // The manifest itself: every tile inside the atlas, none overlapping.
    let mut seen = std::collections::HashSet::new();
    for m in &atlas.manifest.materials {
        for t in &m.tiles {
            if !seen.insert((t.x, t.y)) {
                report
                    .failures
                    .push(format!("two tiles share the rectangle {},{}", t.x, t.y));
            }
            if t.x as usize + t.w as usize > atlas.manifest.width as usize
                || t.y as usize + t.h as usize > atlas.manifest.height as usize
            {
                report
                    .failures
                    .push(format!("tile {},{} leaves the atlas", t.x, t.y));
            }
        }
    }

    report
}

fn diff(a: [u8; 3], b: [u8; 3]) -> f64 {
    (a[0] as f64 - b[0] as f64).abs()
        + (a[1] as f64 - b[1] as f64).abs()
        + (a[2] as f64 - b[2] as f64).abs()
}

/// What a rendered picture measures. The art direction's own numbers are
/// measured from pictures, not judged by eye (D20).
#[derive(Clone, Debug)]
pub struct RenderReport {
    pub width: usize,
    pub height: usize,
    /// The share of pixels that are saturated green. The direction's target
    /// is 0.00% on everything but the irrigated valley.
    pub green: f64,
    pub mean: [f64; 3],
    pub mean_saturation: f64,
}

pub fn check_render(pixels: &[u8], width: usize, height: usize) -> RenderReport {
    let mut green = 0usize;
    let mut n = 0usize;
    let mut sum = [0.0f64; 3];
    let mut sat = 0.0;
    for p in pixels.chunks(4) {
        if p[3] == 0 {
            continue;
        }
        n += 1;
        if is_saturated_green(p) {
            green += 1;
        }
        sum[0] += p[0] as f64;
        sum[1] += p[1] as f64;
        sum[2] += p[2] as f64;
        sat += saturation(p);
    }
    let d = n.max(1) as f64;
    RenderReport {
        width,
        height,
        green: green as f64 / d,
        mean: [sum[0] / d / 255.0, sum[1] / d / 255.0, sum[2] / d / 255.0],
        mean_saturation: sat / d,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;

    #[test]
    fn the_generated_atlas_passes_every_rule() {
        let atlas = Atlas::build();
        let report = check_atlas(&atlas);
        assert!(
            report.passed(),
            "the atlas breaks the rulebook: {:#?}",
            report.failures
        );
        assert_eq!(report.materials.len(), MATERIALS.len());
    }

    #[test]
    fn a_green_material_is_caught() {
        let mut atlas = Atlas::build();
        // Paint a saturated green into a material that may not be green.
        let entry = atlas.manifest.material("desert_sand").unwrap().clone();
        let t = entry.tiles[0];
        let i = (t.y as usize * crate::atlas::ATLAS + t.x as usize) * 4;
        atlas.pixels[i] = 20;
        atlas.pixels[i + 1] = 200;
        atlas.pixels[i + 2] = 30;
        let report = check_atlas(&atlas);
        assert!(!report.passed());
        assert!(report.failures.iter().any(|f| f.contains("desert_sand")));
    }

    #[test]
    fn a_flat_material_is_caught() {
        let mut atlas = Atlas::build();
        let entry = atlas.manifest.material("adobe").unwrap().clone();
        for t in &entry.tiles {
            for y in 0..t.h {
                for x in 0..t.w {
                    let i = ((t.y + y) as usize * crate::atlas::ATLAS + (t.x + x) as usize) * 4;
                    atlas.pixels[i] = 190;
                    atlas.pixels[i + 1] = 140;
                    atlas.pixels[i + 2] = 100;
                }
            }
        }
        let report = check_atlas(&atlas);
        assert!(!report.passed());
        assert!(report.failures.iter().any(|f| f.contains("adobe")));
    }

    #[test]
    fn saturated_green_is_what_the_rule_says_it_is() {
        assert!(is_saturated_green(&[20, 200, 30]));
        assert!(!is_saturated_green(&[200, 200, 200]));
        assert!(
            !is_saturated_green(&[181, 76, 43]),
            "canyon red is not green"
        );
        assert!(
            !is_saturated_green(&[156, 154, 124]),
            "sage is not saturated green"
        );
        assert!(
            !is_saturated_green(&[10, 40, 12]),
            "a dark pixel is not a colour"
        );
    }

    #[test]
    fn the_field_is_green_and_the_water_is_teal() {
        // Green is a mechanic: the field has to read as green, and the water
        // as the blue-green that makes the valley worth finding.
        let atlas = Atlas::build();
        let report = check_atlas(&atlas);
        let field = report
            .materials
            .iter()
            .find(|m| m.name == "field_green")
            .unwrap();
        assert!(
            field.green > 0.05,
            "the field is not green: {}",
            field.green
        );

        let water_tile = atlas.manifest.material("water").unwrap().tiles[0];
        let px = atlas.tile_pixels(&water_tile);
        let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
        for p in px.chunks(4) {
            r += p[0] as f64;
            g += p[1] as f64;
            b += p[2] as f64;
        }
        assert!(b > r, "the water is not blue-green");
        assert!(g > r, "the water is not blue-green");
    }

    #[test]
    fn the_untended_ground_has_no_green_at_all() {
        let atlas = Atlas::build();
        let report = check_atlas(&atlas);
        for m in report.materials.iter().filter(|m| !m.allows_green) {
            assert_eq!(m.green, 0.0, "{} carries green", m.name);
        }
    }

    #[test]
    fn a_render_report_counts_green() {
        let pixels = vec![
            20, 200, 30, 255, // green
            181, 76, 43, 255, // red
            0, 0, 0, 0, // transparent, ignored
        ];
        let r = check_render(&pixels, 3, 1);
        assert!((r.green - 0.5).abs() < 1e-9);
    }
}
