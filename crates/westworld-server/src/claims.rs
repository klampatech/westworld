//! The town's claim stakes (D145, roadmap F9): the plat, staked.
//!
//! F9's art list names the claim stake, and a stake with no claim is a
//! fence post with opinions — but the claim machinery (who staked what, and
//! the tax) is the features track's column. This is the art half's server:
//! the town's plat is **staked at startup from the town's own facts** — the
//! pad rectangle every other town system reads (D31), expanded by the pad's
//! own margin — so the country says, before any claim exists, that the town
//! stands on ground the town has claimed. Four stakes, one at each corner of
//! the plat, each standing on the ground height of its own column, each
//! turned to face the town it marks.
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
/// way its placard looks. The position is the ground under the stake — the
/// GLB's origin convention, the same one the herd ox and the dog carry — and
/// the yaw turns the stake's face (+y in the model) toward the town.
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
/// order. Each stands on the ground height of its own column and faces the
/// middle of the pad — the town it marks.
pub fn place(world: &mut World) -> Vec<Stake> {
    let cx = (PAD_X0 + PAD_X1) as f32 / 2.0 + 0.5;
    let cz = (PAD_Z0 + PAD_Z1) as f32 / 2.0 + 0.5;
    plat_corners()
        .into_iter()
        .map(|(x, z)| {
            let y = world.ground_height(x, z) as f32;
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
    fn every_stake_stands_on_its_own_ground() {
        let mut w = world();
        for s in place(&mut w) {
            let x = s.position[0] as i32;
            let z = s.position[2] as i32;
            assert_eq!(
                s.position[1],
                w.ground_height(x, z) as f32,
                "the stake at ({x},{z}) stands on the ground of its column"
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
