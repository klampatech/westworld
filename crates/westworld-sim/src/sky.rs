//! The sky's own curve: how much of the day is light, as a pure function of
//! the hour.
//!
//! The clock (`westworld-server::clock`) says what time it is; this says what
//! the *sky* makes of it. It is Layer 1 (D2): nothing here knows what a
//! western is — a body warming under a sun would feel at home in any survival
//! game — so it lives beside hunger and thirst in the sim, where the curves
//! are tunable and tested.
//!
//! The curve is deliberately the *same shape* the climate already uses (D59):
//! a half-cosine pinned to the clock, 0.0 at midnight and 1.0 at noon, with
//! the light carried through the night at a floor rather than cut to nothing.
//! A sky that went fully black at night would be a different art direction
//! than the one the atlas was painted for (D25); the floor is what keeps the
//! night a *western* night — violet shade, warm lamplight, stars a person
//! could imagine — rather than a void.
//!
//! Every constant here has a test that fails if it is changed to break the
//! contract, the way `survival.rs`'s do.

/// How much light the night carries, as a share of the noon sun. The floor is
/// not zero on purpose: a night with no light in it is a different game, and
/// the shade's violet is the night's own colour, not its absence.
pub const NIGHT_FLOOR: f32 = 0.18;

/// How much of the hour is light: 0.0 at midnight, 1.0 at noon, a half-cosine
/// in between. This is the same curve the climate's exposure uses (D59), so
/// the sky and the thirst curve cannot disagree about what time it is.
pub fn daylight(hour: f32) -> f32 {
    let phase = (hour / 24.0) * std::f32::consts::TAU - std::f32::consts::PI;
    // The half-cosine: cos of the phase, shifted so noon is 1 and midnight
    // is -1, then normalised to 0..1.
    let sun = (phase.cos() * 0.5 + 0.5).clamp(0.0, 1.0);
    NIGHT_FLOOR + (1.0 - NIGHT_FLOOR) * sun
}

/// Is the sky carrying the night's floor rather than the day's sun? The
/// crudest possible reading, and the server's: six to six is day (the clock's
/// own `is_night`, one reading of it).
pub fn is_night(hour: f32) -> bool {
    !(6.0..18.0).contains(&hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noon_is_the_brightest_hour() {
        let mut best = (0.0f32, 0.0f32);
        for i in 0..2400 {
            let hour = i as f32 * 0.01;
            let light = daylight(hour);
            if light > best.1 {
                best = (hour, light);
            }
        }
        assert!(
            (best.0 - 12.0).abs() < 0.05,
            "the brightest hour is not noon: {:?}",
            best
        );
        assert!((best.1 - 1.0).abs() < 1e-3, "noon is not full light");
    }

    #[test]
    fn midnight_is_the_darkest_hour_and_never_black() {
        let mut worst = (0.0f32, f32::MAX);
        for i in 0..2400 {
            let hour = i as f32 * 0.01;
            let light = daylight(hour);
            if light < worst.1 {
                worst = (hour, light);
            }
        }
        assert!(
            (worst.0 - 0.0).abs() < 0.05 || (worst.0 - 24.0).abs() < 0.05,
            "the darkest hour is not midnight: {:?}",
            worst
        );
        // The floor is the night's own light: never zero, never below it.
        assert!((worst.1 - NIGHT_FLOOR).abs() < 1e-3);
        const _: () = assert!(NIGHT_FLOOR > 0.0 && NIGHT_FLOOR < 1.0);
    }

    #[test]
    fn the_curve_never_leaves_its_band() {
        for i in 0..2400 {
            let hour = i as f32 * 0.01;
            let light = daylight(hour);
            assert!(
                (NIGHT_FLOOR - 1e-6..=1.0 + 1e-6).contains(&light),
                "the light left its band at hour {hour}: {light}"
            );
        }
    }

    #[test]
    fn the_curve_is_symmetric_around_noon() {
        // Morning and afternoon are the same light: the curve is pinned to
        // the clock, not to a renderer's idea of the sun's path.
        for i in 1..12 {
            let morning = daylight(12.0 - i as f32);
            let afternoon = daylight(12.0 + i as f32);
            assert!(
                (morning - afternoon).abs() < 1e-4,
                "hour {} and {} disagree: {} vs {}",
                12.0 - i as f32,
                12.0 + i as f32,
                morning,
                afternoon
            );
        }
    }

    #[test]
    fn the_night_flag_is_the_clocks_own_reading() {
        assert!(!is_night(12.0));
        assert!(!is_night(6.0));
        assert!(is_night(18.0));
        assert!(is_night(2.0));
    }
}
