//! The saloon's swinging doors — D112's mechanism, roadmap F6's instance.
//!
//! D112 specced the rule on 2026-12-09 and it is followed here to the letter:
//!
//! - **Server-owned state.** An angle, a spring and a velocity per leaf,
//!   ticked by the server's own sixty-hertz clock and published like every
//!   other server-owned fact. The client renders the angle it is told and
//!   predicts nothing about the door (D24, D30).
//! - **Pushed, not clicked.** A leaf's angle answers the bodies passing
//!   through its cell — a player's or the townsman's — and the spring carries
//!   it home. It opens on the way in and flaps shut behind you. There is no
//!   click, no script and no timeline: the flap is the physics.
//! - **Both ways.** A saloon door hangs on a pin and was never meant to swing
//!   one way only. `angle` is signed: positive swings the leaf toward the
//!   room, negative swings it toward the street, and the clamp at either end
//!   is the stop it bangs against.
//!
//! What this module is **not**: a collider. The leaf is detail the body pushes
//! through, the way D112 put it — the world's ground is a stack of solid
//! runs and a swinging leaf is not a voxel, so the door gives way to the body
//! and the body gives way to nothing. What makes the door real is that the
//! angle is the server's: two clients see the same flap, and a client that
//! draws its own door is a lie.
//!
//! The leaves are built from the town's own plan — the saloon's door opening
//! is the plan's, the jambs are the plan's — so a town without a saloon has
//! no doors, and `--no-town` publishes none: the negative control like
//! everything else the server owns.

use westworld_world::town::{Building, TOWN_GROUND};

/// The far limit of a leaf's swing, radians: about 109°, a batwing's stop.
/// Past this the leaf has banged its jamb, and the spring has it back.
pub const MAX_SWING: f32 = 1.9;
/// The spring's stiffness: what carries the leaf home after a body has gone
/// through. Underdamped against the damping below — a flap, not a glide.
pub const SPRING: f32 = 55.0;
/// The damping: what keeps the flap from ringing forever.
pub const DAMPING: f32 = 7.5;
/// How close a body must be to a leaf's pin to push it, blocks.
pub const PUSH_REACH: f32 = 0.85;
/// Below this across-the-plane speed a body is standing, not pushing.
pub const PUSH_SPEED: f32 = 0.25;
/// How far from the plane a pushing body still swings the leaf fully.
pub const PUSH_DEPTH: f32 = 0.55;
/// What a walking body holds the leaf open at the most, radians.
pub const MAX_PUSH_OPEN: f32 = 1.55;
/// What a body standing in the doorway holds the leaf ajar at — a fraction
/// of the walking push, on the body's own side of the plane.
pub const STANDING_HOLD: f32 = 0.45;
/// The fastest a leaf's angular velocity may run, radians per second: the
/// numerical guard, far past any flap the town can produce.
const VEL_CAP: f32 = 14.0;

/// One leaf of one door, as the server owns it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorLeaf {
    /// The door this leaf hangs on.
    pub id: u32,
    /// Which leaf of the door: 0 hangs on the south jamb and reaches across
    /// the opening to the north; 1 hangs on the north jamb and reaches back.
    /// The client turns the same GLB half a circle for the second — the leaf
    /// is symmetric front to back.
    pub leaf: u32,
    /// The pin's place in the world, at floor level. The client composites
    /// the leaf's GLB here, at the angle below.
    pub hinge: [f32; 3],
    /// The swing, radians, signed: positive toward the room, negative toward
    /// the street. Zero is closed.
    pub angle: f32,
    /// The angular velocity, radians per second. The client's squeak tracks
    /// it (D112): a door nudged open is a quiet creak, one shoved through is
    /// a proper flap.
    pub vel: f32,
}

/// One leaf as it goes down the wire.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct DoorPublished {
    pub id: u32,
    pub leaf: u32,
    pub hinge: [f32; 3],
    pub angle: f32,
    pub vel: f32,
}

/// The town's doors: every leaf the server owns, ticked together.
#[derive(Clone, Debug, Default)]
pub struct Doors {
    leaves: Vec<DoorLeaf>,
    /// The direction out of the door: +1 when the street is at +x (the west
    /// row). The saloon stands on the west row, so this is +1 today; the
    /// field is here because the mechanism is Layer 1 and the instance is
    /// not the mechanism.
    outward: f32,
}

impl Doors {
    /// The town's doors, from the town's own plan: the saloon's door opening
    /// is the plan's, and the jambs are the opening's edges. A town with no
    /// saloon — or no town — has no doors.
    pub fn from_town(buildings: &[Building]) -> Option<Self> {
        let b = buildings.iter().find(|b| b.name == "saloon")?;
        if b.door_width != 1 {
            // The instance D112 specced is the double door of a one-block
            // opening. A wider opening is a different door and a different
            // unit; until one is built, the plan says so.
            return None;
        }
        let out = b.side.outward() as f32;
        // The door plane: the middle of the front wall's thickness. The
        // jambs: the opening's two edges, inset a pin's breadth so the leaf
        // hangs in the opening and not in the wall.
        let plane_x = b.front_x() as f32 + 0.5;
        let floor_y = (TOWN_GROUND + 1) as f32;
        let z_south = b.door_z as f32;
        let z_north = b.door_z as f32 + 1.0;
        Some(Self {
            outward: out,
            leaves: vec![
                DoorLeaf {
                    id: 0,
                    leaf: 0,
                    hinge: [plane_x, floor_y, z_south + 0.06],
                    angle: 0.0,
                    vel: 0.0,
                },
                DoorLeaf {
                    id: 0,
                    leaf: 1,
                    hinge: [plane_x, floor_y, z_north - 0.06],
                    angle: 0.0,
                    vel: 0.0,
                },
            ],
        })
    }

    /// One tick of the server's clock: the bodies push, the springs carry.
    ///
    /// `bodies` is every body the server owns that can walk — the players and
    /// the townsman — as (position, velocity). A body pushes a leaf when it
    /// is within reach of the leaf's pin and low enough to be a body and not
    /// a bird: the leaf's answer is the angle it must open to let the body
    /// through, in the direction the body is going.
    pub fn tick(&mut self, dt: f32, bodies: &[([f32; 3], [f32; 3])]) {
        for leaf in &mut self.leaves {
            let mut target = 0.0f32;
            for (pos, vel) in bodies {
                // Across the plane: + is the street side, − is the room side.
                let across = (pos[0] - leaf.hinge[0]) * self.outward;
                let along = pos[2] - leaf.hinge[2];
                let reach = (across * across + along * along).sqrt();
                if reach > PUSH_REACH {
                    continue;
                }
                // A body is a body: its feet on the floor's level, its head
                // below the leaf's top.
                if pos[1] + 0.2 < leaf.hinge[1] || pos[1] > leaf.hinge[1] + 1.6 {
                    continue;
                }
                let v_across = vel[0] * self.outward;
                if v_across.abs() > PUSH_SPEED {
                    // Pushing: the leaf swings the way the body is going.
                    // Moving toward the room (v_across < 0) swings it in
                    // (angle positive); moving toward the street swings it
                    // out. The deeper into the sweep the body is, the wider
                    // the leaf must be.
                    let dir = -v_across.signum();
                    let open = (1.0 - across.abs() / PUSH_DEPTH).clamp(0.15, 1.0);
                    let want = dir * open * MAX_PUSH_OPEN;
                    if want.abs() > target.abs() {
                        target = want;
                    }
                } else if across.abs() < 0.3 {
                    // Standing in the doorway: the leaf stays ajar on the
                    // body's own side, the way a door hangs when a body has
                    // stopped in it.
                    let want = -across.signum() * STANDING_HOLD * MAX_PUSH_OPEN;
                    if want.abs() > target.abs() {
                        target = want;
                    }
                }
            }
            // The spring and the damper: the flap is the physics (D112).
            let accel = SPRING * (target - leaf.angle) - DAMPING * leaf.vel;
            leaf.vel = (leaf.vel + accel * dt).clamp(-VEL_CAP, VEL_CAP);
            leaf.angle += leaf.vel * dt;
            if leaf.angle > MAX_SWING {
                leaf.angle = MAX_SWING;
                if leaf.vel > 0.0 {
                    // The jamb's stop: the leaf bangs and loses a third of
                    // its flap to it.
                    leaf.vel *= -0.25;
                }
            }
            if leaf.angle < -MAX_SWING {
                leaf.angle = -MAX_SWING;
                if leaf.vel < 0.0 {
                    leaf.vel *= -0.25;
                }
            }
        }
    }

    /// The leaves as they go down the wire.
    pub fn published(&self) -> Vec<DoorPublished> {
        self.leaves
            .iter()
            .map(|l| DoorPublished {
                id: l.id,
                leaf: l.leaf,
                hinge: l.hinge,
                angle: l.angle,
                vel: l.vel,
            })
            .collect()
    }

    /// How many leaves the town's doors carry.
    pub fn leaf_count(&self) -> usize {
        self.leaves.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saloon() -> Building {
        // The plan's own saloon, as `building_specs` builds it: the west
        // row, one storey, the door at z 24 one block wide and two high.
        let plank = westworld_core::block_id("plank");
        let stone = westworld_core::block_id("dark_stone");
        let wall_top = TOWN_GROUND + 4;
        Building {
            name: "saloon",
            side: westworld_world::town::Side::West,
            z0: 18,
            z1: 29,
            storeys: 1,
            wall: plank,
            base: stone,
            roof: westworld_core::block_id("tin"),
            parapet: 1,
            porch: false,
            sign: true,
            painted_sign: false,
            door_z: 24,
            door_width: 1,
            door_height: 2,
            wall_top,
            roof_y: wall_top + 1,
        }
    }

    fn doors() -> Doors {
        Doors::from_town(&[saloon()]).expect("the saloon's doors")
    }

    #[test]
    fn the_town_hangs_two_leaves_on_the_saloon_door() {
        let d = doors();
        assert_eq!(d.leaf_count(), 2);
        let published = d.published();
        // The jambs: the opening's edges, a pin's breadth in, on the door
        // plane — the middle of the front wall's thickness.
        let plane = 24.5f32;
        let floor = (TOWN_GROUND + 1) as f32;
        assert!((published[0].hinge[0] - plane).abs() < 0.01);
        assert!((published[0].hinge[1] - floor).abs() < 0.01);
        assert!((published[0].hinge[2] - 24.06).abs() < 0.01);
        assert!((published[1].hinge[2] - 24.94).abs() < 0.01);
        assert_eq!(published[0].leaf, 0);
        assert_eq!(published[1].leaf, 1);
    }

    #[test]
    fn a_town_without_a_saloon_has_no_doors() {
        assert!(Doors::from_town(&[]).is_none());
    }

    #[test]
    fn a_body_walking_in_swing_the_leaves_and_the_spring_closes_them() {
        let mut d = doors();
        let floor = (TOWN_GROUND + 1) as f32;
        let dt = 1.0 / 60.0;
        // A body on the boardwalk walking through the door: the street is at
        // +x, so it moves at -x.
        let mut pos = [25.4, floor, 24.5];
        let vel = [-2.2, 0.0, 0.0];
        let mut peak = 0.0f32;
        for _ in 0..40 {
            pos[0] += vel[0] * dt;
            d.tick(dt, &[(pos, vel)]);
            peak = peak.max(d.published()[0].angle.abs());
        }
        assert!(
            peak > 0.8,
            "a body walking through the door only swung it {peak:.2} rad"
        );
        // The body is through and gone: the spring carries the leaves home.
        let far = [18.0, floor, 24.5];
        for _ in 0..600 {
            d.tick(dt, &[(far, [0.0, 0.0, 0.0])]);
        }
        for leaf in d.published() {
            assert!(
                leaf.angle.abs() < 0.02,
                "the leaf stayed open at {:.2} rad with nobody at it",
                leaf.angle
            );
            assert!(leaf.vel.abs() < 0.02, "the leaf is still moving");
        }
    }

    #[test]
    fn a_body_walking_out_swing_the_leaves_the_other_way() {
        let mut d = doors();
        let floor = (TOWN_GROUND + 1) as f32;
        let dt = 1.0 / 60.0;
        // From the room to the street: +x.
        let pos = [24.5, floor, 24.5];
        let vel = [2.2, 0.0, 0.0];
        let mut peak = 0.0f32;
        for _ in 0..30 {
            d.tick(dt, &[(pos, vel)]);
            peak = peak.min(d.published()[0].angle);
        }
        assert!(
            peak < -0.5,
            "a body walking out swung the leaf {peak:.2} rad — the wrong way"
        );
    }

    #[test]
    fn the_leaves_bang_their_stops_and_never_run_away() {
        let mut d = doors();
        let floor = (TOWN_GROUND + 1) as f32;
        let dt = 1.0 / 60.0;
        // A body shoved through at a sprint: the leaf must reach its stop
        // and no further, and the velocity must stay inside the cap.
        let pos = [25.2, floor, 24.5];
        let vel = [-8.0, 0.0, 0.0];
        for _ in 0..120 {
            d.tick(dt, &[(pos, vel)]);
            for leaf in d.published() {
                assert!(leaf.angle.abs() <= MAX_SWING + 1e-4);
                assert!(leaf.vel.abs() <= VEL_CAP + 1e-4);
            }
        }
    }

    #[test]
    fn a_body_far_from_the_door_leaves_it_alone() {
        let mut d = doors();
        let floor = (TOWN_GROUND + 1) as f32;
        let dt = 1.0 / 60.0;
        // The townsman on his rounds, a hundred blocks off: the door hangs.
        for _ in 0..120 {
            d.tick(dt, &[([80.0, floor, 60.0], [-3.0, 0.0, 0.0])]);
        }
        for leaf in d.published() {
            assert_eq!(leaf.angle, 0.0);
            assert_eq!(leaf.vel, 0.0);
        }
    }

    #[test]
    fn a_body_standing_in_the_doorway_holds_the_leaves_ajar() {
        let mut d = doors();
        let floor = (TOWN_GROUND + 1) as f32;
        let dt = 1.0 / 60.0;
        // Standing just inside the room side of the plane: the leaves hold
        // ajar on that side — swung in, positive.
        let pos = [24.35, floor, 24.5];
        for _ in 0..60 {
            d.tick(dt, &[(pos, [0.0, 0.0, 0.0])]);
        }
        let held = d.published()[0].angle;
        assert!(
            held > 0.2 && held < MAX_PUSH_OPEN * STANDING_HOLD + 0.05,
            "a standing body holds the leaf at {held:.2} rad"
        );
    }

    #[test]
    fn the_doors_are_reproducible() {
        // The same town, the same bodies, the same ticks: the same angles. A
        // door that flaps differently on the second server is a door nobody
        // can meet.
        let run = || {
            let mut d = doors();
            let floor = (TOWN_GROUND + 1) as f32;
            let dt = 1.0 / 60.0;
            let mut pos = [25.4, floor, 24.5];
            let vel = [-2.2, 0.0, 0.0];
            for _ in 0..90 {
                pos[0] += vel[0] * dt;
                d.tick(dt, &[(pos, vel)]);
            }
            d.published()
        };
        assert_eq!(run(), run());
    }
}
