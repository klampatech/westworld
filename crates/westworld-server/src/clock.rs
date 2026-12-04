//! The world's clock: the server owns the time of day.
//!
//! Nothing in the world is more "the server's" than the hour. A client
//! cannot decide what time it is, for the same reason it cannot decide where
//! it stands (D30): two clients looking at the same street must be looking at
//! the same afternoon. So the clock lives here, advances on the server's own
//! tick, and is published for the HUD and for anything that schedules
//! against it — today that is the townsman (D50).
//!
//! It is deliberately **only a number**. The sky does not change colour with
//! it yet, and the sun does not move: a day/night renderer is its own piece
//! of work and is not claimed here. What the clock is for is that a schedule
//! has something to be a schedule *of*.

/// Hours in a day. The clock is a plain number of hours in `0..24`, and it
/// wraps rather than counting days: nothing in the slice needs a date.
pub const HOURS: f32 = 24.0;

/// The world's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    /// The hour of the day, in `0..24`.
    hour: f32,
    /// How many real seconds one whole day takes.
    day_length: f32,
}

impl Clock {
    /// A clock that starts at `hour` and takes `day_length` real seconds to
    /// go round once. A day length that is not positive is refused by being
    /// clamped: a clock that does not advance is not a clock, and a division
    /// by zero here would stop the server rather than merely confuse it.
    pub fn new(hour: f32, day_length: f32) -> Self {
        Self {
            hour: hour.rem_euclid(HOURS),
            day_length: day_length.max(1.0),
        }
    }

    /// Advance by `seconds` of real time.
    pub fn advance(&mut self, seconds: f32) {
        self.hour = (self.hour + seconds * HOURS / self.day_length).rem_euclid(HOURS);
    }

    /// The hour of the day, in `0..24`.
    pub fn hour(&self) -> f32 {
        self.hour
    }

    /// How many real seconds a whole day takes.
    pub fn day_length(&self) -> f32 {
        self.day_length
    }

    /// How many real seconds one hour of the day takes. This is the number a
    /// proof needs: "the schedule changes at 12:00" is only a wait if you
    /// know how long an hour is.
    #[cfg(test)]
    pub fn seconds_per_hour(&self) -> f32 {
        self.day_length / HOURS
    }

    /// Is it night? Six in the morning to six in the evening is day, which is
    /// the crudest possible reading and is here so that a schedule can say
    /// "go home at night" without knowing anything about the sky.
    pub fn is_night(&self) -> bool {
        !(6.0..18.0).contains(&self.hour)
    }

    /// The hour as `HH:MM`, for the HUD. Rounded to the minute, because a
    /// clock that shows seconds is a stopwatch.
    pub fn label(&self) -> String {
        let minutes = (self.hour * 60.0).round() as u32 % (24 * 60);
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_starts_where_it_is_told_and_wraps() {
        assert!((Clock::new(13.5, 600.0).hour() - 13.5).abs() < 1e-6);
        assert!((Clock::new(25.0, 600.0).hour() - 1.0).abs() < 1e-6);
        assert!((Clock::new(-1.0, 600.0).hour() - 23.0).abs() < 1e-6);
    }

    #[test]
    fn a_day_takes_the_seconds_it_was_given() {
        let mut clock = Clock::new(0.0, 600.0);
        clock.advance(600.0);
        assert!(
            clock.hour().abs() < 1e-4 || (clock.hour() - 24.0).abs() < 1e-4,
            "a whole day did not come back to the same hour: {}",
            clock.hour()
        );
    }

    #[test]
    fn an_hour_takes_a_twenty_fourth_of_the_day() {
        let mut clock = Clock::new(0.0, 600.0);
        clock.advance(clock.seconds_per_hour());
        assert!(
            (clock.hour() - 1.0).abs() < 1e-4,
            "one hour of seconds is not one hour: {}",
            clock.hour()
        );
    }

    #[test]
    fn a_clock_never_runs_backwards_or_stops() {
        // A day length of zero would divide by zero; it is clamped, so the
        // clock advances instead of stopping the server.
        let mut clock = Clock::new(3.0, 0.0);
        let before = clock.hour();
        // A tenth of a second on a one-second day is 2.4 hours, which is
        // not a whole number of days and so cannot land back where it began.
        clock.advance(0.1);
        assert!(clock.hour() != before, "the clock did not advance");
        assert!(clock.day_length() >= 1.0);
    }

    #[test]
    fn night_is_the_hours_outside_six_to_six() {
        assert!(!Clock::new(12.0, 600.0).is_night());
        assert!(!Clock::new(6.0, 600.0).is_night());
        assert!(Clock::new(18.0, 600.0).is_night());
        assert!(Clock::new(2.0, 600.0).is_night());
    }

    #[test]
    fn the_label_reads_as_a_clock() {
        assert_eq!(Clock::new(13.5, 600.0).label(), "13:30");
        assert_eq!(Clock::new(0.0, 600.0).label(), "00:00");
        assert_eq!(Clock::new(23.99, 600.0).label(), "23:59");
    }
}
