//! The drive's trail (D144, roadmap F8): the road the herd takes, marked.
//!
//! F8's art list names the trail markers, and a marker with no trail is a
//! fence post with opinions. This is the server's half of the art: a line of
//! trail-marker blocks laid from the town's west edge through the country's
//! spawn — where the herd stands — and on past it into the open country. The
//! town is the destination a drive starts from; the open country is where a
//! drive ends; the markers are the argument between them.
//!
//! The trail is **world state, placed once at startup from the world's own
//! facts** — the town's west edge, the spawn the world itself chooses, the
//! ground height under every marker column. It is deterministic: the same
//! world always wears the same trail, and a proof can say where a marker
//! stands without being told twice. The markers go through `apply_edit`, the
//! same door every other block change goes through (D32), so a chunk that
//! comes back later carries them, and the edit log carries them with it.
//!
//! Rough ground is skipped, not marked: a marker on a cliff lip is a marker
//! lying in a wash, and the trail reads as walked only where it could be
//! walked. A column whose ground steps more than two blocks from the last
//! marker's ground is left alone.

use westworld_core::blocks::TRAIL_MARKER;
use westworld_world::World;

/// How far apart the markers stand, in blocks, along the trail. Close enough
/// that one marker is in sight of the next from a saddle; far enough that the
/// trail is a line and not a wall.
pub const SPACING: i32 = 5;
/// How far the trail reaches past the spawn into the open country, as a
/// multiple of the town-to-spawn leg. The town is the start of the leg; the
/// open country is where the leg ends, and the trail says so.
const PAST_SPAWN: f32 = 1.2;
/// The ground step, in blocks, above which a column is rough and the trail
/// skips it.
const MAX_STEP: i32 = 2;
/// How close, in blocks, to the world's own spawn a marker may stand. The
/// spawn is where the player lands and where the herd stands — the corral —
/// and a post planted in the corral is a post the player walks into on the
/// first errand. The trail passes through the corral; the corral stays clear.
const SPAWN_CLEAR: f32 = 5.0;

/// The town's west edge, at the middle of the pad's z: the gate a drive
/// leaves by. The pad is the town's own fact (D31); the trail starts at its
/// west kerb, one block outside, so the first marker stands in the country
/// and not in the street.
fn west_gate() -> (f32, f32) {
    (
        westworld_world::town::PAD_X0 as f32 - 1.0,
        (westworld_world::town::PAD_Z0 + westworld_world::town::PAD_Z1) as f32 / 2.0,
    )
}

/// Lay the drive's trail (D144). Returns how many markers it laid.
///
/// The line runs from the town's west gate through the world's own spawn
/// point and on past it by `PAST_SPAWN` legs. Markers stand every `SPACING`
/// blocks along the line, wherever the ground is plain enough to stand on;
/// rough ground is skipped, and the step rule holds the trail to ground a
/// drive could actually walk.
pub fn place_trail(world: &mut World) -> usize {
    let spawn = world.spawn();
    let (gx, gz) = west_gate();
    let sx = spawn[0] as f32;
    let sz = spawn[2] as f32;
    // The direction town-to-spawn, and the trail's far end: the leg from the
    // gate to the spawn, then `PAST_SPAWN` more of the same leg into the
    // open country.
    let (dx, dz) = (sx - gx, sz - gz);
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1.0 {
        return 0; // the spawn is at the gate; there is no trail to lay
    }
    let total = len * (1.0 + PAST_SPAWN);
    let placed = [dx / len, dz / len];
    let mut laid = 0usize;
    let mut last_top: Option<i32> = None;
    let mut t = 0.0f32;
    while t <= total {
        let x = (gx + placed[0] * t).round() as i32;
        let z = (gz + placed[1] * t).round() as i32;
        // The corral stays clear (D144): no marker within SPAWN_CLEAR of the
        // spawn, in x and in z. The trail passes through; the post does not.
        // The spawn is already a cell centre (D31's semantics); the marker's
        // cell centre is x + 0.5.
        let (sx, sz) = (spawn[0] as f32, spawn[2] as f32);
        if ((x as f32 + 0.5 - sx) * (x as f32 + 0.5 - sx)
            + (z as f32 + 0.5 - sz) * (z as f32 + 0.5 - sz))
            < SPAWN_CLEAR * SPAWN_CLEAR
        {
            t += SPACING as f32;
            continue;
        }
        let top = world.ground_height(x, z) as i32;
        let step_ok = match last_top {
            None => true,
            Some(prev) => (top - prev).abs() <= MAX_STEP,
        };
        // The spawn search walks the world looking for plain ground, so a
        // column with no ground at all is a wash or a cliff: the trail skips
        // it rather than marking it.
        if top > 0 && step_ok {
            world.apply_edit(x, top + 1, z, TRAIL_MARKER);
            last_top = Some(top);
            laid += 1;
        }
        t += SPACING as f32;
    }
    laid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trail_is_laid_and_deterministic() {
        let mut world = World::new(westworld_core::DEFAULT_SEED);
        let first = place_trail(&mut world);
        assert!(first > 3, "the trail laid only {first} markers");
        // The same world lays the same trail: the placement is a function of
        // the world's own facts, not of a clock or a luck.
        let mut again = World::new(westworld_core::DEFAULT_SEED);
        let second = place_trail(&mut again);
        assert_eq!(first, second);
        // Every edit the world holds is a marker, by construction — and at
        // least one of them stands where the trail says it should: scan the
        // line's own sample points, at every height, for the marker's block.
        assert_eq!(world.edit_count(), first);
        let spawn = world.spawn();
        let (gx, gz) = west_gate();
        let (dx, dz) = (spawn[0] as f32 - gx, spawn[2] as f32 - gz);
        let len = (dx * dx + dz * dz).sqrt();
        let mut found = 0;
        let mut t = 0.0f32;
        while t <= len * (1.0 + PAST_SPAWN) {
            let x = (gx + dx / len * t).round() as i32;
            let z = (gz + dz / len * t).round() as i32;
            for y in 0..westworld_core::CHUNK_H as i32 {
                if world.block_at(x, y, z) == TRAIL_MARKER {
                    found += 1;
                    break;
                }
            }
            t += SPACING as f32;
        }
        assert!(
            found >= first / 2,
            "the trail's markers are not where the trail says: {found} of {first}"
        );
        // And the corral stays clear (D144): no marker stands within
        // SPAWN_CLEAR of the spawn, at any height. The scan is the whole
        // neighbourhood, not the line's sample points — the rule is about
        // where a post may stand, full stop.
        let sx = spawn[0] as f32;
        let sz = spawn[2] as f32;
        let r = (SPAWN_CLEAR as i32 + 1) as f32;
        for x in (sx - r).floor() as i32..=(sx + r).ceil() as i32 {
            for z in (sz - r).floor() as i32..=(sz + r).ceil() as i32 {
                // The same measure the placement uses: cell centre to spawn.
                let cx = x as f32 + 0.5;
                let cz = z as f32 + 0.5;
                let d2 = (cx - sx) * (cx - sx) + (cz - sz) * (cz - sz);
                if d2 >= SPAWN_CLEAR * SPAWN_CLEAR {
                    continue;
                }
                for y in 0..westworld_core::CHUNK_H as i32 {
                    assert_ne!(
                        world.block_at(x, y, z),
                        TRAIL_MARKER,
                        "a marker stands in the corral at ({x},{y},{z})"
                    );
                }
            }
        }
    }

    #[test]
    fn the_trail_starts_at_the_towns_west_gate() {
        let (gx, gz) = west_gate();
        assert!(
            (gx - 16.0).abs() < 0.001,
            "the gate is not the west kerb: {gx}"
        );
        assert!(
            (gz - 50.0).abs() < 0.001,
            "the gate is not the pad's middle: {gz}"
        );
    }
}
