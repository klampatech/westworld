//! The client's game state: the world it was sent, the body it predicts, and
//! the camera that is the body's eyes.
//!
//! Nothing here is authoritative (D24, D30). The chunks came from the
//! server; the player's position is a prediction that the server's answer
//! will correct. What the client *does* own is the frame: which chunks are
//! meshed, where the camera is, and what the HUD says.

use std::sync::Arc;

use westworld_core::atlas::AtlasManifest;
use westworld_core::{BlockId, Chunk, CHUNK_H, CHUNK_W};
use westworld_sim::{PlayerInput, PlayerState, Sim, EYE_HEIGHT};

use crate::math::{look_at, multiply, perspective, view_direction, Mat4};
use crate::mesh::{mesh_chunk, Mesh, Sun};
use crate::predict::{Plan, Predictor};
use crate::render::Frame;
use crate::stream::{chunk_of, StreamStats, Streamer, WANT_RADIUS};
use crate::world::ChunkStore;

/// The vertical field of view, in radians. Seventy degrees is a comfortable
/// first-person view without the fish-eye a wider one gives a voxel world.
pub const FOV: f32 = 70.0 * std::f32::consts::PI / 180.0;
/// How far the camera can see, in blocks.
pub const FAR: f32 = 400.0;
/// The near plane. Close enough to walk up to a wall, far enough that a
/// 24-bit depth buffer does not fight.
pub const NEAR: f32 = 0.08;

/// The client's game.
pub struct Game {
    pub store: ChunkStore,
    pub streamer: Streamer,
    pub sim: Sim,
    pub atlas: AtlasManifest,
    pub sun: Sun,
    pub yaw: f32,
    pub pitch: f32,
    /// Smoothed frame time in milliseconds, for the HUD (D39).
    pub frame_ms: f32,
    /// How many chunks have been meshed since the client started.
    pub meshes_built: usize,
    /// How many quads the client has drawn geometry for.
    pub quads: usize,
}

impl Game {
    pub fn new(atlas: AtlasManifest) -> Self {
        Self {
            store: ChunkStore::new(),
            streamer: Streamer::new(),
            sim: Sim::new(),
            atlas,
            sun: Sun::default(),
            yaw: 0.0,
            pitch: 0.0,
            frame_ms: 0.0,
            meshes_built: 0,
            quads: 0,
        }
    }

    /// Put the player somewhere, standing still. The server says where; this
    /// is the client's copy of that answer.
    pub fn teleport(&mut self, position: [f32; 3]) {
        self.sim.teleport(position);
    }

    /// A chunk arrived from the server. It becomes part of the world the
    /// client draws, and its ground becomes part of the world the player
    /// stands on — a chunk that arrives brings its ground with it (D33).
    pub fn on_chunk(&mut self, chunk: Chunk) {
        let key = (chunk.cx, chunk.cz);
        let blocks = to_column_major(&chunk);
        self.store.insert(chunk);
        self.sim.set_chunk(key.0, key.1, blocks);
        self.streamer.on_chunk(key);
    }

    /// A chunk changed on the server and came back. The old ground goes and
    /// the new ground arrives with it (D33).
    pub fn on_chunk_changed(&mut self, chunk: Chunk) {
        let key = (chunk.cx, chunk.cz);
        let blocks = to_column_major(&chunk);
        self.store.insert(chunk);
        self.sim.set_chunk(key.0, key.1, blocks);
        self.streamer.on_edit(key);
    }

    /// A chunk went out of range: its geometry and its ground go with it.
    pub fn drop_chunk(&mut self, key: (i32, i32)) {
        self.store.remove(key.0, key.1);
        self.sim.remove_chunk(key.0, key.1);
        self.streamer.on_drop(key);
    }

    /// Advance the player's body by one tick.
    pub fn tick(&mut self, input: &PlayerInput) -> PlayerState {
        self.yaw = input.yaw;
        self.sim.step(input)
    }

    /// Advance the body by one tick without turning the head. A replay of
    /// inputs the server has not seen must not drag the camera back to where
    /// the player was looking when it produced them.
    pub fn replay(&mut self, input: &PlayerInput) -> PlayerState {
        self.sim.step(input)
    }

    /// Whether the client has the ground under the player yet. A body with no
    /// ground under it falls through the world, and a prediction that falls
    /// into the void is worse than no prediction at all: the client waits for
    /// the chunk it is standing on (D33).
    pub fn has_ground(&self) -> bool {
        let p = self.sim.state().position;
        let (cx, cz) = chunk_of(p[0], p[2]);
        self.store.get(cx, cz).is_some()
    }

    /// Apply a reconciliation (D30): put the body where the server says it
    /// is, replay the inputs the server has not seen on top of that, and ease
    /// the camera over the difference so a correction is not a visible jump.
    pub fn reconcile(&mut self, predictor: &mut Predictor, plan: &Plan) {
        let before = self.eye();
        self.sim.set_state(plan.position, plan.velocity);
        for sent in &plan.replay {
            let state = self.replay(&sent.input);
            predictor.rerecord(sent.seq, state);
        }
        let after = self.eye();
        if plan.snap {
            // More than two blocks is not lag, it is a different world: the
            // camera goes with the body rather than being dragged across it.
            predictor.ease = [0.0; 3];
        } else {
            for axis in 0..3 {
                predictor.ease[axis] += before[axis] - after[axis];
            }
        }
    }

    /// The chunk the camera is in.
    pub fn camera_chunk(&self) -> (i32, i32) {
        let p = self.sim.state().position;
        chunk_of(p[0], p[2])
    }

    /// The chunks to ask the server for, nearest first.
    pub fn wanted(&self) -> Vec<(i32, i32)> {
        self.streamer.to_request(&self.store, self.camera_chunk())
    }

    /// The chunks to mesh this frame.
    pub fn mesh_jobs(&mut self, budget: usize) -> Vec<((i32, i32), Mesh)> {
        let centre = self.camera_chunk();
        let keys = self.streamer.take_mesh_jobs(&self.store, centre, budget);
        let mut out = Vec::with_capacity(keys.len());
        for key in keys {
            let mesh = mesh_chunk(&self.store, key.0, key.1, &self.atlas, &self.sun);
            self.meshes_built += 1;
            self.quads += mesh.quads();
            out.push((key, mesh));
        }
        out
    }

    /// The chunks that have left the keep radius.
    pub fn chunks_to_drop(&self) -> Vec<(i32, i32)> {
        let held: Vec<(i32, i32)> = self.store.keys().collect();
        self.streamer.to_drop(self.camera_chunk(), &held)
    }

    /// The eye: the player's feet plus the eye height (D27 — the camera is
    /// the body's eyes, not a free-flying thing).
    pub fn eye(&self) -> [f32; 3] {
        let p = self.sim.state().position;
        [p[0], p[1] + EYE_HEIGHT, p[2]]
    }

    /// The direction the camera looks.
    pub fn forward(&self) -> [f32; 3] {
        view_direction(self.yaw, self.pitch)
    }

    /// The view-projection matrix.
    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        self.view_proj_at(aspect, [0.0; 3])
    }

    /// The view-projection matrix for an eye displaced by `ease` — the camera
    /// catching up with a body the server moved (D30).
    pub fn view_proj_at(&self, aspect: f32, ease: [f32; 3]) -> Mat4 {
        let eye = self.eye();
        let eye = [eye[0] + ease[0], eye[1] + ease[1], eye[2] + ease[2]];
        let view = look_at(eye, self.forward(), [0.0, 1.0, 0.0]);
        let proj = perspective(FOV, aspect, NEAR, FAR);
        multiply(&proj, &view)
    }

    /// The frame to draw. The haze ramp is tied to the streaming radius, so
    /// it ends where the world ends (D28).
    pub fn frame(&self, aspect: f32) -> Frame {
        self.frame_at(aspect, [0.0; 3])
    }

    /// The frame to draw, with the camera eased by `ease`.
    pub fn frame_at(&self, aspect: f32, ease: [f32; 3]) -> Frame {
        let edge = (WANT_RADIUS + 1) as f32 * CHUNK_W as f32;
        let eye = self.eye();
        Frame {
            view_proj: self.view_proj_at(aspect, ease),
            eye: [eye[0] + ease[0], eye[1] + ease[1], eye[2] + ease[2]],
            haze_start: edge * 0.5,
            haze_end: edge,
        }
    }

    pub fn stats(&self) -> StreamStats {
        self.streamer.stats(&self.store)
    }

    /// Record a frame time, smoothed so the HUD shows a number a person can
    /// read rather than a flicker (D39).
    pub fn record_frame(&mut self, ms: f32) {
        if self.frame_ms <= 0.0 {
            self.frame_ms = ms;
        } else {
            self.frame_ms = self.frame_ms * 0.9 + ms * 0.1;
        }
    }
}

/// The wire format is y-outermost; the simulation's ground is column-major.
/// One conversion, in one place, so the two cannot drift apart.
pub fn to_column_major(chunk: &Chunk) -> Arc<Vec<BlockId>> {
    let mut out = vec![0u16; CHUNK_W * CHUNK_W * CHUNK_H];
    for y in 0..CHUNK_H {
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                out[(z * CHUNK_W + x) * CHUNK_H + y] =
                    chunk.blocks[y * CHUNK_W * CHUNK_W + z * CHUNK_W + x];
            }
        }
    }
    Arc::new(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    fn manifest() -> AtlasManifest {
        serde_json::from_str(include_str!("../../../assets/textures/atlas.json"))
            .expect("the manifest parses")
    }

    fn ground_chunk(cx: i32, cz: i32, ground: usize) -> Chunk {
        let mut c = Chunk::empty(cx, cz);
        let stone = block_id("red_sandstone");
        for y in 0..=ground {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.set(x, y, z, stone);
                }
            }
        }
        for y in ground + 1..CHUNK_H {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.light[westworld_core::wire::cell_index(x, y, z)] = 15;
                }
            }
        }
        c
    }

    #[test]
    fn a_chunk_that_arrives_brings_its_ground_with_it() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        assert_eq!(game.sim.collider_count(), CHUNK_W * CHUNK_W);
        game.teleport([8.5, 45.0, 8.5]);
        let mut state = game.sim.state();
        for _ in 0..180 {
            state = game.tick(&PlayerInput::default());
        }
        assert!(
            state.grounded,
            "the player never landed on the arrived chunk"
        );
    }

    #[test]
    fn a_chunk_that_goes_takes_its_ground_away() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.drop_chunk((0, 0));
        assert_eq!(game.sim.collider_count(), 0);
        assert_eq!(game.store.len(), 0);
    }

    #[test]
    fn the_camera_is_the_bodys_eyes() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        let eye = game.eye();
        let feet = game.sim.state().position;
        assert!((eye[1] - (feet[1] + EYE_HEIGHT)).abs() < 1e-6);
        assert!((eye[0] - feet[0]).abs() < 1e-6);
    }

    #[test]
    fn the_haze_ends_where_the_world_ends() {
        let game = Game::new(manifest());
        let frame = game.frame(1.6);
        assert_eq!(frame.haze_end, (WANT_RADIUS + 1) as f32 * 16.0);
        assert_eq!(frame.haze_start, frame.haze_end * 0.5);
    }

    #[test]
    fn meshing_a_chunk_produces_geometry() {
        let mut game = Game::new(manifest());
        for dz in -1..=1 {
            for dx in -1..=1 {
                game.on_chunk(ground_chunk(dx, dz, 40));
            }
        }
        game.teleport([8.5, 41.0, 8.5]);
        let mut jobs = Vec::new();
        loop {
            let mut more = game.mesh_jobs(4);
            if more.is_empty() {
                break;
            }
            jobs.append(&mut more);
        }
        assert!(!jobs.is_empty(), "nothing was meshed");
        assert!(game.quads > 0);
        assert_eq!(game.meshes_built, jobs.len());
    }

    #[test]
    fn the_client_asks_for_the_chunks_around_the_camera() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        let wanted = game.wanted();
        assert!(!wanted.contains(&(0, 0)));
        assert!(wanted.contains(&(1, 0)));
    }

    #[test]
    fn the_wire_order_becomes_the_simulations_order() {
        let mut c = Chunk::empty(0, 0);
        c.set(1, 2, 3, 7);
        let column = to_column_major(&c);
        assert_eq!(column[(3 * CHUNK_W + 1) * CHUNK_H + 2], 7);
    }

    #[test]
    fn a_frame_time_is_smoothed_rather_than_flickering() {
        let mut game = Game::new(manifest());
        game.record_frame(20.0);
        assert_eq!(game.frame_ms, 20.0);
        game.record_frame(40.0);
        assert!(game.frame_ms > 20.0 && game.frame_ms < 40.0);
    }

    #[test]
    fn a_changed_chunk_replaces_the_old_one_and_remeshes_its_neighbours() {
        let mut game = Game::new(manifest());
        for dz in -1..=1 {
            for dx in -1..=1 {
                game.on_chunk(ground_chunk(dx, dz, 40));
            }
        }
        while !game.mesh_jobs(8).is_empty() {}
        let mut changed = ground_chunk(0, 0, 40);
        changed.set(8, 41, 8, block_id("plank"));
        game.on_chunk_changed(changed);
        assert!(game.streamer.dirty_len() > 0);
        // The new block is solid in the client's world.
        assert!(game.store.solid(8, 41, 8));
    }

    #[test]
    fn a_reconciliation_puts_the_body_where_the_server_says_it_is() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        for _ in 0..120 {
            game.tick(&PlayerInput::default());
        }
        let mut predictor = Predictor::new();
        let input = PlayerInput {
            forward: 1.0,
            ..Default::default()
        };
        let state = game.tick(&input);
        predictor.record(input, state);
        let state = game.tick(&input);
        predictor.record(input, state);
        let plan = predictor
            .plan(&crate::predict::Answer {
                seq: Some(1),
                position: [11.5, 41.0, 8.5],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert!(plan.snap, "three blocks is not lag");
        game.reconcile(&mut predictor, &plan);
        let p = game.sim.state().position;
        // Three blocks over, and the one input the server had not seen has
        // been replayed on top of it — walking forward at yaw 0 is `-z`.
        assert!((p[0] - 11.5).abs() < 1e-3, "the body was not moved: {p:?}");
        assert!(
            p[2] < 8.5,
            "the replayed input did not move the body: {p:?}"
        );
        assert_eq!(predictor.ease, [0.0, 0.0, 0.0], "a snap is not eased");
        assert_eq!(predictor.corrections, 1);
    }

    #[test]
    fn a_small_correction_eases_the_camera_rather_than_jumping_it() {
        let mut game = Game::new(manifest());
        game.on_chunk(ground_chunk(0, 0, 40));
        game.teleport([8.5, 41.0, 8.5]);
        for _ in 0..120 {
            game.tick(&PlayerInput::default());
        }
        let mut predictor = Predictor::new();
        let state = game.tick(&PlayerInput::default());
        predictor.record(PlayerInput::default(), state);
        let before = game.eye();
        let plan = predictor
            .plan(&crate::predict::Answer {
                seq: Some(1),
                position: [8.9, 41.0, 8.5],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert!(!plan.snap);
        game.reconcile(&mut predictor, &plan);
        // The camera is drawn where it was, and the ease carries it to the
        // body's new place over the next frames.
        let eased = game.eye();
        for axis in 0..3 {
            assert!(
                (eased[axis] + predictor.ease[axis] - before[axis]).abs() < 1e-3,
                "the camera jumped on axis {axis}"
            );
        }
        for _ in 0..200 {
            predictor.decay(1.0 / 60.0);
        }
        assert_eq!(predictor.ease, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn the_client_waits_for_the_ground_under_the_player() {
        let mut game = Game::new(manifest());
        game.teleport([8.5, 41.0, 8.5]);
        assert!(!game.has_ground(), "there is no chunk yet");
        game.on_chunk(ground_chunk(0, 0, 40));
        assert!(game.has_ground());
    }
}
