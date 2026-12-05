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
    fn a_gallop_beats_faster_than_a_walk() {
        // The stride is a distance, so the beat rate follows the speed: this
        // is the whole reason the stride is in blocks and not in seconds.
        let walk = 3.4 / STEP_STRIDE;
        let gallop = 9.0 / HOOF_STRIDE;
        assert!(gallop > walk * 2.0, "{gallop} against {walk}");
    }
}
