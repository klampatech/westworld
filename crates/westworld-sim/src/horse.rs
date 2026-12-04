//! The horse's body, and the numbers that make it ride like a horse.
//!
//! The horse is **not** a faster player. Three things differ, and all three
//! are here so that the client predicts a ride with the same code the server
//! simulates it with (D12):
//!
//! - it is **bigger**: a body 2.4 blocks tall and a footprint 2.2 blocks
//!   long, which is why it cannot walk through a doorway a person can;
//! - it is **faster**: a walk a horse does not have, a trot, and a gallop;
//! - it **does not strafe**: a horse goes where its head points.
//!
//! The footprint is three capsules on one body — the middle, and one at each
//! end — turned with the heading. A single capsule would let the horse's
//! head pass through a wall while its middle stopped at it.

/// How tall the horse-and-rider body is, in blocks.
pub const HORSE_HEIGHT: f32 = 2.4;
/// The radius of the middle of the body.
pub const HORSE_RADIUS: f32 = 0.45;
/// The radius of the capsules at the nose and the tail.
pub const HORSE_END_RADIUS: f32 = 0.38;
/// How far ahead of and behind the middle the end capsules sit.
pub const HORSE_HALF_LENGTH: f32 = 0.8;
/// How tall the end capsules are: the horse's chest and rump, not the
/// rider's hat.
pub const HORSE_END_HEIGHT: f32 = 1.5;
/// The trot: what a horse does when it is asked to move.
pub const HORSE_WALK_SPEED: f32 = 5.6;
/// The gallop: what a horse does when it is asked to move and to hurry.
pub const HORSE_GALLOP_SPEED: f32 = 9.0;
/// The upward speed a horse's jump starts with.
pub const HORSE_JUMP_SPEED: f32 = 8.4;
/// Where the rider's eyes are, in blocks above the horse's feet. The rider
/// model is authored against this number (`tools/asset-gen`'s `RIDER_EYE`),
/// so the camera sits in the rider's head rather than in the horse's neck.
pub const RIDE_EYE_HEIGHT: f32 = 2.36;

/// How far the body's middle sits above the feet.
pub fn centre_height(mounted: bool) -> f32 {
    if mounted {
        HORSE_HEIGHT * 0.5
    } else {
        crate::player::PLAYER_HEIGHT * 0.5
    }
}

/// How far above the feet the eyes are.
pub fn eye_height(mounted: bool) -> f32 {
    if mounted {
        RIDE_EYE_HEIGHT
    } else {
        crate::player::EYE_HEIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{SPRINT_SPEED, WALK_SPEED};

    // These are comparisons between constants, so they are checked when the
    // crate is compiled rather than when the tests run: a horse edited to be
    // slower than a walk fails the build, not a test run somebody might skip.

    #[test]
    fn a_horse_is_faster_than_a_person() {
        const {
            assert!(HORSE_WALK_SPEED > WALK_SPEED);
            assert!(HORSE_GALLOP_SPEED > HORSE_WALK_SPEED);
            assert!(HORSE_GALLOP_SPEED > SPRINT_SPEED);
        }
    }

    #[test]
    fn a_horse_is_bigger_than_a_person() {
        const {
            assert!(HORSE_HEIGHT > crate::player::PLAYER_HEIGHT);
            assert!(HORSE_RADIUS > crate::player::PLAYER_RADIUS);
            assert!(HORSE_HALF_LENGTH * 2.0 + HORSE_END_RADIUS * 2.0 > 2.0);
        }
    }

    #[test]
    fn the_riders_eyes_are_above_the_horses_back() {
        const {
            assert!(RIDE_EYE_HEIGHT > HORSE_HEIGHT * 0.5);
            assert!(RIDE_EYE_HEIGHT < HORSE_HEIGHT);
        }
    }
}
