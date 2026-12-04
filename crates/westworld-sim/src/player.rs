//! The player: a Rapier capsule, and the rules that make it walk like a
//! person rather than like a ball (D27).

use std::collections::HashMap;
use std::sync::Arc;

use rapier3d::pipeline::PhysicsWorld;
use rapier3d::prelude::*;
use westworld_core::{is_solid, BlockId, CHUNK_H, CHUNK_W};

use crate::ground::ChunkGround;
use crate::{GRAVITY, TICK};

/// How tall the body is, in blocks.
pub const PLAYER_HEIGHT: f32 = 1.8;
/// The radius of the capsule.
pub const PLAYER_RADIUS: f32 = 0.3;
/// How far above the feet the eyes are.
pub const EYE_HEIGHT: f32 = 1.62;

/// Walking speed, in blocks a second.
pub const WALK_SPEED: f32 = 3.4;
/// Sprinting speed.
pub const SPRINT_SPEED: f32 = 4.7;
/// The upward speed a jump starts with.
pub const JUMP_SPEED: f32 = 7.6;

/// What the player wants to do this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerInput {
    /// -1..=1, forward positive.
    pub forward: f32,
    /// -1..=1, right positive.
    pub strafe: f32,
    pub jump: bool,
    pub sprint: bool,
    /// The direction the player faces, in radians. `0` looks toward `-z`;
    /// increasing yaw turns left.
    pub yaw: f32,
}

/// Where the player is and what it is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerState {
    /// The feet.
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub grounded: bool,
}

/// The unit vector a yaw points along, on the ground plane.
pub fn forward_vector(yaw: f32) -> [f32; 2] {
    [-yaw.sin(), -yaw.cos()]
}

/// The simulation: the physics world, the player's body and the ground of
/// every chunk the player has been told about.
pub struct Sim {
    world: PhysicsWorld,
    body: RigidBodyHandle,
    grounds: HashMap<(i32, i32), ChunkGround>,
    blocks: HashMap<(i32, i32), Arc<Vec<BlockId>>>,
    collider_handles: HashMap<(i32, i32), Vec<ColliderHandle>>,
    grounded: bool,
    /// Whether the body is allowed to move at all — the tests switch the
    /// colliders off to prove that the colliders are what stops the player.
    collision_enabled: bool,
}

impl Default for Sim {
    fn default() -> Self {
        Self::new()
    }
}

impl Sim {
    pub fn new() -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, GRAVITY, 0.0);
        world.integration_parameters.dt = TICK;

        let half = PLAYER_HEIGHT * 0.5 - PLAYER_RADIUS;
        let body = world.insert_body(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(0.0, 80.0, 0.0))
                .lock_rotations()
                .can_sleep(false)
                .ccd_enabled(true),
        );
        // The capsule is attached to the body, so moving the body moves it.
        world.insert_collider(
            ColliderBuilder::capsule_y(half, PLAYER_RADIUS)
                .friction(0.0)
                .restitution(0.0)
                .friction_combine_rule(CoefficientCombineRule::Min),
            Some(body),
        );

        Self {
            world,
            body,
            grounds: HashMap::new(),
            blocks: HashMap::new(),
            collider_handles: HashMap::new(),
            grounded: false,
            collision_enabled: true,
        }
    }

    /// Put the player somewhere with a velocity: what a reconciliation does
    /// when it rewinds to the server's answer (D30). A correction that only
    /// moved the body and threw the velocity away would make the player
    /// stumble on every packet.
    pub fn set_state(&mut self, position: [f32; 3], velocity: [f32; 3]) {
        let centre = [position[0], position[1] + PLAYER_HEIGHT * 0.5, position[2]];
        let body = self
            .world
            .bodies
            .get_mut(self.body)
            .expect("the player's body exists");
        body.set_translation(Vector::new(centre[0], centre[1], centre[2]), true);
        body.set_linvel(Vector::new(velocity[0], velocity[1], velocity[2]), true);
        self.grounded = false;
    }

    /// A simulation with no collision at all, for the negative controls.
    pub fn without_collision(mut self) -> Self {
        self.collision_enabled = false;
        self
    }

    /// Put the player somewhere, standing still.
    pub fn teleport(&mut self, position: [f32; 3]) {
        let centre = [position[0], position[1] + PLAYER_HEIGHT * 0.5, position[2]];
        self.world
            .bodies
            .get_mut(self.body)
            .expect("the player's body exists")
            .set_translation(Vector::new(centre[0], centre[1], centre[2]), true);
        self.world
            .bodies
            .get_mut(self.body)
            .expect("the player's body exists")
            .set_linvel(Vector::new(0.0, 0.0, 0.0), true);
        self.grounded = false;
    }

    /// The chunk's blocks arrived, or changed: build its ground.
    ///
    /// The new ground goes in **before** the old ground comes out, so a
    /// player standing on the changed blocks is never standing on nothing
    /// for a tick (D33).
    pub fn set_chunk(&mut self, cx: i32, cz: i32, blocks: Arc<Vec<BlockId>>) {
        let ground = ChunkGround::from_blocks(&blocks);
        let x0 = cx as f32 * CHUNK_W as f32;
        let z0 = cz as f32 * CHUNK_W as f32;

        let mut handles = Vec::with_capacity(ground.runs.len());
        if self.collision_enabled {
            for run in &ground.runs {
                let (centre, half) = ChunkGround::run_box(run);
                let desc = ColliderBuilder::cuboid(half[0], half[1], half[2])
                    .translation(Vector::new(x0 + centre[0], centre[1], z0 + centre[2]))
                    .friction(0.0)
                    .restitution(0.0);
                handles.push(self.world.insert_collider(desc, None));
            }
        }
        if let Some(old) = self.collider_handles.remove(&(cx, cz)) {
            for h in old {
                self.world.remove_collider(h);
            }
        }
        self.collider_handles.insert((cx, cz), handles);
        self.grounds.insert((cx, cz), ground);
        self.blocks.insert((cx, cz), blocks);
    }

    /// The chunk went out of range: its ground goes with it.
    pub fn remove_chunk(&mut self, cx: i32, cz: i32) {
        if let Some(old) = self.collider_handles.remove(&(cx, cz)) {
            for h in old {
                self.world.remove_collider(h);
            }
        }
        self.grounds.remove(&(cx, cz));
        self.blocks.remove(&(cx, cz));
    }

    /// How many ground colliders exist. Pinned by a test, because the whole
    /// point of the run model is that it stays cheap.
    pub fn collider_count(&self) -> usize {
        self.collider_handles.values().map(Vec::len).sum()
    }

    /// Is there a solid block at this world position?
    pub fn solid_at(&self, x: i32, y: i32, z: i32) -> bool {
        if y < 0 || y >= CHUNK_H as i32 {
            return false;
        }
        let cx = x.div_euclid(CHUNK_W as i32);
        let cz = z.div_euclid(CHUNK_W as i32);
        let Some(blocks) = self.blocks.get(&(cx, cz)) else {
            return false;
        };
        let lx = x.rem_euclid(CHUNK_W as i32) as usize;
        let lz = z.rem_euclid(CHUNK_W as i32) as usize;
        is_solid(blocks[(lz * CHUNK_W + lx) * CHUNK_H + y as usize])
    }

    /// The player's state right now.
    pub fn state(&self) -> PlayerState {
        let body = self.world.bodies.get(self.body).expect("the body exists");
        let t = body.translation();
        let v = body.linvel();
        PlayerState {
            position: [t.x, t.y - PLAYER_HEIGHT * 0.5, t.z],
            velocity: [v.x, v.y, v.z],
            grounded: self.grounded,
        }
    }

    /// Advance one tick.
    pub fn step(&mut self, input: &PlayerInput) -> PlayerState {
        let state = self.state();

        // The horizontal velocity is set outright: the walk is responsive
        // because nothing has to accelerate the body sideways.
        let speed = if input.sprint {
            SPRINT_SPEED
        } else {
            WALK_SPEED
        };
        let fwd = forward_vector(input.yaw);
        let (fx, fz) = (fwd[0], fwd[1]);
        // Right of forward, on the ground plane.
        let (rx, rz) = (-fz, fx);
        let mut wish = [
            fx * input.forward + rx * input.strafe,
            fz * input.forward + rz * input.strafe,
        ];
        let len = (wish[0] * wish[0] + wish[1] * wish[1]).sqrt();
        if len > 1.0 {
            wish[0] /= len;
            wish[1] /= len;
        }
        let mut vy = state.velocity[1];
        if input.jump && self.grounded {
            vy = JUMP_SPEED;
            self.grounded = false;
        }

        {
            let body = self
                .world
                .bodies
                .get_mut(self.body)
                .expect("the body exists");
            body.set_linvel(Vector::new(wish[0] * speed, vy, wish[1] * speed), true);
        }

        self.world.step();

        // Grounded: the body has stopped falling and there is ground under
        // its feet. The blocks answer this rather than a physics query, so
        // the answer is exactly the world the player was shown.
        let after = self.state();
        let feet = after.position[1];
        let probe_y = (feet - 0.06).floor() as i32;
        let mut over_ground = false;
        for dx in [-0.25f32, 0.25] {
            for dz in [-0.25f32, 0.25] {
                let x = (after.position[0] + dx).floor() as i32;
                let z = (after.position[2] + dz).floor() as i32;
                if self.solid_at(x, probe_y, z) {
                    over_ground = true;
                }
            }
        }
        self.grounded = after.velocity[1].abs() < 0.6 && over_ground;

        // A player who has fallen out of the world is put back on it rather
        // than left falling for ever.
        if after.position[1] < -32.0 {
            self.teleport([after.position[0], 120.0, after.position[2]]);
        }

        self.state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    const GROUND: usize = 40;

    fn flat_chunk() -> Vec<BlockId> {
        let mut blocks = vec![0u16; CHUNK_W * CHUNK_W * CHUNK_H];
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                for y in 0..=GROUND {
                    blocks[(z * CHUNK_W + x) * CHUNK_H + y] = stone;
                }
            }
        }
        blocks
    }

    /// A sim with a flat floor and a wall two blocks high at `x = wall_x`,
    /// standing on the floor.
    fn sim_with_wall(wall_x: usize) -> Sim {
        let mut blocks = flat_chunk();
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for y in GROUND + 1..=GROUND + 2 {
                blocks[(z * CHUNK_W + wall_x) * CHUNK_H + y] = stone;
            }
        }
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(blocks));
        sim
    }

    fn walk(sim: &mut Sim, input: PlayerInput, ticks: usize) -> PlayerState {
        let mut state = sim.state();
        for _ in 0..ticks {
            state = sim.step(&input);
        }
        state
    }

    #[test]
    fn the_player_lands_and_stands() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        sim.teleport([8.5, GROUND as f32 + 4.0, 8.5]);
        let state = walk(&mut sim, PlayerInput::default(), 180);
        assert!(state.grounded, "the player never landed");
        assert!(
            (state.position[1] - (GROUND as f32 + 1.0)).abs() < 0.02,
            "the player stands at {} instead of on the ground",
            state.position[1]
        );
    }

    #[test]
    fn the_player_walks_at_the_walking_speed() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        sim.teleport([2.5, GROUND as f32 + 1.0, 8.5]);
        // Facing -z, so the walk runs along z.
        let input = PlayerInput {
            forward: 1.0,
            yaw: 0.0,
            ..Default::default()
        };
        let before = sim.state().position;
        let after = walk(&mut sim, input, 60);
        let moved = (after.position[2] - before[2]).abs();
        assert!(
            (moved - WALK_SPEED).abs() < 0.15,
            "walked {moved} blocks in a second, expected about {WALK_SPEED}"
        );
    }

    #[test]
    fn the_player_sprints_faster_than_it_walks() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        sim.teleport([2.5, GROUND as f32 + 1.0, 12.5]);
        let input = PlayerInput {
            forward: 1.0,
            sprint: true,
            yaw: 0.0,
            ..Default::default()
        };
        let before = sim.state().position;
        let after = walk(&mut sim, input, 60);
        let moved = (after.position[2] - before[2]).abs();
        assert!(
            (moved - SPRINT_SPEED).abs() < 0.15,
            "sprinted {moved} blocks in a second, expected about {SPRINT_SPEED}"
        );
        const { assert!(SPRINT_SPEED > WALK_SPEED) };
    }

    #[test]
    fn the_player_stops_at_the_foot_of_a_step() {
        // A wall at x = 8; the player walks east into it and must stop.
        let mut sim = sim_with_wall(8);
        sim.teleport([4.5, GROUND as f32 + 1.0, 8.5]);
        let input = PlayerInput {
            // Yaw of -90 degrees faces +x.
            forward: 1.0,
            yaw: -std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        let state = walk(&mut sim, input, 240);
        assert!(
            state.position[0] < 8.0,
            "the player walked through the wall to x={}",
            state.position[0]
        );
        assert!(
            state.position[0] > 7.4,
            "the player stopped short of the wall at x={}",
            state.position[0]
        );
    }

    #[test]
    fn without_colliders_the_player_walks_through_the_wall() {
        // The negative control: the mechanism that stops the player is the
        // ground's colliders, and nothing else.
        let mut blocks = flat_chunk();
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for y in GROUND + 1..=GROUND + 2 {
                blocks[(z * CHUNK_W + 8) * CHUNK_H + y] = stone;
            }
        }
        let mut sim = Sim::new().without_collision();
        sim.set_chunk(0, 0, Arc::new(blocks));
        sim.teleport([4.5, GROUND as f32 + 1.0, 8.5]);
        let input = PlayerInput {
            forward: 1.0,
            yaw: -std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        let state = walk(&mut sim, input, 240);
        assert!(
            state.position[0] > 9.0,
            "with the colliders off the player should walk through, but stopped at x={}",
            state.position[0]
        );
    }

    #[test]
    fn the_player_jumps_and_lands_where_it_started() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        sim.teleport([8.5, GROUND as f32 + 1.0, 8.5]);
        // Settle first.
        walk(&mut sim, PlayerInput::default(), 30);
        let start = sim.state().position;
        let mut highest = start[1];
        let mut state = sim.state();
        for i in 0..120 {
            state = sim.step(&PlayerInput {
                jump: i == 0,
                ..Default::default()
            });
            highest = highest.max(state.position[1]);
        }
        assert!(
            highest - start[1] > 1.0,
            "the jump only reached {} blocks",
            highest - start[1]
        );
        assert!(state.grounded, "the player did not land");
        assert!(
            (state.position[0] - start[0]).abs() < 0.01
                && (state.position[2] - start[2]).abs() < 0.01,
            "the player drifted in the air"
        );
    }

    #[test]
    fn the_player_walks_under_an_arch() {
        // D34: air is air. A lintel over a doorway must not make the column
        // solid.
        let mut blocks = flat_chunk();
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for y in GROUND + 3..=GROUND + 4 {
                blocks[(z * CHUNK_W + 8) * CHUNK_H + y] = stone;
            }
        }
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(blocks));
        sim.teleport([4.5, GROUND as f32 + 1.0, 8.5]);
        let input = PlayerInput {
            forward: 1.0,
            yaw: -std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        let state = walk(&mut sim, input, 240);
        assert!(
            state.position[0] > 10.0,
            "the player stopped under the arch at x={}",
            state.position[0]
        );
    }

    #[test]
    fn flat_ground_costs_one_collider_a_column() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        assert_eq!(sim.collider_count(), CHUNK_W * CHUNK_W);
    }

    #[test]
    fn a_changed_chunk_brings_its_ground_with_it() {
        // D33: a block another client placed must be solid here too.
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        sim.teleport([4.5, GROUND as f32 + 1.0, 8.5]);
        let input = PlayerInput {
            forward: 1.0,
            yaw: -std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        // Walk east: nothing in the way.
        let before = walk(&mut sim, input, 120);
        assert!(before.position[0] > 8.0);

        // Now a wall appears at x = 12 and the chunk is handed over again.
        let mut blocks = flat_chunk();
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for y in GROUND + 1..=GROUND + 2 {
                blocks[(z * CHUNK_W + 12) * CHUNK_H + y] = stone;
            }
        }
        sim.set_chunk(0, 0, Arc::new(blocks));
        sim.teleport([9.5, GROUND as f32 + 1.0, 8.5]);
        let after = walk(&mut sim, input, 240);
        assert!(
            after.position[0] < 12.0,
            "the new wall is not solid: the player reached x={}",
            after.position[0]
        );
    }

    #[test]
    fn a_removed_chunk_takes_its_ground_away() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        assert_eq!(sim.collider_count(), CHUNK_W * CHUNK_W);
        sim.remove_chunk(0, 0);
        assert_eq!(sim.collider_count(), 0);
    }

    #[test]
    fn setting_the_state_moves_the_body_and_keeps_its_velocity() {
        let mut sim = Sim::new();
        sim.set_chunk(0, 0, Arc::new(flat_chunk()));
        sim.set_state([8.5, GROUND as f32 + 3.0, 8.5], [0.0, -5.0, 0.0]);
        let state = sim.state();
        assert!((state.position[0] - 8.5).abs() < 1e-6);
        assert!((state.position[1] - (GROUND as f32 + 3.0)).abs() < 1e-6);
        assert!((state.velocity[1] + 5.0).abs() < 1e-6);
        // The fall continues from the velocity it was given rather than
        // starting again from rest: a correction that threw the velocity away
        // would make the player stumble on every packet.
        let after = sim.step(&PlayerInput::default());
        assert!(
            after.velocity[1] < -5.0,
            "the vertical velocity was thrown away: {}",
            after.velocity[1]
        );
    }

    #[test]
    fn the_simulation_is_deterministic() {
        let run = || {
            let mut sim = Sim::new();
            sim.set_chunk(0, 0, Arc::new(flat_chunk()));
            sim.teleport([8.5, GROUND as f32 + 1.0, 8.5]);
            walk(
                &mut sim,
                PlayerInput {
                    forward: 1.0,
                    strafe: 0.4,
                    yaw: 0.7,
                    ..Default::default()
                },
                200,
            )
        };
        assert_eq!(run(), run());
    }
}
