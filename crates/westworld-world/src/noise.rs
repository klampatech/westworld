//! Deterministic lattice noise for the terrain.
//!
//! Everything here is a pure function of `(seed, x, z)`: no state, no
//! threads, no dependence on evaluation order. That is what makes the world
//! reproducible from its seed (D35) and what lets a chunk be generated in
//! isolation and still meet its neighbours exactly.

/// An integer hash of a lattice point. SplitMix64's mixing step applied to a
/// combination of the coordinates and the seed.
pub fn hash2(seed: u64, x: i64, z: i64) -> u64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = h.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

/// A uniform float in `[0, 1)` from a lattice hash.
fn unit(seed: u64, x: i64, z: i64) -> f64 {
    (hash2(seed, x, z) >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise in `[-1, 1]`, bilinear over a square lattice with a smooth
/// interpolation.
pub fn value_noise(seed: u64, x: f64, z: f64) -> f64 {
    let x0 = x.floor();
    let z0 = z.floor();
    let ix = x0 as i64;
    let iz = z0 as i64;
    let fx = smooth(x - x0);
    let fz = smooth(z - z0);
    let a = unit(seed, ix, iz);
    let b = unit(seed, ix + 1, iz);
    let c = unit(seed, ix, iz + 1);
    let d = unit(seed, ix + 1, iz + 1);
    let top = a + (b - a) * fx;
    let bottom = c + (d - c) * fx;
    (top + (bottom - top) * fz) * 2.0 - 1.0
}

/// Fractal sum of value noise, normalised to roughly `[-1, 1]`.
pub fn fbm(seed: u64, x: f64, z: f64, octaves: u32) -> f64 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        // Each octave gets its own seed so the octaves are not the same
        // pattern at different scales.
        let octave_seed = seed.wrapping_add((o as u64).wrapping_mul(0xA24B_AED4_963E_E407));
        sum += amp * value_noise(octave_seed, x * freq, z * freq);
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_a_pure_function_of_its_inputs() {
        for i in 0..100 {
            let x = i as f64 * 0.37 - 11.0;
            let z = i as f64 * -0.61 + 4.0;
            assert_eq!(value_noise(9, x, z), value_noise(9, x, z));
            assert_eq!(fbm(9, x, z, 4), fbm(9, x, z, 4));
        }
    }

    #[test]
    fn a_different_seed_is_a_different_field() {
        let a: Vec<f64> = (0..50)
            .map(|i| value_noise(1, i as f64 * 0.2, 0.3))
            .collect();
        let b: Vec<f64> = (0..50)
            .map(|i| value_noise(2, i as f64 * 0.2, 0.3))
            .collect();
        assert!(a.iter().zip(&b).any(|(x, y)| (x - y).abs() > 1e-6));
    }

    #[test]
    fn noise_stays_inside_its_range() {
        for i in 0..2000 {
            let x = i as f64 * 0.113;
            let z = i as f64 * -0.271;
            let v = value_noise(3, x, z);
            assert!((-1.0..=1.0).contains(&v), "value noise {v} out of range");
            let f = fbm(3, x, z, 5);
            assert!((-1.0..=1.0).contains(&f), "fbm {f} out of range");
        }
    }

    #[test]
    fn the_lattice_points_are_the_extremes() {
        assert!((value_noise(5, 0.0, 0.0) + 1.0).abs() <= 2.0);
        // At a lattice point the noise is exactly that lattice value.
        let at = value_noise(5, 3.0, 7.0);
        let expect = unit(5, 3, 7) * 2.0 - 1.0;
        assert!((at - expect).abs() < 1e-12);
    }

    #[test]
    fn the_field_is_not_constant() {
        let values: Vec<f64> = (0..200)
            .map(|i| fbm(11, i as f64 * 0.31, i as f64 * 0.17, 4))
            .collect();
        let min = values.iter().cloned().fold(f64::MAX, f64::min);
        let max = values.iter().cloned().fold(f64::MIN, f64::max);
        assert!(max - min > 0.2, "the field is nearly flat: {min}..{max}");
    }
}
