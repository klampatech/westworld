//! The town's claim stakes (D145, roadmap F9): the plat, staked.
//!
//! F9's art list names the claim stake, and a stake with no claim is a
//! fence post with opinions — but the claim machinery (who staked what, and
//! the tax) is the features track's column. This is the art half's server:
//! the town's plat is **staked at startup from the town's own facts** — the
//! pad rectangle every other town system reads (D31), expanded by the pad's
//! own margin — so the country says, before any claim exists, that the town
//! stands on ground the town has claimed. Four stakes, one at each corner of
//! the plat, each standing on the surface of its own column — the top of the
//! ground block, the way the herd and the player stand (D148) — each turned
//! to face the town it marks.
//!
//! The stakes are **static world state, placed once at startup**: the same
//! world always wears the same stakes, and a proof can say where one stands
//! without being told twice. They are not edits — no block is laid, and the
//! edit log does not carry them; they are bodies the server publishes the
//! way the herd and the dogs are published (D30), drawn from the GLB the 3D
//! pipeline built (`assets/models/claim-stake/`). `--no-town` takes them
//! with the town: a country with no town has no plat to stake, and publishes
//! no stakes — the negative control the board, the shop and the herd use.

use westworld_world::town::{PAD_MARGIN, PAD_X0, PAD_X1, PAD_Z0, PAD_Z1};
use westworld_world::World;

/// One claim stake, as the server publishes it: where it stands and which
/// way its placard looks. The position is the **surface** of the stake's
/// column — the top of the ground block, `ground_height + 1` — because that
/// is where a body stands: the GLB's origin is its base, and the base rests
/// on the surface, the way the herd ox and the dog are placed. The yaw turns
/// the stake's face (+y in the model) toward the town.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stake {
    pub position: [f32; 3],
    pub yaw: f32,
}

/// The corner columns of the plat: the pad rectangle the town is built on
/// (D31), expanded by the pad's own margin, one block further out so the
/// stake stands in the country and not on the kerb. The order is fixed —
/// south-west, south-east, north-west, north-east — so the same world always
/// stakes the plat the same way round, and a proof can name a corner.
fn plat_corners() -> [(i32, i32); 4] {
    let x0 = PAD_X0 - PAD_MARGIN - 1;
    let x1 = PAD_X1 + PAD_MARGIN + 1;
    let z0 = PAD_Z0 - PAD_MARGIN - 1;
    let z1 = PAD_Z1 + PAD_MARGIN + 1;
    [(x0, z0), (x1, z0), (x0, z1), (x1, z1)]
}

/// Stake the town's plat (D145). Returns the four stakes, in `plat_corners`
/// order. Each stands on the surface of its own column and faces the middle
/// of the pad — the town it marks.
pub fn place(world: &mut World) -> Vec<Stake> {
    let cx = (PAD_X0 + PAD_X1) as f32 / 2.0 + 0.5;
    let cz = (PAD_Z0 + PAD_Z1) as f32 / 2.0 + 0.5;
    plat_corners()
        .into_iter()
        .map(|(x, z)| {
            // `ground_height` is the y of the topmost solid block; the
            // surface a body stands on is one above it (D148). Placing a
            // stake at `ground_height` buries it to its neck.
            let y = world.ground_height(x, z) as f32 + 1.0;
            let dx = cx - (x as f32 + 0.5);
            let dz = cz - (z as f32 + 0.5);
            Stake {
                position: [x as f32 + 0.5, y, z as f32 + 0.5],
                // The herd's own steering grammar (D49): the yaw that turns
                // the model's +y face toward (dx, dz).
                yaw: (-dx).atan2(-dz),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        World::new(7)
    }

    #[test]
    fn the_plat_is_staked_and_deterministic() {
        let mut w = world();
        let a = place(&mut w);
        let b = place(&mut w);
        assert_eq!(a, b, "the same world stakes the plat the same way");
        assert_eq!(a.len(), 4, "one stake at each corner of the plat");
    }

    #[test]
    fn every_stake_stands_on_the_surface_of_its_own_column() {
        let mut w = world();
        for s in place(&mut w) {
            let x = s.position[0] as i32;
            let z = s.position[2] as i32;
            // D148: the surface is the top of the ground block plus one —
            // the y a player or a herd body stands at. A stake at
            // `ground_height` itself is one block under the surface.
            assert_eq!(
                s.position[1],
                w.ground_height(x, z) as f32 + 1.0,
                "the stake at ({x},{z}) stands on the surface of its column"
            );
        }
    }

    #[test]
    fn every_stake_faces_the_town() {
        let mut w = world();
        let cx = (PAD_X0 + PAD_X1) as f32 / 2.0 + 0.5;
        let cz = (PAD_Z0 + PAD_Z1) as f32 / 2.0 + 0.5;
        for s in place(&mut w) {
            // The convention the whole cast rides (D49): the yaw that turns
            // the model's face toward (dx, dz) is (-dx).atan2(-dz).
            let dx = cx - s.position[0];
            let dz = cz - s.position[2];
            let want = (-dx).atan2(-dz);
            assert!(
                (s.yaw - want).abs() < 1e-6,
                "the stake faces the town it marks"
            );
        }
    }
}

/// The surveyor's station (D146, roadmap F9): the instrument he left standing
/// where he laid the plat out. One theodolite on a tripod, a few blocks off
/// the plat's **south-west** corner — the corner the road comes in on, and the
/// corner nearest the country's spawn — turned to look down the plat it
/// surveyed.
///
/// It is a static body placed once at startup from the town's own facts, and
/// published the way the stakes are (D30): the same world always wears the
/// same station, and a proof can name where it stands without being told
/// twice. `--no-town` takes it with the town — a country with no town has no
/// plat, and no surveyor to have stood there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub position: [f32; 3],
    pub yaw: f32,
}

/// Where the surveyor's station stands: two blocks outside the plat's
/// south-west corner, on the surface of its own column.
fn station_column() -> (i32, i32) {
    (PAD_X0 - PAD_MARGIN - 3, PAD_Z0 - PAD_MARGIN - 2)
}

/// Set the surveyor's station up (D146). Returns the one station.
pub fn place_station(world: &mut World) -> Vec<Station> {
    let cx = (PAD_X0 + PAD_X1) as f32 / 2.0 + 0.5;
    let cz = (PAD_Z0 + PAD_Z1) as f32 / 2.0 + 0.5;
    let (x, z) = station_column();
    // The surface, not the block's y (D148): a tripod published at
    // `ground_height` stands with its legs in the ground.
    let y = world.ground_height(x, z) as f32 + 1.0;
    let dx = cx - (x as f32 + 0.5);
    let dz = cz - (z as f32 + 0.5);
    vec![Station {
        position: [x as f32 + 0.5, y, z as f32 + 0.5],
        // The same steering grammar the herd and the stakes ride (D49).
        yaw: (-dx).atan2(-dz),
    }]
}

#[cfg(test)]
mod station_tests {
    use super::*;

    #[test]
    fn the_surveyors_station_is_set_and_deterministic() {
        let mut w = World::new(7);
        let a = place_station(&mut w);
        let b = place_station(&mut w);
        assert_eq!(a, b, "the same country sets the same station");
        assert_eq!(a.len(), 1, "one surveyor, one instrument");
        assert_eq!(
            a[0].position[1],
            w.ground_height(station_column().0, station_column().1) as f32 + 1.0,
            "the tripod stands on the surface of its own column (D148)"
        );
    }

    #[test]
    fn the_station_looks_down_the_plat_it_surveyed() {
        let mut w = World::new(7);
        let s = place_station(&mut w).remove(0);
        let cx = (PAD_X0 + PAD_X1) as f32 / 2.0 + 0.5;
        let cz = (PAD_Z0 + PAD_Z1) as f32 / 2.0 + 0.5;
        let dx = cx - s.position[0];
        let dz = cz - s.position[2];
        assert!(
            (s.yaw - (-dx).atan2(-dz)).abs() < 1e-6,
            "the scope looks along the plat"
        );
    }

    #[test]
    fn the_station_stands_outside_the_town() {
        let mut w = World::new(7);
        let s = place_station(&mut w).remove(0);
        assert!(
            s.position[2] < PAD_Z0 as f32,
            "the station is off the plat's south edge, not among the buildings"
        );
    }
}
