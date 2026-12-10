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
use westworld_core::{is_solid, items, BlockId, CHUNK_W};
use westworld_sim::{PlayerInput, PlayerState, Sim, Survival};
use westworld_world::World;

use crate::inventory::Inventory;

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
    /// Hunger, thirst, stamina: the server owns them (D30's rule applied
    /// to a body's needs). The client draws what they publish.
    survival: Survival,
    /// Where a dead body is put back: the spawn this session started at.
    spawn: [f32; 3],
    /// Multiplies every drain. 0.0 is the `--no-survival` control.
    survival_scale: f32,
    /// The weather's pressure on thirst (D59): 1.0 in fair weather, the
    /// storm's [`crate::climate::STORM_THIRST_MULTIPLIER`] while the dust
    /// blows. The server owns it; the client draws it.
    weather_thirst: f32,
    /// What this body carries. The server owns the pack (D30): the client
    /// asks and is told, and decides nothing.
    inventory: Inventory,
    /// The player id this session answers to, when the join carried one
    /// (Phase 2, F1): the token the browser keeps between visits, and the
    /// key the server's book uses to remember the pack across restarts.
    /// `None` is the ephemeral session — the pack dies with it.
    player: Option<String>,
}

impl Session {
    pub fn new(world: &mut World, spawn: [f32; 3], survival_scale: f32) -> Self {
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
            survival: Survival::new(),
            spawn,
            survival_scale,
            weather_thirst: 1.0,
            inventory: Inventory::new(),
            player: None,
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
    pub fn tick(&mut self, world: &mut World, sun: f32, storm: f32) {
        let mut input = match self.queue.pop_front() {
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
        // A body with no stamina in it walks, whatever the keys say: the
        // sprint is gated here, on the server's own stats, so the client
        // cannot out-sprint the body by predicting kindly. The control
        // (--no-survival) is the exception: its meters never run, so the
        // sprint is never gated, and a proof that measures the sprint
        // measures the movement and not the meter.
        if input.sprint && self.survival_scale > 0.0 && !self.survival.can_sprint() {
            input.sprint = false;
        }
        self.state = self.sim.step(&input);
        self.refresh_ground(world);
        // The body's needs, on the server's clock. A death puts the body
        // back at its spawn with the meters reset: that reset *is* the
        // respawn, and the counter is the proof it happened.
        let moving = input.forward.abs() > 0.01 || input.strafe.abs() > 0.01;
        // The sky's hold on this body (D59): the sun raises the core
        // temperature, shade and the night give it back. The server owns the
        // number — the clock's hour, the shade over the head, the weather —
        // and the client draws it.
        let exposure = self.sky_exposure(world, sun, storm);
        if self.survival.step(
            westworld_sim::TICK,
            input.sprint,
            moving,
            self.survival_scale,
            exposure,
            self.weather_thirst,
        ) {
            self.sim.teleport(self.spawn);
            self.state = self.sim.state();
        }
    }

    /// The weather's pressure on thirst (D59): 1.0 in fair weather, the
    /// storm's multiplier while the dust blows. The server owns it.
    pub fn set_weather_thirst(&mut self, weather_thirst: f32) {
        self.weather_thirst = weather_thirst;
    }

    /// The sky's hold on this body, 0.0 to 1.0 (D59): the sun's share of
    /// the hour, times the shade over the body's head, times the weather.
    /// The server owns all three — the clock, the world's own blocks, the
    /// storm schedule — and the client computes nothing.
    ///
    /// `sun` is the sun's share of the hour: 0.0 at night, rising to 1.0 at
    /// noon and back. `storm` is the dust storm's share: 0.0 in fair
    /// weather, [`crate::climate::STORM_EXPOSURE`] while the storm blows.
    /// Shade is measured here, from the world's own blocks: a solid block
    /// over the head is shade, and open sky is not.
    pub fn sky_exposure(&self, world: &mut World, sun: f32, storm: f32) -> f32 {
        let shade = if self.shaded(world) {
            crate::climate::SHADE_EXPOSURE
        } else {
            1.0
        };
        (sun * shade * storm).clamp(0.0, 1.0)
    }

    /// Is there a solid block over this body's head? The world's own block
    /// table is the authority on what is solid (D24): a roof shades, an
    /// overhang shades, open sky does not.
    fn shaded(&self, world: &mut World) -> bool {
        let p = self.sim.state().position;
        let x = p[0].floor() as i32;
        let z = p[2].floor() as i32;
        let head = p[1] as i32 + 2;
        for y in head..head + 4 {
            if is_solid(world.block_at(x, y, z)) {
                return true;
            }
        }
        false
    }

    /// This session's survival stats, as the server owns them.
    pub fn survival(&self) -> &Survival {
        &self.survival
    }

    /// Drink: the server has already checked there is water in reach.
    pub fn drink(&mut self) {
        self.survival.drink();
    }

    /// This body's pack, as the server owns it.
    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    /// This body's pack, mutably: the swing puts the meat in it, and only
    /// the server decides (D30).
    pub fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.inventory
    }

    /// The player id this session answers to, if the join carried one
    /// (Phase 2, F1). The book's key: `None` is the ephemeral session.
    pub fn player(&self) -> Option<&str> {
        self.player.as_deref()
    }

    /// Put the player's name on the session. The server decides the name is
    /// the server's to keep: the id came from the join, and the book only
    /// ever holds ids the server has seen (Phase 2, F1).
    pub fn set_player(&mut self, id: String) {
        self.player = Some(id);
    }

    /// Eat one of an item: the pack gives up one, the hunger bar takes the
    /// item's food value. Returns the hunger bar after the meal, or `None`
    /// when the pack holds nothing of that item — the server has already
    /// checked, and a client cannot eat what it does not carry.
    pub fn eat(&mut self, id: westworld_core::ItemId) -> Option<f32> {
        let def = items().iter().find(|i| i.id == id)?;
        if !def.is_food() {
            return None;
        }
        self.inventory.take(id)?;
        // A meal is worth the item's food value, and no more: the bar is
        // capped at full, and eating past full is wasting meat.
        self.survival.hunger = (self.survival.hunger + def.food).min(1.0);
        Some(self.survival.hunger)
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
        (Session::new(&mut world, spawn, 1.0), world)
    }

    #[test]
    fn a_new_session_stands_on_the_ground() {
        let (mut s, mut world) = session();
        for _ in 0..180 {
            s.tick(&mut world, 0.0, 1.0);
        }
        assert!(s.state().grounded, "the player never landed");
    }

    #[test]
    fn an_input_moves_the_player_and_is_published_with_its_number() {
        let (mut s, mut world) = session();
        for _ in 0..120 {
            s.tick(&mut world, 0.0, 1.0);
        }
        let before = s.state().position;
        s.enqueue(&[input(1, 1.0)]);
        for _ in 0..60 {
            s.tick(&mut world, 0.0, 1.0);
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
            s.tick(&mut world, 0.0, 1.0);
        }
        s.enqueue(&[input(1, 1.0)]);
        s.tick(&mut world, 0.0, 1.0);
        let after_one = s.state().position;
        // The same input arrives again, as a retry would.
        s.enqueue(&[input(1, 1.0)]);
        assert_eq!(s.queue_len(), 0, "the retry was queued again");
        for _ in 0..10 {
            s.tick(&mut world, 0.0, 1.0);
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
            s.tick(&mut world, 0.0, 1.0);
            seen.push(s.last_seq().unwrap());
        }
        assert_eq!(seen, vec![1, 2, 3]);
    }

    #[test]
    fn a_body_with_no_input_still_falls() {
        let mut world = World::new(DEFAULT_SEED);
        let mut s = Session::new(&mut world, [8.5, 120.0, 8.5], 1.0);
        let before = s.state().position[1];
        for _ in 0..30 {
            s.tick(&mut world, 0.0, 1.0);
        }
        assert!(s.state().position[1] < before, "the body floated");
    }

    #[test]
    fn a_lie_is_published_as_a_position_and_not_simulated() {
        // `?desync=3` shifts what the server *publishes*, not what it
        // simulates: the proof that the client's correction is what moves it.
        let (mut s, mut world) = session();
        for _ in 0..120 {
            s.tick(&mut world, 0.0, 1.0);
        }
        let truth = s.state().position;
        let lie = s.published(3.0).position;
        assert!((lie[0] - truth[0] - 3.0).abs() < 1e-6);
        // And the simulation is unchanged.
        s.tick(&mut world, 0.0, 1.0);
        assert!((s.state().position[0] - truth[0]).abs() < 0.01);
    }

    #[test]
    fn an_edit_rebuilds_the_ground_under_the_player() {
        let (mut s, mut world) = session();
        for _ in 0..180 {
            s.tick(&mut world, 0.0, 1.0);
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
            s.tick(&mut world, 0.0, 1.0);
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
            s.tick(&mut world, 0.0, 1.0);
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
            s.tick(&mut world, 0.0, 1.0);
        }
        assert_eq!(s.published(0.0).mounted, None);
        s.set_mounted(Some(0));
        assert_eq!(s.published(0.0).mounted, Some(0));
        assert!(s.sim.mounted(), "the body is not a horse");
        s.set_mounted(None);
        assert_eq!(s.published(0.0).mounted, None);
        assert!(!s.sim.mounted());
    }

    fn session_at_scale(scale: f32) -> (Session, World) {
        let mut world = World::new(DEFAULT_SEED);
        let spawn = world.spawn();
        let spawn = [spawn[0] as f32, spawn[1] as f32, spawn[2] as f32];
        (Session::new(&mut world, spawn, scale), world)
    }

    #[test]
    fn the_meters_run_on_the_server_and_the_control_runs_them_not_at_all() {
        // The same body, two servers: one with the curves running, one with
        // the --no-survival control. Identical inputs; only the stats differ.
        let (mut hungry, mut world) = session_at_scale(100.0);
        let (mut full, mut world2) = session_at_scale(0.0);
        for _ in 0..600 {
            // Ten seconds of server clock, ten seconds apart in the control's
            // terms: the scale is what makes the difference measurable.
            hungry.tick(&mut world, 0.0, 1.0);
            full.tick(&mut world2, 0.0, 1.0);
        }
        assert!(
            hungry.survival().thirst < full.survival().thirst,
            "the control's thirst moved: {}",
            full.survival().thirst
        );
        assert_eq!((full.survival().hunger, full.survival().thirst), (1.0, 1.0));
    }

    #[test]
    fn sprinting_spends_stamina_and_a_body_with_no_stamina_walks() {
        // Scale 10: the stamina bar empties in six tenths of a second of
        // server clock, while thirst — three times sharper while sprinting —
        // still has twenty seconds of sprinting in it. The body must not die
        // in this test: a death teleports the body home, and the measurement
        // below is a distance.
        let (mut s, mut world) = session_at_scale(10.0);
        for _ in 0..120 {
            s.tick(&mut world, 0.0, 1.0);
        }
        // Ten seconds of sprinting at scale 10 is a hundred seconds of it —
        // the bar is long gone.
        let batch: Vec<InputMessage> = (1..=600)
            .map(|seq| InputMessage {
                seq,
                forward: 1.0,
                strafe: 0.0,
                jump: false,
                sprint: true,
                yaw: 0.0,
            })
            .collect();
        s.enqueue(&batch);
        for _ in 0..600 {
            s.tick(&mut world, 0.0, 1.0);
        }
        assert!(
            !s.survival().can_sprint(),
            "stamina is {} after ten seconds of sprinting",
            s.survival().stamina
        );
        // And the gated sprint is measurably slower than the ungated one:
        // the same second of `W` covers a walk, not a sprint.
        let before = s.state().position;
        let batch: Vec<InputMessage> = (601..=660)
            .map(|seq| InputMessage {
                seq,
                forward: 1.0,
                strafe: 0.0,
                jump: false,
                sprint: true,
                yaw: 0.0,
            })
            .collect();
        s.enqueue(&batch);
        for _ in 0..60 {
            s.tick(&mut world, 0.0, 1.0);
        }
        let moved = (s.state().position[2] - before[2]).abs();
        assert!(
            moved < westworld_sim::SPRINT_SPEED,
            "the gated body sprinted {moved} blocks in a second"
        );
    }

    #[test]
    fn neglect_kills_on_the_server_clock_and_the_body_is_back_at_its_spawn() {
        let mut world = World::new(DEFAULT_SEED);
        let spawn = world.spawn();
        let spawn = [spawn[0] as f32, spawn[1] as f32, spawn[2] as f32];
        // A scale fast enough that the whole story — thirst empties, the
        // grace runs out, the body dies — happens in a few seconds of test.
        let mut s = Session::new(&mut world, spawn, 1000.0);
        let mut died_at = None;
        for i in 0..600 {
            s.tick(&mut world, 0.0, 1.0);
            if s.survival().deaths >= 1 && died_at.is_none() {
                died_at = Some(i);
                break;
            }
        }
        assert!(died_at.is_some(), "the body never died of neglect");
        // A death resets the meters — the respawn — and the body stands
        // where it started.
        assert_eq!(
            (s.survival().hunger, s.survival().thirst),
            (1.0, 1.0),
            "the respawn did not feed the body"
        );
        let p = s.state().position;
        assert!(
            (p[0] - spawn[0]).abs() < 1.0 && (p[2] - spawn[2]).abs() < 1.0,
            "the dead body is at {p:?}, not its spawn {spawn:?}"
        );
    }

    #[test]
    fn drinking_puts_the_thirst_back() {
        let (mut s, mut world) = session_at_scale(1000.0);
        for _ in 0..120 {
            s.tick(&mut world, 0.0, 1.0);
        }
        let before = s.survival().thirst;
        assert!(before < 1.0);
        s.drink();
        assert!(
            s.survival().thirst > before,
            "drinking did not help: {} -> {}",
            before,
            s.survival().thirst
        );
    }

    #[test]
    fn a_mounted_session_rides_faster_than_it_walks() {
        // The middle of the town's street: flat ground, so the difference
        // measured is the horse's speed and not the country's relief.
        let mut world = World::new(DEFAULT_SEED);
        let mut s = Session::new(&mut world, [34.5, 65.0, 50.5], 1.0);
        for _ in 0..180 {
            s.tick(&mut world, 0.0, 1.0);
        }
        s.set_mounted(Some(0));
        for _ in 0..120 {
            s.tick(&mut world, 0.0, 1.0);
        }
        let before = s.state().position;
        // One input a tick, as a client sends them.
        let batch: Vec<InputMessage> = (1..=60).map(|seq| input(seq, 1.0)).collect();
        s.enqueue(&batch);
        for _ in 0..60 {
            s.tick(&mut world, 0.0, 1.0);
        }
        let after = s.state().position;
        let moved = (after[2] - before[2]).abs();
        assert!(
            moved > 4.5,
            "the mounted session moved {moved} blocks in a second, which is a walk"
        );
    }

    /// Clear the four cells over a body's head, so "open sky" is a fact the
    /// test establishes rather than a property of wherever the spawn
    /// happened to be.
    fn open_the_sky(world: &mut World, s: &Session) {
        let p = s.state().position;
        let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
        let head = p[1] as i32 + 2;
        for y in head..head + 4 {
            world.apply_edit(x, y, z, 0);
        }
    }

    /// Roof the head with a plank: a solid block over the head is shade, and
    /// the world's own block table is what says a plank is solid (D24).
    fn roof_the_head(world: &mut World, s: &Session) {
        let p = s.state().position;
        let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
        let head = p[1] as i32 + 2;
        world.apply_edit(x, head + 1, z, 12);
    }

    #[test]
    fn the_open_sky_heats_a_body_and_a_roof_shades_it() {
        // D59: the sun's hold on a body is measured from the world's own
        // blocks. Two bodies, the same sun, the same weather; one stands in
        // the open and one under a roof.
        let (mut open, mut open_world) = session_at_scale(100.0);
        let (mut shaded, mut shaded_world) = session_at_scale(100.0);
        for _ in 0..120 {
            open.tick(&mut open_world, 0.0, 1.0);
            shaded.tick(&mut shaded_world, 0.0, 1.0);
        }
        open_the_sky(&mut open_world, &open);
        roof_the_head(&mut shaded_world, &shaded);
        // Noon, fair weather: the sun's share is 1.0.
        for _ in 0..300 {
            open.tick(&mut open_world, 1.0, 1.0);
            shaded.tick(&mut shaded_world, 1.0, 1.0);
        }
        assert!(
            open.survival().heat > westworld_sim::HEAT_THRESHOLD,
            "five seconds of noon in the open left heat at {}",
            open.survival().heat
        );
        assert!(
            shaded.survival().heat < open.survival().heat / 2.0,
            "the roof did not shade the body: {} against {}",
            shaded.survival().heat,
            open.survival().heat
        );
        // And the shade is not nothing: it is the reflected light the body
        // still feels, so a shaded body in the noon sun is warmer than a
        // body at night.
        assert!(
            shaded.survival().heat > 0.0,
            "shade was measured as no sun at all"
        );
    }

    #[test]
    fn the_storm_takes_the_sun_away() {
        // D59: dust blocks the sun. The same body, the same hour, fair
        // weather against the storm's share of the exposure.
        let (mut fair, mut fair_world) = session_at_scale(100.0);
        let (mut storming, mut storming_world) = session_at_scale(100.0);
        for _ in 0..120 {
            fair.tick(&mut fair_world, 0.0, 1.0);
            storming.tick(&mut storming_world, 0.0, 1.0);
        }
        open_the_sky(&mut fair_world, &fair);
        open_the_sky(&mut storming_world, &storming);
        for _ in 0..300 {
            fair.tick(&mut fair_world, 1.0, 1.0);
            storming.tick(&mut storming_world, 1.0, crate::climate::STORM_EXPOSURE);
        }
        assert!(
            storming.survival().heat < fair.survival().heat,
            "the storm did not block the sun: {} against {}",
            storming.survival().heat,
            fair.survival().heat
        );
    }

    #[test]
    fn the_weathers_pressure_on_thirst_is_the_servers() {
        // D59: the storm's dry air runs a body's thirst faster, and the
        // server is what sets it. Two identical bodies, both at night so
        // that heat's own pressure is off both of them; only the weather
        // differs.
        let (mut fair, mut fair_world) = session_at_scale(100.0);
        let (mut storming, mut storming_world) = session_at_scale(100.0);
        for _ in 0..120 {
            fair.tick(&mut fair_world, 0.0, 1.0);
            storming.tick(&mut storming_world, 0.0, 1.0);
        }
        storming.set_weather_thirst(crate::climate::STORM_THIRST_MULTIPLIER);
        for _ in 0..120 {
            fair.tick(&mut fair_world, 0.0, 1.0);
            storming.tick(&mut storming_world, 0.0, 1.0);
        }
        assert_eq!(fair.survival().heat, 0.0, "the night heated a body");
        assert_eq!(storming.survival().heat, 0.0, "the night heated a body");
        assert!(
            storming.survival().thirst < fair.survival().thirst,
            "the storm's dry air did not dry the body: {} against {}",
            storming.survival().thirst,
            fair.survival().thirst
        );
    }

    #[test]
    fn the_no_survival_control_keeps_a_body_cool_in_full_sun() {
        // D38: --no-survival is the control for every proof that measures
        // these stats, and heat is one of them. Noon, open sky, scale 0.
        let (mut s, mut world) = session_at_scale(0.0);
        for _ in 0..120 {
            s.tick(&mut world, 0.0, 1.0);
        }
        open_the_sky(&mut world, &s);
        for _ in 0..600 {
            s.tick(&mut world, 1.0, 1.0);
        }
        assert_eq!(s.survival().heat, 0.0, "the control's body was heated");
        assert_eq!(s.survival().thirst, 1.0, "the control's body was dried");
    }
}
