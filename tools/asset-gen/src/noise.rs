//! Deterministic, **tileable** noise for the texture painters.
//!
//! Every painter wraps at its edges, because a texture that does not tile
//! shows a seam every time two blocks sit side by side (`docs/ASSET-PIPELINE.md`).
//! The lattice therefore wraps at the tile's period.
//!
//! The other thing this file exists for: value noise on a square lattice
//! produces axis-aligned square features, and at low frequency those read as
//! *blocks*, not as material. Each octave is therefore **sheared by an
//! integer amount** — an integer shear keeps the noise tileable (the shift
//! across a tile edge stays a whole number of lattice cells) while
//! decorrelating the octave from the axes.

/// An integer hash of a lattice point.
fn hash(seed: u64, x: i64, y: i64) -> u64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = h.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn unit(seed: u64, x: i64, y: i64) -> f64 {
    (hash(seed, x, y) >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Periodic value noise in `[-1, 1]`.
///
/// `x` and `y` are tile coordinates in `[0, 1)`. `px` and `py` are the
/// lattice periods along each axis: the lattice wraps at exactly that many
/// cells, so the result tiles over the unit square.
pub fn tile_noise(seed: u64, x: f64, y: f64, px: u32, py: u32) -> f64 {
    let sx = x * px as f64;
    let sy = y * py as f64;
    let x0 = sx.floor();
    let y0 = sy.floor();
    let ix = x0 as i64;
    let iy = y0 as i64;
    let fx = smooth(sx - x0);
    let fy = smooth(sy - y0);
    let wrap = |v: i64, p: u32| v.rem_euclid(p as i64);
    let a = unit(seed, wrap(ix, px), wrap(iy, py));
    let b = unit(seed, wrap(ix + 1, px), wrap(iy, py));
    let c = unit(seed, wrap(ix, px), wrap(iy + 1, py));
    let d = unit(seed, wrap(ix + 1, px), wrap(iy + 1, py));
    let top = a + (b - a) * fx;
    let bottom = c + (d - c) * fx;
    (top + (bottom - top) * fy) * 2.0 - 1.0
}

/// A fractal sum of periodic noise, each octave sheared by an integer so the
/// octaves do not line up with the axes. Normalised to roughly `[-1, 1]`.
pub fn tile_fbm(seed: u64, x: f64, y: f64, px: u32, py: u32, octaves: u32) -> f64 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    let mut fx = px;
    let mut fy = py;
    for o in 0..octaves {
        // An integer shear of the sample point, which keeps the tile exact.
        let shear = (o as i64 + 1) * 3;
        let sx = x + (shear as f64 / fx as f64);
        let sy = y + (shear as f64 / fy as f64);
        sum += amp * tile_noise(seed.wrapping_add(o as u64 * 0x9E37), sx, sy, fx, fy);
        norm += amp;
        amp *= 0.5;
        fx *= 2;
        fy *= 2;
    }
    sum / norm
}

/// A ridged periodic noise in `[0, 1]`: sharp valleys, which is what a crack
/// or a scratch looks like.
pub fn tile_ridge(seed: u64, x: f64, y: f64, px: u32, py: u32) -> f64 {
    1.0 - tile_noise(seed, x, y, px, py).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_noise_tiles_exactly() {
        // A shift of one whole tile must give the same value.
        for i in 0..64 {
            let x = i as f64 / 64.0;
            let y = (i as f64 * 0.37) % 1.0;
            let a = tile_noise(7, x, y, 4, 4);
            let b = tile_noise(7, x + 1.0, y, 4, 4);
            let c = tile_noise(7, x, y + 1.0, 4, 4);
            assert!((a - b).abs() < 1e-9, "x does not wrap: {a} against {b}");
            assert!((a - c).abs() < 1e-9, "y does not wrap: {a} against {c}");
        }
    }

    #[test]
    fn the_fractal_tiles_too() {
        for i in 0..32 {
            let x = i as f64 / 32.0;
            let y = (i as f64 * 0.61) % 1.0;
            let a = tile_fbm(11, x, y, 4, 4, 4);
            let b = tile_fbm(11, x + 1.0, y, 4, 4, 4);
            assert!((a - b).abs() < 1e-9, "the sheared octave broke tiling");
        }
    }

    #[test]
    fn the_noise_stays_in_range() {
        for i in 0..2000 {
            let x = (i as f64 * 0.0137) % 1.0;
            let y = (i as f64 * 0.0293) % 1.0;
            let v = tile_noise(3, x, y, 8, 8);
            assert!((-1.0..=1.0).contains(&v));
            let f = tile_fbm(3, x, y, 4, 4, 5);
            assert!((-1.0..=1.0).contains(&f));
            let r = tile_ridge(3, x, y, 4, 4);
            assert!((0.0..=1.0).contains(&r));
        }
    }

    #[test]
    fn a_different_seed_is_a_different_field() {
        let a: Vec<f64> = (0..40)
            .map(|i| tile_noise(1, i as f64 / 40.0, 0.3, 4, 4))
            .collect();
        let b: Vec<f64> = (0..40)
            .map(|i| tile_noise(2, i as f64 / 40.0, 0.3, 4, 4))
            .collect();
        assert!(a.iter().zip(&b).any(|(x, y)| (x - y).abs() > 1e-6));
    }

    #[test]
    fn the_field_is_not_flat() {
        let values: Vec<f64> = (0..200)
            .map(|i| tile_fbm(5, (i % 20) as f64 / 20.0, (i / 20) as f64 / 10.0, 4, 4, 4))
            .collect();
        let min = values.iter().cloned().fold(f64::MAX, f64::min);
        let max = values.iter().cloned().fold(f64::MIN, f64::max);
        assert!(max - min > 0.2, "the field is nearly flat: {min}..{max}");
    }
}
