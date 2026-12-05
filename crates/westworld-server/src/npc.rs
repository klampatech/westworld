//! The townsman: one NPC who walks a daily schedule (D49).
//!
//! He is **not** a scripted animation. He is a body — the same
//! `westworld-sim` capsule the player and the horse use — and the server
//! drives it by feeding it an input every tick, exactly as a client drives
//! the player's body. So he cannot walk through a wall, he stops at the foot
//! of a step, and he falls if the ground goes from under him: those are the
//! simulation's rules, not a special case written twice.
//!
//! Three things are his own:
//!
//! - **a schedule** — a list of stops keyed to the hour of the world's clock,
//!   each one the doorstep of a building the town already has (D46);
//! - **a path** — found by a breadth-first search over the cells a body can
//!   actually stand in, so a route is never drawn through a wall and then
//!   argued about, and never through a horse standing in the street;
//! - **a gait** — distance over stride, like the horse's (D47), so he stands
//!   still when he stops instead of marching on the spot.
//!
//! He is owned by the server (D30's rule, applied a third time): the client
//! draws what the server publishes and decides nothing about where he is or
//! where he is going. His day is a **fixed list of stops** (D49) read against
//! a clock that is **only a number** (D50).

use std::collections::{HashSet, VecDeque};

use serde::Serialize;
use westworld_core::is_solid;
use westworld_sim::horse::{HORSE_END_RADIUS, HORSE_HALF_LENGTH};
use westworld_sim::player::PLAYER_RADIUS;
use westworld_sim::{PlayerInput, TICK};
use westworld_world::town::{Side, PAD_X0, PAD_X1, PAD_Z0, PAD_Z1};
use westworld_world::World;

use crate::clock::Clock;
use crate::session::{InputMessage, Session};

/// How fast the townsman walks, as a fraction of a player's walk. A man
/// going about his day is not sprinting to the saloon.
pub const NPC_SPEED_SCALE: f32 = 0.62;

/// How close to a waypoint he must be before he starts for the next one.
/// Small enough that he ends on the cell he was sent to, big enough that a
/// body with a radius does not orbit it forever.
pub const WAYPOINT_REACH: f32 = 0.22;

/// How fast his heading may turn, in radians a second. Without this the
/// simulation would point him at the next cell instantly, because a walking
/// body's velocity is set outright — and a figure that snaps round corners
/// reads as a machine.
pub const TURN_RATE: f32 = 5.0;

/// How many ticks he may make no progress before the server looks for
/// another route. A townsman who is stuck against a crate is a bug, and a
/// bug that waits forever is a bug nobody finds.
pub const STUCK_TICKS: usize = 180;

/// The most cells a path may be, so a search that finds nothing cannot run
/// away with the server.
pub const MAX_PATH: usize = 4096;

/// How close to a horse's middle the townsman will plan a step.
///
/// A horse is **not** a block: it is a body the server owns, so the search
/// over blocks cannot see it, and a route drawn straight across the street
/// walks the man through the horse tied at the rail. The radius is the
/// horse's own reach along its heading — `HORSE_HALF_LENGTH` plus the end
/// capsule's radius — plus the townsman's own radius, so the two bodies
/// never overlap. It is a **circle** and not the horse's real rectangle
/// because a horse can be turned to any heading and a circle is right for
/// all of them; being a little too careful costs a few extra steps and
/// never a walk through a horse.
pub const HORSE_CLEARANCE: f32 = HORSE_HALF_LENGTH + HORSE_END_RADIUS + PLAYER_RADIUS;

/// One stop of the day: an hour, and the building whose doorstep he goes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    /// The hour of the day this stop begins, in `0..24`.
    pub hour: f32,
    /// The building whose doorstep he stands on.
    pub building: &'static str,
}

/// The schedule. It visits **every building the town has**, once, and comes
/// home twice: a man who calls on nine buildings and goes home is a man with
/// a day, and a schedule that leaves a building out is a schedule nobody
/// checked against the town.
pub const SCHEDULE: [Stop; 10] = [
    Stop {
        hour: 6.0,
        building: "hotel",
    },
    Stop {
        hour: 8.0,
        building: "general store",
    },
    Stop {
        hour: 10.0,
        building: "bank",
    },
    Stop {
        hour: 12.0,
        building: "saloon",
    },
    Stop {
        hour: 14.0,
        building: "livery",
    },
    Stop {
        hour: 16.0,
        building: "sheriff",
    },
    Stop {
        hour: 17.0,
        building: "undertaker",
    },
    Stop {
        hour: 18.0,
        building: "telegraph office",
    },
    Stop {
        hour: 19.0,
        building: "church",
    },
    Stop {
        hour: 22.0,
        building: "hotel",
    },
];

/// What the server publishes about the townsman.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PublishedNpc {
    pub id: u32,
    /// The feet.
    pub position: [f32; 3],
    pub yaw: f32,
    pub velocity: [f32; 3],
    /// How far he has walked, which is what his gait is made of.
    pub distance: f32,
    /// The name of the building he is at, or walking to.
    pub stop: &'static str,
    /// Is he walking?
    pub walking: bool,
    /// The hour his current stop began.
    pub hour: f32,
}

/// The townsman.
pub struct Npc {
    session: Session,
    /// The cells he has still to walk through, nearest first.
    path: VecDeque<[i32; 3]>,
    /// The index into `SCHEDULE` he is at or going to.
    stop: usize,
    /// The heading the server is turning him toward.
    target_yaw: f32,
    /// How far he has walked.
    distance: f32,
    /// The last position he made progress from, and how long he has been
    /// stuck against it.
    stuck_ticks: usize,
    last_progress: [f32; 3],
    /// How many times the server has had to find him another route.
    replans: usize,
    /// The number of the last input the server fed his body. It only has to
    /// go up — the session ignores an input it has already taken — so it is
    /// a plain counter and not anything clever.
    seq: u64,
}

impl Npc {
    /// The index of the stop the clock says he should be at: the last stop
    /// whose hour has come, and the last stop of the day when the hour is
    /// before the first one — a man does not vanish at midnight, he stays
    /// where he was until his morning stop.
    pub fn stop_for(hour: f32) -> usize {
        let mut index = SCHEDULE.len() - 1;
        for (i, stop) in SCHEDULE.iter().enumerate() {
            if stop.hour <= hour {
                index = i;
            }
        }
        index
    }

    /// The townsman of this country. `None` when the NPC is switched off
    /// (`--no-npc`, the negative control) or when the country has no town
    /// to walk about in: a man with nowhere to go is not an NPC.
    pub fn spawn(
        world: &mut World,
        enabled: bool,
        clock: &Clock,
        avoid: &[[f32; 3]],
    ) -> Option<Self> {
        if !enabled {
            return None;
        }
        let plan = world.town()?.clone();
        let start = Self::stop_for(clock.hour());
        let doorstep = plan
            .buildings
            .iter()
            .find(|b| b.name == SCHEDULE[start].building)?;
        let (x, y, z) = doorstep.doorstep();
        let position = [x as f32 + 0.5, y as f32, z as f32 + 0.5];
        // Scale 0.0: the townsman does not hunger, thirst or tire. He is
        // the proof that the schedule pattern works, not a body with needs,
        // and a death-teleport in his day would break it.
        let mut session = Session::new(world, position, 0.0);
        session.sim.set_speed_scale(NPC_SPEED_SCALE);
        session.set_yaw(Self::facing(&doorstep.side));
        let mut npc = Self {
            session,
            path: VecDeque::new(),
            stop: start,
            target_yaw: Self::facing(&doorstep.side),
            distance: 0.0,
            stuck_ticks: 0,
            last_progress: position,
            replans: 0,
            seq: 0,
        };
        // A body dropped on a doorstep is dropped from a height; let it land
        // before anything reads where it is.
        for _ in 0..60 {
            npc.tick(world, clock, avoid);
        }
        npc.distance = 0.0;
        npc.last_progress = npc.position();
        Some(npc)
    }

    /// The heading that looks out of a building, into the street.
    fn facing(side: &Side) -> f32 {
        // `forward_vector(yaw) = [-sin, -cos]`, so a heading of `+x` is
        // `-PI/2` and a heading of `-x` is `+PI/2`.
        match side {
            Side::West => -std::f32::consts::FRAC_PI_2,
            Side::East => std::f32::consts::FRAC_PI_2,
        }
    }

    /// Where his feet are.
    pub fn position(&self) -> [f32; 3] {
        self.session.published(0.0).position
    }

    /// Is he walking?
    pub fn walking(&self) -> bool {
        !self.path.is_empty()
    }

    /// How many times the server has had to find him another route.
    #[cfg(test)]
    pub fn replans(&self) -> usize {
        self.replans
    }

    /// How far he has walked.
    #[cfg(test)]
    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// What the server publishes about him.
    pub fn published(&self) -> PublishedNpc {
        let state = self.session.published(0.0);
        PublishedNpc {
            id: 0,
            position: state.position,
            yaw: self.session.yaw(),
            velocity: state.velocity,
            distance: self.distance,
            stop: SCHEDULE[self.stop].building,
            walking: self.walking(),
            hour: SCHEDULE[self.stop].hour,
        }
    }

    /// Advance one tick: read the clock, walk the path, feed the body.
    ///
    /// `avoid` is where the horses are, so a route is planned round them
    /// (see `HORSE_CLEARANCE`). The server owns both, so it is the one place
    /// that can say.
    pub fn tick(&mut self, world: &mut World, clock: &Clock, avoid: &[[f32; 3]]) {
        let wanted = Self::stop_for(clock.hour());
        if wanted != self.stop {
            self.stop = wanted;
            self.replan(world, avoid);
        }

        let position = self.position();
        let mut input = PlayerInput {
            yaw: self.session.yaw(),
            ..Default::default()
        };

        if let Some(cell) = self.path.front().copied() {
            let target = [cell[0] as f32 + 0.5, cell[1] as f32, cell[2] as f32 + 0.5];
            let dx = target[0] - position[0];
            let dz = target[2] - position[2];
            let flat = (dx * dx + dz * dz).sqrt();
            if flat < WAYPOINT_REACH {
                self.path.pop_front();
            } else {
                self.target_yaw = (-dx).atan2(-dz);
                input.forward = 1.0;
            }
        } else {
            // At his stop: look out into the street.
            self.target_yaw = Self::facing_at(world, self.stop);
        }

        // Turn toward the target heading at a bounded rate, so he rounds a
        // corner instead of snapping round it.
        let yaw = self.session.yaw();
        let mut delta = self.target_yaw - yaw;
        while delta > std::f32::consts::PI {
            delta -= std::f32::consts::TAU;
        }
        while delta < -std::f32::consts::PI {
            delta += std::f32::consts::TAU;
        }
        let step = TURN_RATE * TICK;
        let turned = yaw + delta.clamp(-step, step);
        self.session.set_yaw(turned);
        input.yaw = turned;

        let seq = self.next_seq();
        self.session.enqueue(&[InputMessage {
            seq,
            forward: input.forward,
            strafe: 0.0,
            jump: false,
            sprint: false,
            yaw: input.yaw,
        }]);
        let before = position;
        self.session.tick(world, 0.0, 1.0);
        let after = self.position();
        let moved = ((after[0] - before[0]).powi(2) + (after[2] - before[2]).powi(2)).sqrt();
        self.distance += moved;

        // Stuck: he has a waypoint and is not getting closer to it.
        if self.path.front().is_some() {
            let progress = ((after[0] - self.last_progress[0]).powi(2)
                + (after[2] - self.last_progress[2]).powi(2))
            .sqrt();
            if progress > 0.25 {
                self.last_progress = after;
                self.stuck_ticks = 0;
            } else {
                self.stuck_ticks += 1;
                if self.stuck_ticks > STUCK_TICKS {
                    self.replans += 1;
                    self.stuck_ticks = 0;
                    self.last_progress = after;
                    self.replan(world, avoid);
                }
            }
        } else {
            self.stuck_ticks = 0;
            self.last_progress = after;
        }
    }

    /// The next input number. It has to go up every tick, including the
    /// ticks where he is standing still: the session ignores an input it has
    /// already taken, so a number that stood still while he stood still
    /// would leave him unable to walk again afterwards.
    fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    /// The heading he stands at when he is at a stop: out of the building he
    /// is standing at, into the street.
    fn facing_at(world: &mut World, stop: usize) -> f32 {
        let name = SCHEDULE[stop].building;
        world
            .town()
            .and_then(|plan| plan.buildings.iter().find(|b| b.name == name))
            .map(|b| Self::facing(&b.side))
            .unwrap_or(0.0)
    }

    /// Find a route to the current stop's doorstep and start walking it.
    fn replan(&mut self, world: &mut World, avoid: &[[f32; 3]]) {
        let Some(plan) = world.town().cloned() else {
            self.path.clear();
            return;
        };
        let Some(building) = plan
            .buildings
            .iter()
            .find(|b| b.name == SCHEDULE[self.stop].building)
        else {
            self.path.clear();
            return;
        };
        let (gx, gy, gz) = building.doorstep();
        let goal = [gx, gy, gz];
        let position = self.position();
        let start = [
            position[0].floor() as i32,
            position[1].round() as i32,
            position[2].floor() as i32,
        ];
        self.path = plan_route(world, start, goal, avoid).into();
        if self.path.front() == Some(&start) {
            self.path.pop_front();
        }
        self.stuck_ticks = 0;
        self.last_progress = position;
    }
}

/// The y of the feet of a body standing in this column, if a body can stand
/// there at all: something solid under the feet and two blocks of air above.
/// `near` is the height the walker is at, so a search does not climb a wall
/// looking for a ledge forty blocks up.
fn standable(world: &mut World, x: i32, z: i32, near: i32) -> Option<i32> {
    for y in [near, near + 1, near - 1] {
        if y < 1 {
            continue;
        }
        if is_solid(world.block_at(x, y - 1, z))
            && !is_solid(world.block_at(x, y, z))
            && !is_solid(world.block_at(x, y + 1, z))
        {
            return Some(y);
        }
    }
    None
}

/// Is this column one the townsman must keep out of because a horse is
/// standing there? The cell's centre is measured against the horse's middle,
/// so a horse parked between two cells blocks both.
fn horse_in_the_way(x: i32, z: i32, avoid: &[[f32; 3]]) -> bool {
    let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
    avoid.iter().any(|horse| {
        let (dx, dz) = (cx - horse[0], cz - horse[2]);
        dx * dx + dz * dz < HORSE_CLEARANCE * HORSE_CLEARANCE
    })
}

/// What a search found: the route to the goal if there is one, and the route
/// to the closest cell it reached if there is not.
struct Search {
    /// The route that ends exactly on the goal.
    exact: Option<Vec<[i32; 3]>>,
    /// The route to the reached cell nearest the goal. Always present, and
    /// `[start]` when the walker is already the closest he can get.
    closest: Vec<[i32; 3]>,
}

/// A breadth-first search over the cells a body can stand in, from `start`
/// to `goal`. Four neighbours, no diagonals: a diagonal step between two
/// solid corners is a step through a wall for a body with a radius.
///
/// `avoid` is the horses. Their columns are not standable, so he walks round
/// a horse tied at the rail instead of through it. The cell he is **standing
/// in** is exempt, because a horse ridden onto him must not make him
/// unpathable — he has to be able to leave.
///
/// The search is bounded to the town's pad and a margin, because the
/// townsman never leaves town and an unbounded search over a country is a
/// search that can take the server with it.
fn search(world: &mut World, start: [i32; 3], goal: [i32; 3], avoid: &[[f32; 3]]) -> Search {
    let margin = 2;
    let (x0, x1) = (PAD_X0 - margin, PAD_X1 + margin);
    let (z0, z1) = (PAD_Z0 - margin, PAD_Z1 + margin);
    if start[0] < x0 || start[0] > x1 || start[2] < z0 || start[2] > z1 {
        return Search {
            exact: None,
            closest: vec![start],
        };
    }

    let route_to = |end: [i32; 3], came_from: &std::collections::HashMap<[i32; 3], [i32; 3]>| {
        let mut path = vec![end];
        let mut at = end;
        while at != start {
            match came_from.get(&at) {
                Some(previous) => at = *previous,
                None => break,
            }
            path.push(at);
        }
        path.reverse();
        path
    };

    let mut came_from: std::collections::HashMap<[i32; 3], [i32; 3]> =
        std::collections::HashMap::new();
    let mut queue: VecDeque<[i32; 3]> = VecDeque::new();
    let mut seen: HashSet<[i32; 3]> = HashSet::new();
    queue.push_back(start);
    seen.insert(start);
    let mut explored = 0usize;
    // The reached cell nearest the goal, so a goal that cannot be reached —
    // a horse parked across the doorstep — still gets him as near as he can
    // get instead of leaving him standing where he was.
    let mut nearest = start;
    let mut nearest_distance = distance(start, goal);

    while let Some(cell) = queue.pop_front() {
        explored += 1;
        if explored > MAX_PATH {
            break;
        }
        if cell == goal {
            return Search {
                exact: Some(route_to(goal, &came_from)),
                closest: route_to(goal, &came_from),
            };
        }
        for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let (nx, nz) = (cell[0] + dx, cell[2] + dz);
            if nx < x0 || nx > x1 || nz < z0 || nz > z1 {
                continue;
            }
            if horse_in_the_way(nx, nz, avoid) {
                continue;
            }
            let Some(ny) = standable(world, nx, nz, cell[1]) else {
                continue;
            };
            let next = [nx, ny, nz];
            if seen.contains(&next) {
                continue;
            }
            seen.insert(next);
            came_from.insert(next, cell);
            queue.push_back(next);
            let d = distance(next, goal);
            if d < nearest_distance {
                nearest_distance = d;
                nearest = next;
            }
        }
    }
    Search {
        exact: None,
        closest: route_to(nearest, &came_from),
    }
}

/// How far apart two cells are, in blocks. A plain straight line: this only
/// chooses which cell is "nearest" when the goal cannot be reached, and a
/// route length would be a second search.
fn distance(a: [i32; 3], b: [i32; 3]) -> f32 {
    let (dx, dz) = ((a[0] - b[0]) as f32, (a[2] - b[2]) as f32);
    (dx * dx + dz * dz).sqrt()
}

/// A route from `start` to `goal` that ends **exactly** on the goal, or
/// `None` when there is none. This is the strict one, and it is what the
/// tests use to say the schedule is walkable: a route that stops short is
/// not a route.
#[cfg(test)]
pub fn find_path(
    world: &mut World,
    start: [i32; 3],
    goal: [i32; 3],
    avoid: &[[f32; 3]],
) -> Option<Vec<[i32; 3]>> {
    search(world, start, goal, avoid).exact
}

/// The route the townsman actually walks: to the goal when he can, and to
/// the nearest cell he can reach when he cannot. A horse parked across a
/// doorstep must not end his day, and it must not walk him through a horse
/// either, so he goes as near as the horse allows and stops.
fn plan_route(
    world: &mut World,
    start: [i32; 3],
    goal: [i32; 3],
    avoid: &[[f32; 3]],
) -> Vec<[i32; 3]> {
    let found = search(world, start, goal, avoid);
    found.exact.unwrap_or(found.closest)
}

/// The doorstep of a building by name, as a cell. Used by the proof and by
/// the tests, which need to say where he *should* be.
#[cfg(test)]
pub fn doorstep_of(world: &mut World, building: &str) -> Option<[i32; 3]> {
    let plan = world.town()?.clone();
    let b = plan.buildings.iter().find(|b| b.name == building)?;
    let (x, y, z) = b.doorstep();
    Some([x, y, z])
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::DEFAULT_SEED;
    use westworld_sim::WALK_SPEED;
    use westworld_world::town::TOWN_GROUND;

    fn world() -> World {
        World::new(DEFAULT_SEED)
    }

    /// Where the server's horses are, which is what the planner is given.
    /// The horses are spawned from the town's own hitching rails, so this is
    /// the real list and not a list written out again in the test.
    fn horses(w: &mut World) -> Vec<[f32; 3]> {
        crate::horses::Horses::spawn(w, true)
            .all()
            .iter()
            .map(|h| h.position)
            .collect()
    }

    /// A clock that does not move, so a test can say what the townsman does
    /// at one hour without the hour changing under it.
    fn frozen(hour: f32) -> Clock {
        Clock::new(hour, 1.0e9)
    }

    #[test]
    fn the_schedule_calls_on_every_building_the_town_has() {
        let w = world();
        let plan = w.town().expect("the country has a town").clone();
        for building in &plan.buildings {
            assert!(
                SCHEDULE.iter().any(|s| s.building == building.name),
                "the schedule never visits the {}",
                building.name
            );
        }
    }

    #[test]
    fn the_schedule_is_in_the_order_of_the_day() {
        for pair in SCHEDULE.windows(2) {
            assert!(
                pair[0].hour < pair[1].hour,
                "{:?} does not come before {:?}",
                pair[0],
                pair[1]
            );
        }
        // And it comes home: the first and the last stop are the same place,
        // which is what makes it a day rather than a list.
        assert_eq!(SCHEDULE[0].building, SCHEDULE[SCHEDULE.len() - 1].building);
    }

    #[test]
    fn the_stop_for_an_hour_is_the_last_one_that_has_come() {
        assert_eq!(
            Npc::stop_for(0.0),
            SCHEDULE.len() - 1,
            "before the morning he is home"
        );
        assert_eq!(Npc::stop_for(5.99), SCHEDULE.len() - 1);
        assert_eq!(SCHEDULE[Npc::stop_for(6.0)].building, "hotel");
        assert_eq!(SCHEDULE[Npc::stop_for(9.0)].building, "general store");
        assert_eq!(SCHEDULE[Npc::stop_for(13.0)].building, "saloon");
        assert_eq!(SCHEDULE[Npc::stop_for(23.0)].building, "hotel");
    }

    #[test]
    fn a_country_with_no_town_has_no_townsman() {
        let mut w = World::without_town(DEFAULT_SEED);
        assert!(
            Npc::spawn(&mut w, true, &frozen(9.0), &[]).is_none(),
            "a man with nowhere to go is not an NPC"
        );
    }

    #[test]
    fn the_negative_control_has_no_townsman() {
        let mut w = world();
        assert!(Npc::spawn(&mut w, false, &frozen(9.0), &[]).is_none());
    }

    #[test]
    fn he_starts_on_the_doorstep_the_clock_says() {
        let mut w = world();
        let clock = frozen(9.0);
        let npc = Npc::spawn(&mut w, true, &clock, &[]).expect("there is a townsman");
        let want = doorstep_of(&mut w, "general store").expect("the store has a doorstep");
        let at = npc.position();
        assert!(
            (at[0] - (want[0] as f32 + 0.5)).abs() < 0.6
                && (at[2] - (want[2] as f32 + 0.5)).abs() < 0.6,
            "he is at {at:?} and the general store's doorstep is {want:?}"
        );
        assert!(
            !npc.walking(),
            "he is walking before anybody has told him to"
        );
    }

    #[test]
    fn he_stands_on_the_pad_and_not_on_a_roof() {
        let mut w = world();
        let clock = frozen(9.0);
        let npc = Npc::spawn(&mut w, true, &clock, &[]).expect("there is a townsman");
        let at = npc.position();
        assert!(
            (at[1] - (TOWN_GROUND + 1) as f32).abs() < 0.1,
            "his feet are at {} and the pad's surface is at {}",
            at[1],
            TOWN_GROUND + 1
        );
    }

    #[test]
    fn a_path_exists_from_every_stop_to_the_next() {
        // This is the test that says the schedule is walkable. If a building
        // is added with its door somewhere a body cannot get to, this fails
        // before a player ever watches a man walk into a wall.
        let mut w = world();
        let avoid = horses(&mut w);
        for pair in SCHEDULE.windows(2) {
            let from = doorstep_of(&mut w, pair[0].building).expect("a doorstep");
            let to = doorstep_of(&mut w, pair[1].building).expect("a doorstep");
            let path = find_path(&mut w, from, to, &avoid).unwrap_or_else(|| {
                panic!(
                    "there is no way to walk from the {} to the {}",
                    pair[0].building, pair[1].building
                )
            });
            assert!(!path.is_empty());
            assert_eq!(path[0], from, "a path does not start where the walker is");
            assert_eq!(
                *path.last().expect("a path has an end"),
                to,
                "a path does not end where it was going"
            );
        }
    }

    #[test]
    fn a_path_never_steps_through_a_wall_or_off_a_ledge() {
        let mut w = world();
        let avoid = horses(&mut w);
        let from = doorstep_of(&mut w, "hotel").expect("a doorstep");
        let to = doorstep_of(&mut w, "church").expect("a doorstep");
        let path = find_path(&mut w, from, to, &avoid).expect("there is a path");
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let step = (a[0] - b[0]).abs() + (a[2] - b[2]).abs();
            assert_eq!(step, 1, "a path step is {step} cells long: {a:?} to {b:?}");
            assert!(
                (a[1] - b[1]).abs() <= 1,
                "a path step climbs {} blocks: {a:?} to {b:?}",
                (a[1] - b[1]).abs()
            );
            // And the cell it steps into is one a body can stand in.
            assert!(
                is_solid(w.block_at(b[0], b[1] - 1, b[2])),
                "the path steps into the air at {b:?}"
            );
            assert!(!is_solid(w.block_at(b[0], b[1], b[2])));
            assert!(!is_solid(w.block_at(b[0], b[1] + 1, b[2])));
        }
    }

    #[test]
    fn he_walks_to_the_next_stop_when_the_hour_comes() {
        // Start at the bank at ten, and let the clock reach twelve: he must
        // be standing at the saloon's doorstep, having actually walked.
        let mut w = world();
        let avoid = horses(&mut w);
        let clock = frozen(10.5);
        let mut npc = Npc::spawn(&mut w, true, &clock, &avoid).expect("there is a townsman");
        let before = npc.position();
        let mut clock = Clock::new(10.5, 24.0);
        // Two game hours at a day length of 24 seconds is two real seconds:
        // 120 ticks, which is not enough to walk the street, so the clock is
        // wound on and then the walk is given the time it needs.
        clock.advance(clock.day_length() * 2.0 / 24.0);
        assert!(clock.hour() >= 12.0);
        for _ in 0..6000 {
            npc.tick(&mut w, &clock, &avoid);
            if !npc.walking() {
                break;
            }
        }
        assert!(!npc.walking(), "he never arrived");
        let want = doorstep_of(&mut w, "saloon").expect("the saloon has a doorstep");
        let at = npc.position();
        assert!(
            (at[0] - (want[0] as f32 + 0.5)).abs() < 0.7
                && (at[2] - (want[2] as f32 + 0.5)).abs() < 0.7,
            "he is at {at:?} and the saloon's doorstep is {want:?}"
        );
        let walked = ((at[0] - before[0]).powi(2) + (at[2] - before[2]).powi(2)).sqrt();
        assert!(
            walked > 5.0,
            "he moved {walked} blocks: he did not walk the street"
        );
        assert!(
            npc.distance() > 5.0,
            "his gait counted {} blocks",
            npc.distance()
        );
        assert_eq!(npc.replans(), 0, "he had to be given another route");
    }

    #[test]
    fn he_walks_at_a_stroll_and_not_at_a_run() {
        // A man going about his day is not sprinting to the saloon, and he
        // is not crawling either. This is measured from the walk itself
        // rather than asserted against the constant that sets it: the
        // constant says what was asked for, this says what happened.
        let mut w = world();
        let avoid = horses(&mut w);
        let clock = frozen(10.5);
        let mut npc = Npc::spawn(&mut w, true, &clock, &avoid).expect("there is a townsman");
        let mut clock = Clock::new(10.5, 24.0);
        clock.advance(clock.day_length() * 2.0 / 24.0);
        let mut ticks = 0usize;
        for _ in 0..6000 {
            npc.tick(&mut w, &clock, &avoid);
            ticks += 1;
            if npc.distance() > 4.0 {
                break;
            }
        }
        let seconds = ticks as f32 * TICK;
        let speed = npc.distance() / seconds;
        assert!(
            speed > 1.2 && speed < WALK_SPEED,
            "he walks {speed:.2} blocks a second: a stroll is slower than a player's {WALK_SPEED}"
        );
    }

    #[test]
    fn he_stands_still_when_he_has_arrived() {
        let mut w = world();
        let clock = frozen(9.0);
        let mut npc = Npc::spawn(&mut w, true, &clock, &[]).expect("there is a townsman");
        let before = npc.position();
        let clock = Clock::new(9.0, 1.0e9);
        for _ in 0..120 {
            npc.tick(&mut w, &clock, &[]);
        }
        let after = npc.position();
        assert!(
            (after[0] - before[0]).abs() < 0.05 && (after[2] - before[2]).abs() < 0.05,
            "he drifted from {before:?} to {after:?} while standing at his stop"
        );
    }

    #[test]
    fn he_walks_round_the_horse_tied_at_the_rail() {
        // The bank and the saloon face each other across the street, and the
        // horses stand at the rails between them. A horse is not a block, so
        // a search over blocks alone draws the straight line from one
        // doorstep to the other — straight through a horse. This is the test
        // that says the townsman is not walked through a horse.
        let mut w = world();
        let avoid = horses(&mut w);
        assert!(
            !avoid.is_empty(),
            "the town has no horses, so this test proves nothing"
        );
        let from = doorstep_of(&mut w, "bank").expect("a doorstep");
        let to = doorstep_of(&mut w, "saloon").expect("a doorstep");
        let path = find_path(&mut w, from, to, &avoid).expect("there is a path");

        for cell in &path {
            let centre = [cell[0] as f32 + 0.5, cell[2] as f32 + 0.5];
            for horse in &avoid {
                let dx = centre[0] - horse[0];
                let dz = centre[1] - horse[2];
                let clear = (dx * dx + dz * dz).sqrt();
                assert!(
                    clear >= HORSE_CLEARANCE,
                    "the path steps through a horse: cell {cell:?} is {clear:.2} from a horse at {horse:?}"
                );
            }
        }

        // And the control: with the horses not told to the planner, the
        // straight route does pass through one. Without this the assertion
        // above could pass because the route never went near a horse.
        let straight = find_path(&mut w, from, to, &[]).expect("there is a path");
        assert!(
            straight.len() < path.len(),
            "the route round the horses ({}) is not longer than the straight one ({}): the horses are not in the way",
            path.len(),
            straight.len()
        );
        let through = straight.iter().any(|cell| {
            let centre = [cell[0] as f32 + 0.5, cell[2] as f32 + 0.5];
            avoid.iter().any(|horse| {
                let (dx, dz) = (centre[0] - horse[0], centre[1] - horse[2]);
                (dx * dx + dz * dz).sqrt() < HORSE_CLEARANCE
            })
        });
        assert!(
            through,
            "the straight route does not pass a horse, so this test cannot fail"
        );
    }

    #[test]
    fn a_horse_on_the_doorstep_does_not_stop_the_day() {
        // A player can ride a horse onto a doorstep, and a horse's clearance
        // covers the doorstep and every cell next to it, so the doorstep
        // cannot be reached at all. That must not freeze the schedule, and it
        // must not walk him through the horse either: he goes as near as the
        // horse allows and stops there.
        let mut w = world();
        let from = doorstep_of(&mut w, "bank").expect("a doorstep");
        let to = doorstep_of(&mut w, "saloon").expect("a doorstep");
        let parked = [[to[0] as f32 + 0.5, to[1] as f32, to[2] as f32 + 0.5]];
        assert!(
            find_path(&mut w, from, to, &parked).is_none(),
            "the doorstep is reachable with a horse parked on it, so this test cannot fail"
        );
        let route = plan_route(&mut w, from, to, &parked);
        let end = *route.last().expect("a route has an end");
        assert_ne!(end, to, "he walked into the horse on the doorstep");
        let (dx, dz) = (
            end[0] as f32 + 0.5 - parked[0][0],
            end[2] as f32 + 0.5 - parked[0][2],
        );
        assert!(
            (dx * dx + dz * dz).sqrt() >= HORSE_CLEARANCE,
            "he stopped inside the horse's clearance"
        );
        assert!(
            distance(end, to) < 4.0,
            "he stopped {0:.2} blocks from the doorstep: that is not 'as near as he can get'",
            distance(end, to)
        );
    }
}
