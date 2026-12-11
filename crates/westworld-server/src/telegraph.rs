//! The town's telegraph sounder (D147, roadmap F11): the wire's instrument,
//! standing where the line lands.
//!
//! F11's art list names two things — **the rumour's panel face** and **the
//! telegraph sounder**. The sounder is the second, and it is the town's
//! *diegetic* half of the wire: `wire.rs` (D134) already carries traffic
//! between the town and the railhead and lands it on the board, and the poles
//! already run out of the town's west boardwalk (`town.rs::POLE_X`, nine of
//! them), but nothing in the country **says** the wire is here except the
//! poles. A sounder on a stand at the foot of the line is the instrument the
//! town would have: the armature lever that clicks when a message arrives.
//!
//! The rules are the same rules the claim stakes (D145) and the surveyor's
//! station (D146) live by, because this is the same kind of thing:
//!
//! - **Static world state, placed once at startup.** The same country always
//!   wears the same sounder, and a proof can say where it stands without
//!   being told twice. It is not an edit — no block is laid, and the edit log
//!   does not carry it.
//! - **Published the way every other server-owned body is published** (D30),
//!   on `/entities` as `sounders`, and drawn from the GLB the general 3D
//!   pipeline built (`assets/models/telegraph-sounder/`, D122). The client
//!   decides neither where it stands nor which way it looks.
//! - **`--no-town` takes it with the town.** A country with no town has no
//!   boardwalk, no poles and no line — the negative control the board, the
//!   shop, the herd, the dogs, the stakes and the station all use.
//!
//! **What this is not.** It is not the click. F11's half-life clock and F13's
//! traffic are the features track's; the sounder's lever is rigged and the rig
//! moves it (the pose test in the spec measures 0.115 m of travel), so a click
//! is a number the server could one day publish and the client could one day
//! swing — but nothing here swings it, and nothing here claims to.

use westworld_world::town::{POLES, POLE_X, STREET_X0};
use westworld_world::World;

/// One telegraph sounder, as the server publishes it: where it stands and
/// which way its face looks. The position is the **surface** of the stand's
/// column — the top of the boardwalk block, `ground_height + 1` — because
/// that is where a body stands (D148); the GLB's origin is the base of the
/// plinth, and the base rests on the surface. The yaw turns the instrument's
/// face (+y in the model) toward the road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sounder {
    pub position: [f32; 3],
    pub yaw: f32,
}

/// The stand's x: on the west boardwalk, half a block east of the pole it
/// serves and clear of it. The pole's own column runs `POLE_X ± 0.15`
/// (`town.rs::telegraph`), the stand's shelf runs ±0.28 about its origin, so
/// `POLE_X + 0.60` leaves a hand's width of boardwalk between the two and
/// stays a block clear of the kerb's hitching rails (`STREET_X0 + 0.4`).
pub const SOUNDER_X: f32 = POLE_X + 0.60;

/// The pole the sounder serves: the **middle of the town's own line**. `POLES`
/// is [2, 14, 26, 38, 50, 62, 74, 86, 98] — nine poles running the length of
/// the pad (z 0..100) — and its middle is 50, dead centre of the town. That
/// is also the one span of the west boardwalk with no fixture in front of it:
/// the notice board stands at `BOARD_Z` 21, the ladder of standing at
/// `STANDING_Z` 32 and the general store's counter at `SHOP_FACE`'s z 38.5, so
/// a sounder at 50 is not standing in anybody's queue.
fn sounder_pole() -> i32 {
    POLES[POLES.len() / 2]
}

/// Set the town's sounder up (D147). Returns the one sounder.
pub fn place(world: &mut World) -> Vec<Sounder> {
    let z = sounder_pole();
    let zf = z as f32 + 0.5;
    let x = SOUNDER_X as i32;
    // The surface, not the block's y (D148): `ground_height` is the y of the
    // topmost solid block, and the boardwalk a body stands on is one above
    // it. A sounder published at `ground_height` stands in the boardwalk with
    // only its coils above the walk — the "dark box at the base of the pole"
    // a camera once read at this spot.
    let y = world.ground_height(x, z) as f32 + 1.0;
    // The instrument looks out over the road, the way the notice board does
    // (`BOARD_FACE` faces east onto the street): a point in the street, dead
    // east of the stand.
    let dx = (STREET_X0 as f32 + 2.0) - SOUNDER_X;
    let dz = 0.0f32;
    vec![Sounder {
        position: [SOUNDER_X, y, zf],
        // The herd's own steering grammar (D49): the yaw that turns the
        // model's +y face toward (dx, dz).
        yaw: (-dx).atan2(-dz),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_world::town::TOWN_GROUND;

    #[test]
    fn the_town_has_a_sounder_and_it_is_deterministic() {
        let mut w = World::new(7);
        let a = place(&mut w);
        let b = place(&mut w);
        assert_eq!(a, b, "the same country sets the same sounder");
        assert_eq!(a.len(), 1, "the town's wire lands on one instrument");
    }

    #[test]
    fn the_sounder_stands_on_the_boardwalk_it_serves() {
        let mut w = World::new(7);
        let s = place(&mut w).remove(0);
        // D148: the surface is the top of the ground block plus one — the y
        // the player and the herd stand at. A sounder at `ground_height`
        // itself stands in the boardwalk, not on it.
        assert_eq!(
            s.position[1],
            w.ground_height(SOUNDER_X as i32, sounder_pole()) as f32 + 1.0,
            "the stand stands on the surface of its own column"
        );
        // The boardwalk is raised above the country (TOWN_GROUND is the pad's
        // ground); a sounder in the dirt would be a sounder off the walk.
        assert!(
            s.position[1] >= TOWN_GROUND as f32 + 1.0,
            "the stand is on the town's own boardwalk, not in the country"
        );
    }

    #[test]
    fn the_sounder_serves_the_middle_of_the_line() {
        assert_eq!(sounder_pole(), 50, "the middle of nine poles is the middle");
    }

    #[test]
    fn the_sounder_stands_clear_of_its_pole() {
        let mut w = World::new(7);
        let s = place(&mut w).remove(0);
        // The pole's column is POLE_X ± 0.15 and the stand's shelf reaches
        // 0.28 east of its origin: the two must not share a block.
        assert!(
            s.position[0] - 0.28 > POLE_X + 0.15,
            "the stand stands clear of the pole it serves"
        );
        assert!(
            s.position[0] + 0.28 < STREET_X0 as f32 + 0.4 - 0.1,
            "the stand is off the kerb and out of the hitching rail"
        );
    }

    #[test]
    fn the_sounder_looks_out_over_the_road() {
        let mut w = World::new(7);
        let s = place(&mut w).remove(0);
        // Facing east means the model's +y lands on +x, which is the yaw
        // (-1).atan2(0) = -pi/2 in the D49 grammar.
        assert!(
            (s.yaw - (-std::f32::consts::FRAC_PI_2)).abs() < 1e-6,
            "the instrument's face is toward the street: {}",
            s.yaw
        );
    }
}
