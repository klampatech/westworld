//! Which sound to play, and how loud — as pure functions, so they are
//! tested natively.
//!
//! The audio itself is WebAudio and lives in `audio.rs`, which only builds
//! for `wasm32`; a wasm-only module's tests never run under
//! `cargo test --workspace`. So every decision the game makes *about* sound
//! — which family a block's material belongs to, which variant of a footstep
//! comes next, how loud the wind is at an altitude, how loud the town is at
//! a distance — lives here, where the test count can see it.

use westworld_core::{BlockDef, BlockId, Sound};

use crate::math::{cross, dot, normalize, view_direction};

/// The generated sound families. A material the generator has no family for
/// is mapped to the nearest one rather than left silent: a tin roof sounds
/// like stone, which is wrong in the way a wrong answer is better than no
/// answer at all.
pub fn family(sound: Sound) -> &'static str {
    match sound {
        Sound::Stone | Sound::Metal | Sound::Glass => "stone",
        Sound::Wood => "wood",
        Sound::Sand | Sound::Water => "sand",
        Sound::Dirt | Sound::None => "dirt",
    }
}

/// The family of the block at a world position, from the server's block
/// table. Air and unknown blocks are dirt, which is what a body falling
/// through nothing should sound like if it sounds like anything.
pub fn family_at(table: &[BlockDef], block: BlockId) -> &'static str {
    table
        .iter()
        .find(|b| b.id == block)
        .map(|b| family(b.sound))
        .unwrap_or("dirt")
}

/// Which variant of a three-variant sound comes next. The order is a
/// permutation that never repeats itself back to back: `0 1 2 1 0 2`, then
/// round again. A footstep that plays the same file twice in a row is a
/// machine gun, and one that plays `1 2 3 1 2 3` is a metronome.
pub fn variant(counter: usize) -> usize {
    const ORDER: [usize; 6] = [0, 1, 2, 1, 0, 2];
    ORDER[counter % ORDER.len()]
}

/// The footstep to play for a material, on the `counter`th step.
pub fn step_name(family: &str, counter: usize) -> String {
    format!("step_{family}_{}", variant(counter) + 1)
}

/// The hoofbeat to play on the `counter`th beat.
pub fn hoof_name(counter: usize) -> String {
    format!("hoof_{}", variant(counter) + 1)
}

/// How far a body travels between two footsteps, in blocks. A person
/// walking at 3.4 blocks a second takes about two steps a second, and a
/// galloping horse at 9 takes seven beats.
pub const STEP_STRIDE: f32 = 1.7;
/// How far a horse travels between two hoofbeats.
pub const HOOF_STRIDE: f32 = 1.2;

/// The wind's gain at an altitude. The street is at y=64 and the mesa tops
/// are a hundred and more: the wind is a murmur in the street and a gale on
/// the rim, and the square makes it rise slowly at first and fast at the
/// top, which is how wind sounds when you climb.
pub fn wind_gain(altitude: f32) -> f32 {
    let t = ((altitude - 66.0) / 40.0).clamp(0.0, 1.0);
    0.04 + 0.32 * t * t
}

/// The town's gain at a distance from the middle of its street. Full inside
/// the street, gone by ninety blocks: a town you can hear from its own
/// outskirts is a town that is too loud.
pub fn town_gain(distance: f32) -> f32 {
    let t = 1.0 - ((distance - 20.0) / 70.0).clamp(0.0, 1.0);
    0.45 * t * t
}

// Positional one-shots (D65). The beds stay mono and the player's own
// footsteps stay centred — your own feet are where your head is — but a
// sound made *at a place in the world* (a block breaking, a horse's whinny)
// is read by the ear the way the eye reads it: it has a distance and a side.
// Both readings are pure functions here, where the test count can see them;
// the WebAudio graph in `audio.rs` only builds the nodes.

/// How far a positional sound is at full strength, in blocks.
pub const POSITION_NEAR: f32 = 2.0;
/// How far past which a positional sound is not played at all. Twenty-four
/// blocks is a shout across the street and no further: the town is wider than
/// that, and a block breaking three streets away is not the player's business.
pub const POSITION_FAR: f32 = 24.0;
/// How far to one side a sound must be to be fully in one ear. The pan is a
/// soft knee, not a hard one: a sound half a radius to the side is halfway to
/// the ear, which is how a stereo image reads.
pub const PAN_RADIUS: f32 = 6.0;

/// The gain scale of a positional sound at a distance: full inside
/// `POSITION_NEAR`, gone by `POSITION_FAR`, quadratic between — the same
/// shape the town bed uses, because a sound that falls off linearly sounds
/// like it is being dragged.
pub fn position_gain(distance: f32) -> f32 {
    let t = ((distance - POSITION_NEAR) / (POSITION_FAR - POSITION_NEAR)).clamp(0.0, 1.0);
    1.0 - t * t
}

/// The stereo pan of a sound that sits `side` blocks to one side of the line
/// the ear looks along: -1 the left ear, +1 the right, 0 dead ahead or behind.
pub fn pan_of(side: f32) -> f32 {
    (side / PAN_RADIUS).clamp(-1.0, 1.0)
}

/// The ear's reading of a one-shot at a world position, from the listener's
/// eye and yaw: `None` when the sound is past the far edge and should not be
/// played, else `(gain_scale, pan)`.
///
/// The listener at yaw 0 looks along -z with +x to its right, the same
/// convention the camera uses (`math::view_direction`), and a positive yaw
/// turns left — so the world turns with the head, and a sound that was on the
/// right when facing north is on the left when facing south.
pub fn position_of(eye: [f32; 3], yaw: f32, pos: [f32; 3]) -> Option<(f32, f32)> {
    let offset = [pos[0] - eye[0], pos[1] - eye[1], pos[2] - eye[2]];
    let distance = dot(offset, offset).sqrt();
    let gain = position_gain(distance);
    if gain <= 0.0 {
        return None;
    }
    // The listener's right vector: forward crossed with up, the same cross
    // the view matrix takes. At yaw 0 the forward is -z and the right is +x;
    // turning left turns both.
    let forward = view_direction(yaw, 0.0);
    let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
    Some((gain, pan_of(dot(offset, right))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_table;

    #[test]
    fn every_block_has_a_sound_family() {
        let table = block_table();
        for block in &table {
            let family = family_at(&table, block.id);
            assert!(
                ["dirt", "stone", "wood", "sand"].contains(&family),
                "{} has no family: {family}",
                block.name
            );
        }
    }

    #[test]
    fn a_boardwalk_sounds_like_wood_and_the_street_like_sand() {
        let table = block_table();
        let id = |name: &str| {
            table
                .iter()
                .find(|b| b.name == name)
                .unwrap_or_else(|| panic!("no block called {name}"))
                .id
        };
        assert_eq!(family_at(&table, id("plank")), "wood");
        assert_eq!(family_at(&table, id("road_dust")), "sand");
        assert_eq!(family_at(&table, id("red_sandstone")), "stone");
        assert_eq!(family_at(&table, id("hardpan")), "dirt");
        assert_eq!(family_at(&table, id("tin")), "stone");
    }

    #[test]
    fn a_step_never_repeats_the_same_variant_back_to_back() {
        let mut last = None;
        for counter in 0..600 {
            let v = variant(counter);
            assert!(v < 3, "variant {v} does not exist");
            if let Some(last) = last {
                assert_ne!(v, last, "step {counter} repeated variant {v}");
            }
            last = Some(v);
        }
    }

    #[test]
    fn every_variant_is_used() {
        let used: std::collections::HashSet<usize> = (0..60).map(variant).collect();
        assert_eq!(used.len(), 3, "a variant is never played: {used:?}");
    }

    #[test]
    fn the_step_names_are_the_generated_files() {
        // The names here and the names `asset-gen` writes must agree, or the
        // client asks for a file that is not there and the street is silent.
        for family in ["dirt", "stone", "wood", "sand"] {
            for counter in 0..6 {
                let name = step_name(family, counter);
                assert_eq!(
                    name,
                    format!("step_{family}_{}", variant(counter) + 1),
                    "{name}"
                );
            }
        }
        assert_eq!(hoof_name(0), "hoof_1");
    }

    #[test]
    fn the_wind_rises_with_altitude_and_never_silences_the_street() {
        assert!(wind_gain(64.0) > 0.0, "the street is dead silent");
        assert!(wind_gain(110.0) > wind_gain(90.0));
        assert!(wind_gain(90.0) > wind_gain(64.0));
        // It does not keep rising past the top of the world.
        assert_eq!(wind_gain(300.0), wind_gain(200.0));
        assert!(wind_gain(300.0) <= 0.4, "the wind would drown everything");
    }

    #[test]
    fn the_town_is_loud_in_its_street_and_silent_past_its_outskirts() {
        assert!(town_gain(0.0) > 0.3);
        assert_eq!(town_gain(0.0), town_gain(20.0));
        assert!(town_gain(50.0) < town_gain(20.0));
        assert_eq!(town_gain(90.0), 0.0);
        assert_eq!(town_gain(500.0), 0.0);
    }

    #[test]
    fn a_positional_sound_is_full_near_and_gone_past_the_far_edge() {
        assert_eq!(position_gain(0.0), 1.0);
        assert_eq!(position_gain(POSITION_NEAR), 1.0);
        assert_eq!(position_gain(POSITION_FAR), 0.0);
        assert_eq!(position_gain(POSITION_FAR + 50.0), 0.0);
        // It falls, and it never rises.
        let mut last = position_gain(POSITION_NEAR);
        for i in 0..=22 {
            let d = POSITION_NEAR + i as f32;
            let g = position_gain(d);
            assert!(g <= last + 1e-6, "the gain rose at {d}");
            last = g;
        }
        // And past the far edge there is nothing to play at all.
        let eye = [0.0, 64.0, 0.0];
        assert!(position_of(eye, 0.0, [0.0, 64.0, POSITION_FAR + 1.0]).is_none());
    }

    #[test]
    fn a_sound_dead_ahead_is_centred_and_a_sound_to_the_side_is_not() {
        let eye = [0.0, 64.0, 0.0];
        // Yaw 0 looks along -z, so a sound at -z is dead ahead.
        let (_, pan) = position_of(eye, 0.0, [0.0, 64.0, -10.0]).unwrap();
        assert!(pan.abs() < 1e-6, "dead ahead panned to {pan}");
        // +x is the right ear at yaw 0.
        let (_, pan) = position_of(eye, 0.0, [10.0, 64.0, 0.0]).unwrap();
        assert!(pan > 0.5, "a sound to the right panned to {pan}");
        let (_, pan) = position_of(eye, 0.0, [-10.0, 64.0, 0.0]).unwrap();
        assert!(pan < -0.5, "a sound to the left panned to {pan}");
        // Farther to the side is not louder in the ear: it is clamped.
        // (Still inside the far edge — 20 blocks — so there is a reading to
        // clamp; past the edge there is no sound at all.)
        let (_, pan) = position_of(eye, 0.0, [20.0, 64.0, 0.0]).unwrap();
        assert_eq!(pan, 1.0);
    }

    #[test]
    fn the_world_turns_with_the_head() {
        let eye = [0.0, 64.0, 0.0];
        // Facing west (a positive quarter turn, the same turn the camera
        // makes), a sound to the north is on the right: facing west, the
        // right hand points north (-z).
        let (_, pan) = position_of(eye, std::f32::consts::FRAC_PI_2, [0.0, 64.0, -10.0]).unwrap();
        assert!(pan > 0.5, "facing west, north panned to {pan}");
        // And the same sound when facing north (yaw 0) is dead ahead.
        let (_, pan) = position_of(eye, 0.0, [0.0, 64.0, -10.0]).unwrap();
        assert!(pan.abs() < 1e-6);
    }

    #[test]
    fn a_gallop_beats_faster_than_a_walk() {
        // The stride is a distance, so the beat rate follows the speed: this
        // is the whole reason the stride is in blocks and not in seconds.
        let walk = 3.4 / STEP_STRIDE;
        let gallop = 9.0 / HOOF_STRIDE;
        assert!(gallop > walk * 2.0, "{gallop} against {walk}");
    }
}
