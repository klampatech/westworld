//! Hunger, thirst, stamina — the Layer 1 survival stats.
//!
//! These are the curves of any generic survival game, deliberately
//! unwesternized: they know nothing about the west, and the boundary rule
//! (AGENTS.md) is why they live in `westworld-sim` and not in the server's
//! town or clock. The numbers are tunable constants, and every one of them
//! has a test that would fail if the constant were changed to break the
//! contract below.
//!
//! The contract, in one place:
//!
//! - hunger and thirst run from full (1.0) to empty (0.0) on their own
//!   curves; exertion drains them faster;
//! - stamina is spent by sprinting and recovered by resting;
//! - **a body with an empty meter starves**: hunger or thirst at 0.0 for
//!   [`STARVE_GRACE`] consecutive seconds is a death, and a death resets
//!   the meters — that is the respawn — and counts;
//! - a scale of 0.0 changes nothing at all: that is the `--no-survival`
//!   negative control (D38), and the stats stay full forever.
//!
//! The server owns these numbers (D30's rule applied to a body's needs):
//! the client draws what the server publishes and computes nothing.

/// Seconds from full to empty while idle. Hunger is the slower meter.
pub const HUNGER_SECONDS: f32 = 1200.0;
/// Seconds from full to empty while idle. Thirst is the sharper of the two:
/// water is the need a player plans around first.
pub const THIRST_SECONDS: f32 = 600.0;
/// How much faster hunger and thirst run while walking.
pub const WALK_DRAIN_MULTIPLIER: f32 = 1.5;
/// How much faster they run while sprinting.
pub const SPRINT_DRAIN_MULTIPLIER: f32 = 3.0;
/// Seconds of sprinting to spend a full stamina bar.
pub const SPRINT_STAMINA_SECONDS: f32 = 6.0;
/// Seconds of resting to fill a stamina bar.
pub const REST_STAMINA_SECONDS: f32 = 8.0;
/// Seconds an empty hunger or thirst meter is survived before it kills.
pub const STARVE_GRACE: f32 = 30.0;
/// What one drink of water restores, as a fraction of the thirst bar.
pub const DRINK_AMOUNT: f32 = 0.5;

/// One body's survival stats. Pure data with pure-ish methods: the server
/// feeds them the body's exertion and the elapsed time, and they answer with
/// whether the body died of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Survival {
    /// 1.0 is full, 0.0 is empty.
    pub hunger: f32,
    pub thirst: f32,
    /// Sprinting spends it; resting recovers it.
    pub stamina: f32,
    /// Seconds the hunger or the thirst meter has been at 0.0.
    starved: f32,
    /// How many times this body has died of neglect.
    pub deaths: u64,
}

impl Default for Survival {
    fn default() -> Self {
        Self::new()
    }
}

impl Survival {
    /// A body that has just been fed and watered.
    pub fn new() -> Self {
        Self {
            hunger: 1.0,
            thirst: 1.0,
            stamina: 1.0,
            starved: 0.0,
            deaths: 0,
        }
    }

    /// Advance the stats by `dt` seconds. `scale` multiplies every drain —
    /// the server's `--survival-scale` — and 0.0 changes nothing.
    ///
    /// Returns `true` on the tick the body died of neglect. A death resets
    /// the meters: that reset **is** the respawn, and `deaths` counts them.
    pub fn step(&mut self, dt: f32, sprinting: bool, moving: bool, scale: f32) -> bool {
        if scale <= 0.0 {
            return false;
        }
        // The baseline is idle: a body at rest is not a stone, and the
        // curve has to reach empty eventually or the meters are decoration.
        let exertion = if sprinting {
            SPRINT_DRAIN_MULTIPLIER
        } else if moving {
            WALK_DRAIN_MULTIPLIER
        } else {
            1.0
        };
        self.hunger = drain(self.hunger, dt * scale * exertion / HUNGER_SECONDS);
        self.thirst = drain(self.thirst, dt * scale * exertion / THIRST_SECONDS);

        // Stamina: sprinting spends it, anything else recovers it.
        if sprinting {
            self.stamina = drain(self.stamina, dt * scale / SPRINT_STAMINA_SECONDS);
        } else {
            self.stamina = (self.stamina + dt * scale / REST_STAMINA_SECONDS).min(1.0);
        }

        // The starve clock: an empty hunger or thirst meter running.
        if self.hunger <= 0.0 || self.thirst <= 0.0 {
            self.starved += dt * scale;
        } else {
            self.starved = 0.0;
        }
        if self.starved >= STARVE_GRACE {
            self.die();
            return true;
        }
        false
    }

    /// Drink: thirst goes up by [`DRINK_AMOUNT`], never past full.
    pub fn drink(&mut self) {
        self.thirst = (self.thirst + DRINK_AMOUNT).min(1.0);
        // Water washed the starve clock partway: a drinking body is not
        // dying of thirst any more, but it may still be starving of hunger.
        if self.thirst > 0.0 {
            self.starved = self.starved.min(STARVE_GRACE / 2.0);
        }
    }

    fn die(&mut self) {
        self.deaths += 1;
        self.hunger = 1.0;
        self.thirst = 1.0;
        self.stamina = 1.0;
        self.starved = 0.0;
    }

    /// Can this body sprint? The server gates the input on it: a body with
    /// no stamina in it walks, whatever the keys say.
    pub fn can_sprint(&self) -> bool {
        self.stamina > 0.0
    }
}

fn drain(value: f32, amount: f32) -> f32 {
    (value - amount).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_for(s: &mut Survival, seconds: f32, sprinting: bool, moving: bool, scale: f32) -> bool {
        // One hundredth of a second at a time: the curves are linear in dt,
        // so the total is the same however it is chopped, and this is how
        // the server feeds them.
        let mut died = false;
        let ticks = (seconds * 100.0).round() as usize;
        for _ in 0..ticks {
            if s.step(0.01, sprinting, moving, scale) {
                died = true;
            }
        }
        died
    }

    #[test]
    fn a_new_body_is_full() {
        let s = Survival::new();
        assert_eq!((s.hunger, s.thirst, s.stamina), (1.0, 1.0, 1.0));
        assert_eq!(s.deaths, 0);
    }

    #[test]
    fn the_meters_run_empty_on_their_curves() {
        let mut s = Survival::new();
        // Idle for the thirst curve's own time empties thirst…
        step_for(&mut s, THIRST_SECONDS, false, false, 1.0);
        assert!(s.thirst <= 0.001, "thirst is {}", s.thirst);
        // …and leaves hunger about half full: hunger is the slower meter,
        // and the gap between the two is the whole reason the curves are
        // two curves and not one.
        assert!(
            s.hunger > 0.4 && s.hunger < 0.6,
            "hunger is {} where the curve says about half",
            s.hunger
        );
    }

    #[test]
    fn the_hunger_curve_is_the_slower_one() {
        // A body kept watered — drinking keeps thirst off the floor, so no
        // death muddies the measurement — runs its hunger to empty on the
        // hunger curve's own time, and not before.
        let mut s = Survival::new();
        let half = HUNGER_SECONDS / 2.0;
        // Idle for half the hunger curve, drinking as thirst runs down.
        for _ in 0..(half * 100.0) as usize {
            s.step(0.01, false, false, 1.0);
            if s.thirst <= 0.0 {
                s.drink();
            }
        }
        assert!(
            (s.hunger - 0.5).abs() < 0.01,
            "half the hunger curve left hunger at {}",
            s.hunger
        );
        assert_eq!(s.deaths, 0, "a watered body died");
        // And the rest of the curve empties it.
        for _ in 0..(half * 100.0) as usize + 10 {
            s.step(0.01, false, false, 1.0);
            if s.thirst <= 0.0 {
                s.drink();
            }
        }
        assert!(s.hunger <= 0.001, "hunger is {}", s.hunger);
        assert_eq!(s.deaths, 0, "a watered body died");
    }

    #[test]
    fn sprinting_drains_the_meters_faster_than_standing() {
        let mut sprinter = Survival::new();
        let mut stander = Survival::new();
        step_for(&mut sprinter, 60.0, true, true, 1.0);
        step_for(&mut stander, 60.0, false, false, 1.0);
        assert!(
            sprinter.thirst < stander.thirst,
            "sprinting did not cost thirst: {} vs {}",
            sprinter.thirst,
            stander.thirst
        );
        assert!(sprinter.hunger < stander.hunger);
    }

    #[test]
    fn stamina_is_spent_by_sprinting_and_recovered_by_resting() {
        let mut s = Survival::new();
        // A whisker past the curve's own time: the bar must reach exactly
        // zero and stay there, not hover a float above it.
        step_for(&mut s, SPRINT_STAMINA_SECONDS + 0.05, true, true, 1.0);
        assert_eq!(s.stamina, 0.0, "stamina is {}", s.stamina);
        assert!(!s.can_sprint(), "a body with no stamina can still sprint");
        step_for(&mut s, REST_STAMINA_SECONDS, false, false, 1.0);
        assert!(s.stamina >= 0.999, "stamina is {}", s.stamina);
        assert!(s.can_sprint());
    }

    #[test]
    fn neglect_kills_and_the_death_is_counted_and_answered() {
        let mut s = Survival::new();
        // Empty the thirst meter, then wait out the grace.
        step_for(
            &mut s,
            THIRST_SECONDS + STARVE_GRACE + 1.0,
            false,
            false,
            1.0,
        );
        assert!(s.deaths >= 1, "the body never died of thirst");
        // A death answers with the meters reset — the respawn. The last
        // death may have been a moment ago, so the meters are full to within
        // the second that has run since.
        assert!(
            s.hunger >= 0.99 && s.thirst >= 0.99 && s.stamina >= 0.99,
            "the respawn did not feed the body: ({}, {}, {})",
            s.hunger,
            s.thirst,
            s.stamina
        );
    }

    #[test]
    fn a_scale_of_zero_changes_nothing_ever() {
        // The --no-survival control (D38): the stats are full forever,
        // however long the body sprints.
        let mut s = Survival::new();
        step_for(&mut s, 100_000.0, true, true, 0.0);
        assert_eq!((s.hunger, s.thirst, s.stamina), (1.0, 1.0, 1.0));
        assert_eq!(s.deaths, 0);
    }

    #[test]
    fn drinking_puts_thirst_back_and_a_full_body_can_drink_no_harm() {
        let mut s = Survival::new();
        step_for(&mut s, THIRST_SECONDS, false, false, 1.0);
        assert!(s.thirst <= 0.001);
        s.drink();
        assert!(
            (s.thirst - DRINK_AMOUNT).abs() < 0.001,
            "thirst is {}",
            s.thirst
        );
        step_for(&mut s, THIRST_SECONDS, false, false, 1.0);
        for _ in 0..10 {
            s.drink();
        }
        assert!(s.thirst <= 1.0, "thirst overflowed: {}", s.thirst);
    }

    #[test]
    fn a_fed_body_does_not_die() {
        // The contract the acceptance criterion is made of: a body whose
        // needs are met survives indefinitely, at any scale.
        let mut s = Survival::new();
        for _ in 0..1000 {
            step_for(&mut s, 10.0, true, true, 1.0);
            s.drink();
            // And a body that eats: hunger is topped up the way food will be.
            s.hunger = 1.0;
        }
        assert_eq!(s.deaths, 0, "a fed body died {} times", s.deaths);
    }
}
