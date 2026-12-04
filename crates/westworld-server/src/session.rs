//! The server's player sessions: the server owns the player (D30).
//!
//! One `Session` per client. It holds that client's body — the same
//! `westworld-sim` capsule the client predicts with, so the two simulations
//! are the same code — and advances it on the server's own clock: sixty
//! ticks a second, one input per tick. It publishes an authoritative state:
//! the feet, the velocity, whether the body is grounded, and **the number of
//! the last input it consumed**, so the client can compare like with like.
//!
//! Three defects that a first version of this had are now rules with tests:
//!
//! - an input the server has already taken is ignored, so a retried request
//!   cannot move the player twice;
//! - a client that has gone is forgotten after five seconds (D43);
//! - an edit rebuilds the ground of the chunk it touched, for every session
//!   standing on it (D32).

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use westworld_core::{BlockId, CHUNK_W};
use westworld_sim::{PlayerInput, PlayerState, Sim};
use westworld_world::World;

/// How many chunks around the player a session keeps ground for.
pub const GROUND_RADIUS: i32 = 2;
/// How many rings beyond that a session keeps before dropping.
pub const GROUND_KEEP: i32 = 3;

/// One input as it comes down the wire.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct InputMessage {
    pub seq: u64,
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub sprint: bool,
    pub yaw: f32,
}

impl InputMessage {
    fn to_input(self) -> PlayerInput {
        PlayerInput {
            forward: self.forward,
            strafe: self.strafe,
            jump: self.jump,
            sprint: self.sprint,
            yaw: self.yaw,
        }
    }
}

/// What the server publishes about a player.
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct Published {
    /// The number of the last input the server consumed. `None` before it has
    /// consumed any.
    pub seq: Option<u64>,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub grounded: bool,
    /// The horse this player is riding, if any. The client predicts a ride
    /// with the horse's body (D12), so it has to be told which body it is.
    pub mounted: Option<u32>,
}

pub struct Session {
    pub sim: Sim,
    queue: VecDeque<InputMessage>,
    last_seq: Option<u64>,
    state: PlayerState,
    /// The horse this session rides, if any.
    mounted: Option<u32>,
    /// The yaw of the last input, so an idle tick keeps the body facing the
    /// way the player was facing rather than snapping to zero.
    yaw: f32,
    ground: HashSet<(i32, i32)>,
    /// The session's own copy of the ground, so an edit can rebuild it
    /// without asking the world for it twice.
    blocks: std::collections::HashMap<(i32, i32), Arc<Vec<BlockId>>>,
}

impl Session {
    pub fn new(world: &mut World, spawn: [f32; 3]) -> Self {
        let mut sim = Sim::new();
        sim.teleport(spawn);
        let mut session = Self {
            sim,
            queue: VecDeque::new(),
            last_seq: None,
            state: PlayerState::default(),
            mounted: None,
            yaw: 0.0,
            ground: HashSet::new(),
            blocks: std::collections::HashMap::new(),
        };
        session.refresh_ground(world);
        session.state = session.sim.state();
        session
    }

    /// Take a batch of inputs. An input the server has already consumed is
    /// ignored: a retried request must not move the player twice.
    pub fn enqueue(&mut self, inputs: &[InputMessage]) {
        for input in inputs {
            if let Some(last) = self.last_seq {
                if input.seq <= last {
                    continue;
                }
            }
            if self.queue.iter().any(|q| q.seq == input.seq) {
                continue;
            }
            self.queue.push_back(*input);
        }
        // Inputs are consumed in order, so an out-of-order batch is sorted
        // rather than trusted.
        self.queue.make_contiguous().sort_by_key(|i| i.seq);
    }

    /// Advance one tick: one input if there is one, and nothing at all if
    /// there is not — the body still falls.
    pub fn tick(&mut self, world: &mut World) {
        let input = match self.queue.pop_front() {
            Some(message) => {
                self.last_seq = Some(message.seq);
                self.yaw = message.yaw;
                message.to_input()
            }
            None => PlayerInput {
                yaw: self.yaw,
                ..Default::default()
            },
        };
        self.state = self.sim.step(&input);
        self.refresh_ground(world);
    }

    /// The horse this session rides, if any.
    pub fn mounted(&self) -> Option<u32> {
        self.mounted
    }

    /// Mount or dismount. The body changes shape — a horse is taller and
    /// longer than a person — and the feet stay where they are.
    pub fn set_mounted(&mut self, horse: Option<u32>) {
        self.mounted = horse;
        self.sim.set_mounted(horse.is_some());
    }

    /// Put the body somewhere, standing still, keeping the heading.
    pub fn place(&mut self, position: [f32; 3]) {
        self.sim.teleport(position);
        self.state = self.sim.state();
    }

    /// The heading of the last input the server consumed.
    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    /// Turn the body without moving it: a rider takes the horse's heading
    /// when it mounts.
    pub fn set_yaw(&mut self, yaw: f32) {
        self.yaw = yaw;
    }

    /// Keep the ground around the player up to date: chunks that have come
    /// into range are loaded, chunks that have gone out of it are dropped.
    pub fn refresh_ground(&mut self, world: &mut World) {
        let p = self.sim.state().position;
        let centre = (
            (p[0] / CHUNK_W as f32).floor() as i32,
            (p[2] / CHUNK_W as f32).floor() as i32,
        );
        for dz in -GROUND_RADIUS..=GROUND_RADIUS {
            for dx in -GROUND_RADIUS..=GROUND_RADIUS {
                let key = (centre.0 + dx, centre.1 + dz);
                if self.ground.contains(&key) {
                    continue;
                }
                let blocks = world.blocks(key.0, key.1);
                self.sim.set_chunk(key.0, key.1, Arc::clone(&blocks));
                self.blocks.insert(key, blocks);
                self.ground.insert(key);
            }
        }
        let keep = GROUND_KEEP;
        let stale: Vec<(i32, i32)> = self
            .ground
            .iter()
            .copied()
            .filter(|(cx, cz)| (cx - centre.0).abs() > keep || (cz - centre.1).abs() > keep)
            .collect();
        for key in stale {
            self.sim.remove_chunk(key.0, key.1);
            self.blocks.remove(&key);
            self.ground.remove(&key);
        }
    }

    /// An edit changed a chunk: every session standing near it gets the new
    /// ground, or the server would be simulating a world that no longer
    /// exists (D32).
    pub fn on_edit(&mut self, world: &mut World, cx: i32, cz: i32) {
        if !self.ground.contains(&(cx, cz)) {
            return;
        }
        let blocks = world.blocks(cx, cz);
        self.sim.set_chunk(cx, cz, Arc::clone(&blocks));
        self.blocks.insert((cx, cz), blocks);
    }

    pub fn published(&self, desync: f32) -> Published {
        let mut position = self.state.position;
        position[0] += desync;
        Published {
            seq: self.last_seq,
            position,
            velocity: self.state.velocity,
            grounded: self.state.grounded,
            mounted: self.mounted,
        }
    }

    pub fn last_seq(&self) -> Option<u64> {
        self.last_seq
    }

    #[cfg(test)]
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }

    #[cfg(test)]
    pub fn state(&self) -> PlayerState {
        self.state
    }
}

/// How long a session waits for its own clock to consume a batch.
pub const CONSUME_TIMEOUT: Duration = Duration::from_millis(400);

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::DEFAULT_SEED;

    fn input(seq: u64, forward: f32) -> InputMessage {
        InputMessage {
            seq,
            forward,
            strafe: 0.0,
            jump: false,
            sprint: false,
            yaw: 0.0,
        }
    }

    fn session() -> (Session, World) {
        let mut world = World::new(DEFAULT_SEED);
        let spawn = world.spawn();
        let spawn = [spawn[0] as f32, spawn[1] as f32, spawn[2] as f32];
        (Session::new(&mut world, spawn), world)
    }

    #[test]
    fn a_new_session_stands_on_the_ground() {
        let (mut s, mut world) = session();
        for _ in 0..180 {
            s.tick(&mut world);
        }
        assert!(s.state().grounded, "the player never landed");
    }

    #[test]
    fn an_input_moves_the_player_and_is_published_with_its_number() {
        let (mut s, mut world) = session();
        for _ in 0..120 {
            s.tick(&mut world);
        }
        let before = s.state().position;
        s.enqueue(&[input(1, 1.0)]);
        for _ in 0..60 {
            s.tick(&mut world);
        }
        let after = s.state().position;
        assert!(after[2] < before[2], "the player did not walk forward");
        assert_eq!(s.published(0.0).seq, Some(1));
    }

    #[test]
    fn an_input_the_server_has_already_taken_is_ignored() {
        // A retried request must not move the player twice.
        let (mut s, mut world) = session();
        for _ in 0..120 {
            s.tick(&mut world);
        }
        s.enqueue(&[input(1, 1.0)]);
        s.tick(&mut world);
        let after_one = s.state().position;
        // The same input arrives again, as a retry would.
        s.enqueue(&[input(1, 1.0)]);
        assert_eq!(s.queue_len(), 0, "the retry was queued again");
        for _ in 0..10 {
            s.tick(&mut world);
        }
        let after_retry = s.state().position;
        // The body still falls under gravity, but it does not walk again.
        assert!(
            (after_retry[2] - after_one[2]).abs() < 0.01,
            "the retry moved the player again: {} -> {}",
            after_one[2],
            after_retry[2]
        );
    }

    #[test]
    fn inputs_are_consumed_in_order_however_they_arrive() {
        let (mut s, mut world) = session();
        s.enqueue(&[input(3, 1.0), input(1, 1.0), input(2, 1.0)]);
        let mut seen = Vec::new();
        for _ in 0..3 {
            s.tick(&mut world);
            seen.push(s.last_seq().unwrap());
        }
        assert_eq!(seen, vec![1, 2, 3]);
    }

    #[test]
    fn a_body_with_no_input_still_falls() {
        let mut world = World::new(DEFAULT_SEED);
        let mut s = Session::new(&mut world, [8.5, 120.0, 8.5]);
        let before = s.state().position[1];
        for _ in 0..30 {
            s.tick(&mut world);
        }
        assert!(s.state().position[1] < before, "the body floated");
    }

    #[test]
    fn a_lie_is_published_as_a_position_and_not_simulated() {
        // `?desync=3` shifts what the server *publishes*, not what it
        // simulates: the proof that the client's correction is what moves it.
        let (mut s, mut world) = session();
        for _ in 0..120 {
            s.tick(&mut world);
        }
        let truth = s.state().position;
        let lie = s.published(3.0).position;
        assert!((lie[0] - truth[0] - 3.0).abs() < 1e-6);
        // And the simulation is unchanged.
        s.tick(&mut world);
        assert!((s.state().position[0] - truth[0]).abs() < 0.01);
    }

    #[test]
    fn an_edit_rebuilds_the_ground_under_the_player() {
        let (mut s, mut world) = session();
        for _ in 0..180 {
            s.tick(&mut world);
        }
        let p = s.state().position;
        let cx = (p[0] / 16.0).floor() as i32;
        let cz = (p[2] / 16.0).floor() as i32;
        let before = s.sim.collider_count();
        // Dig the ground out from under the player: the server must not keep
        // simulating a world that no longer exists.
        let ground = world.ground_height(p[0].floor() as i32, p[2].floor() as i32) as i32;
        world.apply_edit(p[0].floor() as i32, ground, p[2].floor() as i32, 0);
        s.on_edit(&mut world, cx, cz);
        assert_eq!(s.sim.collider_count(), before);
        for _ in 0..60 {
            s.tick(&mut world);
        }
        assert!(
            s.state().position[1] < p[1] - 0.5,
            "the player is still standing on ground that was dug away"
        );
    }

    #[test]
    fn the_ground_follows_the_player_and_drops_what_is_far_away() {
        let (mut s, mut world) = session();
        for _ in 0..60 {
            s.tick(&mut world);
        }
        let before = s.ground.len();
        assert!(before > 0, "no ground was loaded at all");
        // Teleport far away: the old ground goes and the new ground arrives.
        s.sim.teleport([400.0, 120.0, 400.0]);
        s.refresh_ground(&mut world);
        assert!(s
            .ground
            .iter()
            .all(|(cx, cz)| (*cx - 25).abs() <= GROUND_KEEP && (*cz - 25).abs() <= GROUND_KEEP));
    }

    #[test]
    fn a_session_can_mount_and_dismount_and_says_which() {
        let (mut s, mut world) = session();
        for _ in 0..180 {
            s.tick(&mut world);
        }
        assert_eq!(s.published(0.0).mounted, None);
        s.set_mounted(Some(0));
        assert_eq!(s.published(0.0).mounted, Some(0));
        assert!(s.sim.mounted(), "the body is not a horse");
        s.set_mounted(None);
        assert_eq!(s.published(0.0).mounted, None);
        assert!(!s.sim.mounted());
    }

    #[test]
    fn a_mounted_session_rides_faster_than_it_walks() {
        // The middle of the town's street: flat ground, so the difference
        // measured is the horse's speed and not the country's relief.
        let mut world = World::new(DEFAULT_SEED);
        let mut s = Session::new(&mut world, [34.5, 65.0, 50.5]);
        for _ in 0..180 {
            s.tick(&mut world);
        }
        s.set_mounted(Some(0));
        for _ in 0..120 {
            s.tick(&mut world);
        }
        let before = s.state().position;
        // One input a tick, as a client sends them.
        let batch: Vec<InputMessage> = (1..=60).map(|seq| input(seq, 1.0)).collect();
        s.enqueue(&batch);
        for _ in 0..60 {
            s.tick(&mut world);
        }
        let after = s.state().position;
        let moved = (after[2] - before[2]).abs();
        assert!(
            moved > 4.5,
            "the mounted session moved {moved} blocks in a second, which is a walk"
        );
    }
}
