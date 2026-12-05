//! Heat and dust — the west's climate as a survival pressure (D59).
//!
//! Layer 1 belongs in `westworld-sim` (a heat curve would feel at home in
//! any survival game); the *west's* climate — the hour the sun charges the
//! body, the afternoon the dust storms blow — is the server's, because the
//! clock is the server's (D50) and a schedule has to be a schedule *of*
//! something. This module is the server's half: the sun's share of the hour,
//! the storm's share of the day, and the pressure a hot body pays for water.
//!
//! The contract, in one place:
//!
//! - the **sun's share** of the hour is a curve: 0.0 at night, rising to
//!   1.0 at noon and back down to the evening. It is a pure function of the
//!   hour, so a proof can pin it;
//! - the **storm** is scheduled on the clock, the way the townsman's day is
//!   (D49): a fixed window of the afternoon, every day, deterministic and
//!   provable. While it blows, the sun's share is [`STORM_EXPOSURE`] of
//!   what it was, and the dry air runs a body's thirst
//!   [`STORM_THIRST_MULTIPLIER`] times as fast;
//! - **heat is a pressure on thirst, not a fourth death** (D56's rule
//!   holds): a body above `westworld_sim::HEAT_THRESHOLD` runs its thirst
//!   [`westworld_sim::HEAT_THIRST_MULTIPLIER`] times as fast, and death
//!   stays "the absence of the others";
//! - a scale of 0.0 (`--no-survival`) changes nothing at all (D38).

/// The hour the sun is at its highest: noon. The sun's share of the hour is
/// a curve pinned to this number. It is public because the proofs pin it:
/// "the sun is at its highest at noon" is a claim a test makes.
#[allow(dead_code)]
pub const NOON_HOUR: f32 = 12.0;
/// The hours of daylight: six in the morning to six in the evening, the
/// crudest possible reading, the same reading the clock's own night uses.
pub const DAY_START: f32 = 6.0;
pub const DAY_END: f32 = 18.0;
/// The hour the dust storms blow: the afternoon, every day, on the clock's
/// own schedule (D49's pattern — a schedule is a schedule *of* something,
/// and the something is the hour).
pub const STORM_START: f32 = 15.0;
pub const STORM_END: f32 = 16.0;
/// The storm's share of the sun's exposure: dust blocks the sun, so a
/// storming body is heated at this fraction of the fair-weather rate.
pub const STORM_EXPOSURE: f32 = 0.2;
/// The shade's share of the sun's exposure: a solid block over the head is
/// shade, and shade is not nothing — it is the reflected light off the ground
/// and the sky the body still feels. A shaded body is heated at this fraction
/// of the open-sky rate (D59).
pub const SHADE_EXPOSURE: f32 = 0.15;
/// How much faster a storming body's thirst runs: the dry air.
pub const STORM_THIRST_MULTIPLIER: f32 = 1.5;

/// The sun's share of the hour, 0.0 to 1.0 (D59): a pure function of the
/// hour. Night is 0.0; the curve rises from the morning's edge to noon's
/// peak and back down to the evening's edge, so a proof can pin the noon
/// and the midnight and the hours between.
pub fn sun_share(hour: f32) -> f32 {
    let hour = hour.rem_euclid(24.0);
    if !(DAY_START..=DAY_END).contains(&hour) {
        return 0.0;
    }
    // A half-cosine across the day: 0.0 at the edges, 1.0 at noon.
    let t = (hour - DAY_START) / (DAY_END - DAY_START);
    (std::f32::consts::PI * t).sin().max(0.0)
}

/// Is the dust storm blowing at this hour? The storm is scheduled on the
/// clock the way the townsman's day is (D49): a fixed window of the
/// afternoon, every day, deterministic and provable.
pub fn storm(hour: f32) -> bool {
    let hour = hour.rem_euclid(24.0);
    (STORM_START..STORM_END).contains(&hour)
}

/// The storm's share of the sun's exposure (D59): [`STORM_EXPOSURE`] while
/// the storm blows, 1.0 in fair weather.
pub fn storm_exposure(hour: f32) -> f32 {
    if storm(hour) {
        STORM_EXPOSURE
    } else {
        1.0
    }
}

/// The thirst multiplier the weather pays: a storming body's dry air runs
/// its thirst [`STORM_THIRST_MULTIPLIER`] times as fast. Heat's own pressure
/// is applied by `westworld_sim::Survival`; this is the weather's, and the
/// two multiply (D59).
pub fn thirst_multiplier(hour: f32) -> f32 {
    if storm(hour) {
        STORM_THIRST_MULTIPLIER
    } else {
        1.0
    }
}

/// The climate as the server owns it: what the sky is doing to a body in
/// the open, right now. Pure data over the clock; the server reads it every
/// tick and publishes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    hour: f32,
}

impl Climate {
    /// The climate at this hour.
    pub fn new(hour: f32) -> Self {
        Self { hour }
    }

    /// The sun's share of the hour, 0.0 to 1.0.
    pub fn sun(&self) -> f32 {
        sun_share(self.hour)
    }

    /// Is the dust storm blowing?
    pub fn storming(&self) -> bool {
        storm(self.hour)
    }

    /// The storm's share of the sun's exposure.
    pub fn storm_exposure(&self) -> f32 {
        storm_exposure(self.hour)
    }

    /// The thirst multiplier the weather pays.
    pub fn thirst_multiplier(&self) -> f32 {
        thirst_multiplier(self.hour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_is_a_curve_pinned_to_the_clock() {
        // Night is night: 0.0 before the morning and after the evening.
        assert_eq!(sun_share(0.0), 0.0);
        assert_eq!(sun_share(3.0), 0.0);
        assert_eq!(sun_share(23.0), 0.0);
        // The edges of the day are the sun's edges: 0.0.
        assert!(sun_share(DAY_START).abs() < 1e-6);
        assert!(sun_share(DAY_END).abs() < 1e-6);
        // Noon is the peak: 1.0.
        assert!((sun_share(NOON_HOUR) - 1.0).abs() < 1e-6);
        // The curve never leaves its band, however the hour is wrapped.
        for i in 0..240 {
            let hour = i as f32 / 10.0;
            let s = sun_share(hour);
            assert!((0.0..=1.0).contains(&s), "sun_share({hour}) = {s}");
            assert!(
                (sun_share(hour + 24.0) - s).abs() < 1e-6,
                "the curve wrapped"
            );
        }
    }

    #[test]
    fn the_storm_blows_in_the_afternoon_and_only_there() {
        assert!(storm(STORM_START));
        assert!(storm(STORM_START + 0.5));
        assert!(!storm(STORM_END));
        assert!(!storm(NOON_HOUR));
        assert!(!storm(0.0));
        // The schedule wraps with the clock.
        assert!(storm(STORM_START + 24.0));
    }

    #[test]
    fn the_storm_blocks_the_sun_and_dries_the_body() {
        assert!((storm_exposure(NOON_HOUR) - 1.0).abs() < 1e-6);
        assert!((storm_exposure(STORM_START + 0.5) - STORM_EXPOSURE).abs() < 1e-6);
        assert!((thirst_multiplier(NOON_HOUR) - 1.0).abs() < 1e-6);
        assert!((thirst_multiplier(STORM_START + 0.5) - STORM_THIRST_MULTIPLIER).abs() < 1e-6);
    }

    #[test]
    fn the_climate_reads_the_clock_it_is_given() {
        let climate = Climate::new(NOON_HOUR);
        assert!((climate.sun() - 1.0).abs() < 1e-6);
        assert!(!climate.storming());
        let storming = Climate::new(STORM_START + 0.5);
        assert!(storming.storming());
        assert!((storming.storm_exposure() - STORM_EXPOSURE).abs() < 1e-6);
    }
}
