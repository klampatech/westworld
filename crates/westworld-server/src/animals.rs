//! The first animals to hunt: a herd the server owns (D30's rule, a sixth
//! time).
//!
//! An animal is a body the server owns exactly as it owns the player, the
//! horse and the townsman: the same `westworld-sim` capsule, fed one input a
//! tick, so that stopping at a wall and landing on the ground are the
//! simulation's rules and not a second implementation. What an animal *is*
//! beyond the body is a wander: a heading that drifts, a gait that pauses,
//! and a body that is put back on the ground when it is killed — the herd
//! does not shrink, the animal simply waits to be hunted again.
//!
//! The herd is a **country** feature, not a town feature: `--no-town` takes
//! the animals away with the town (the same negative control the town's
//! pictures use), and `--no-animals` takes them away on a country that has
//! its town. The proofs that count entity triangles exactly run on
//! `--no-town` worlds, so they stay exact; the proof that counts the herd
//! runs on a town world and controls with `--no-animals`.

use serde::Serialize;
use westworld_core::{rng::SplitMix64, DEFAULT_SEED};
use westworld_world::World;

use crate::session::{InputMessage, Session};

/// How many animals the herd holds.
pub const HERD: usize = 8;
/// What the herd is: the country's ox (Phase 2, F2). The kind is the seam
/// a kill objective matches against — and where F17's predators (cougar,
/// wolf, coyote) will enter as other kinds: a new entry here, and not new
/// code at the kill.
pub const HERD_KIND: &str = "ox";
/// How many brands the herd is branded with (D143, roadmap F7). The count
/// is the atlas's own: four brand tiles (`brand_ring`, `brand_bar`,
/// `brand_star`, `brand_cross`, blocks 43–46), four decal GLBs, and the
/// test below holds the two ends together — a brand the client has no tile
/// for would draw nothing, and a tile no animal wears would be art for the
/// museum.
pub const BRAND_COUNT: u32 = 4;
/// How far the herd ranges from the country's spawn point, in blocks.
pub const RANGE: i32 = 24;
/// How fast an animal wanders, as a fraction of a person's walk.
pub const WANDER_SPEED_SCALE: f32 = 0.35;
/// How many ticks an animal may walk before it pauses.
const WALK_TICKS: usize = 150;
/// How many ticks an animal pauses for.
const PAUSE_TICKS: usize = 90;
/// How far an animal's heading drifts per tick, in radians.
const DRIFT: f32 = 0.02;

/// One published animal.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct PublishedAnimal {
    pub id: u32,
    pub position: [f32; 3],
    pub yaw: f32,
    pub velocity: [f32; 3],
    /// What the animal is (Phase 2, F2): the herd's ox today. The client
    /// draws one body for the herd; the kind is for the server's own
    /// objectives, published so a proof can read it the way it reads the
    /// rest (D24).
    pub kind: &'static str,
    /// The distance this animal has travelled, so the client's gait is
    /// distance over stride (D47) and a paused animal is not marching on the
    /// spot.
    pub distance: f32,
    /// Which brand this animal carries (D143, roadmap F7): an index into the
    /// herd's four brands. The server owns it — the client draws the brand it
    /// is told and never invents one — and it is drawn from the world's own
    /// seed at spawn, so the herd is the same herd, branded the same,
    /// wherever the server runs. F7's server half (buying, selling, re-
    /// branding) will one day replace the seeded draw with a persisted
    /// registry; the field and the drawing are the half that exists now.
    pub brand: u32,
}

/// How many cattle dogs the drive keeps (D144, roadmap F8). Two: enough that
/// the drive reads as worked, few enough that the herd is still the herd.
pub const DOGS: usize = 2;
/// How fast a dog works the herd, as a fraction of a person's walk — faster
/// than the ox's wander (0.35), slower than a man: a herding dog trots, it
/// does not run.
pub const DOG_SPEED_SCALE: f32 = 0.55;
/// How far a dog works from the herd's centre before it closes in. Inside
/// this radius the dog loiters and drifts; outside it, it walks straight at
/// the centre — the herding dog's own two states, the wander's walk/pause
/// grammar aimed at a job instead of at nothing.
const DOG_WORK_RADIUS: f32 = 5.0;

/// One published dog (D144, roadmap F8): a body the server owns exactly as it
/// owns the herd — the same capsule, fed one input a tick — steered at the
/// herd's centre instead of at a wandering heading.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct PublishedDog {
    pub id: u32,
    pub position: [f32; 3],
    pub yaw: f32,
    pub velocity: [f32; 3],
    /// The distance this dog has worked, so the client's gait is distance
    /// over stride (D47) and a loitering dog is not trotting on the spot.
    pub distance: f32,
}

struct Dog {
    id: u32,
    /// The body is a session's capsule, the same pattern the herd's is (D49).
    session: Session,
    yaw: f32,
    /// Ticks left in the current loiter phase.
    phase: usize,
    walking: bool,
    distance: f32,
    last: [f32; 3],
}

struct Animal {
    id: u32,
    /// What the animal is (Phase 2, F2): `HERD_KIND` for the whole herd
    /// today; F17's predators will be other kinds.
    kind: &'static str,
    /// The body is a session's capsule, and the session is what loads the
    /// ground under it (D49's pattern): an animal with no chunks falls
    /// through the world.
    session: Session,
    /// The animal's brand (D143): drawn from the world's seed at spawn and
    /// published with the body, the way F7's server half will one day
    /// persist it.
    brand: u32,
    yaw: f32,
    /// Ticks left in the current phase of the wander.
    phase: usize,
    walking: bool,
    distance: f32,
    last: [f32; 3],
}

pub struct Herd {
    animals: Vec<Animal>,
    /// The drive's dogs (D144, roadmap F8): bodies that work the herd's
    /// centre, published on `/dogs` beside the herd itself.
    dogs: Vec<Dog>,
}

impl Herd {
    /// Place the herd around the country's spawn point. The positions come
    /// from the world's own seed, so the herd is the same herd on every
    /// server of the same country — and a proof can say where an animal
    /// stands without being told twice. Every animal wears a brand drawn
    /// from its own world-seed stream (D143): the same draw on every server
    /// of the same country, and branding the herd does not move it.
    pub fn spawn(world: &mut World, enabled: bool) -> Self {
        let mut herd = Self {
            animals: Vec::new(),
            dogs: Vec::new(),
        };
        if !enabled {
            return herd;
        }
        let spawn = world.spawn();
        let spawn: [f32; 3] = [spawn[0] as f32, spawn[1] as f32, spawn[2] as f32];
        let mut rng = SplitMix64::new(DEFAULT_SEED ^ 0x4E0B);
        // The brands are drawn from their **own** stream (D143), not the
        // herd's: the herd's positions are established world state — the
        // hunt proof walks to them, and D130's herd is where the proofs say
        // it is — and a brand must not move the herd. Appending a draw to
        // the herd's stream kept animal 0's placement byte-identical and
        // shifted every animal after it (measured: CI's hunt proof failed on
        // exactly that, the herd landing where no proof could reach it). A
        // separate stream brands the herd without touching a single step of
        // where it stands.
        let mut brands = SplitMix64::new(DEFAULT_SEED ^ 0x4E0B ^ 0x0D143);
        for id in 0..HERD as u32 {
            // A point in the ring around the spawn: the radius is drawn from
            // the seed, the angle too, and the ground under it is the
            // country's own.
            let angle = rng.next_f64() * (std::f32::consts::TAU as f64);
            let radius = 6.0 + rng.next_f64() * ((RANGE as f64) - 6.0);
            let x = spawn[0] + (angle.cos() * radius) as f32;
            let z = spawn[2] + (angle.sin() * radius) as f32;
            let ground = world.ground_height(x as i32, z as i32);
            let position = [x, ground as f32 + 1.0, z];
            // The body is a session's capsule, and the session is what loads
            // the ground under it: an animal dropped on a place with no
            // chunks falls through the world, and a herd of statues is not a
            // herd. This is the NPC's own pattern (D49).
            let mut session = Session::new(world, position, 0.0);
            session.sim.set_speed_scale(WANDER_SPEED_SCALE);
            let mut animal = Animal {
                id,
                kind: HERD_KIND,
                session,
                yaw: (rng.next_f64() * (std::f32::consts::TAU as f64)) as f32,
                phase: (rng.next_f64() * WALK_TICKS as f64) as usize,
                // The brand, drawn from the world's own seed: the same brand
                // on every server of the same country, the same rule the
                // herd's own positions are placed by — from its own stream,
                // so branding the herd does not move it (see above).
                brand: (brands.next_f64() * BRAND_COUNT as f64) as u32,
                walking: true,
                distance: 0.0,
                last: position,
            };
            // A body dropped on the ground is dropped from a height; let it
            // land before the herd is published.
            for _ in 0..60 {
                animal.tick(world);
            }
            animal.distance = 0.0;
            animal.last = animal.position();
            herd.animals.push(animal);
        }
        // The drive's dogs (D144): placed on their own stream beside the
        // herd's, at the herd's own centre — a dog that starts a hundred
        // blocks from the herd is a dog that never works it. The stream is
        // the herd's own (`0x4E0B`), read AFTER the herd's placements, so
        // the dogs do not move the herd: the herd's positions are
        // established world state (D143's lesson, learned the hard way on
        // CI's hunt proof).
        let mut dogs = Vec::new();
        for id in 0..DOGS as u32 {
            // The centre of the herd as it stands, plus a small seeded
            // offset so the two dogs do not stand in the same place.
            let cx = herd.animals.iter().map(|a| a.position()[0]).sum::<f32>()
                / herd.animals.len() as f32;
            let cz = herd.animals.iter().map(|a| a.position()[2]).sum::<f32>()
                / herd.animals.len() as f32;
            let ox = (rng.next_f64() - 0.5) * 6.0;
            let oz = (rng.next_f64() - 0.5) * 6.0;
            let x = cx + ox as f32;
            let z = cz + oz as f32;
            let ground = world.ground_height(x as i32, z as i32);
            let position = [x, ground as f32 + 1.0, z];
            let mut session = Session::new(world, position, 0.0);
            session.sim.set_speed_scale(DOG_SPEED_SCALE);
            let mut dog = Dog {
                id,
                session,
                yaw: (rng.next_f64() * (std::f32::consts::TAU as f64)) as f32,
                phase: (rng.next_f64() * WALK_TICKS as f64) as usize,
                walking: true,
                distance: 0.0,
                last: position,
            };
            for _ in 0..60 {
                dog.tick(world, &herd.animals);
            }
            dog.distance = 0.0;
            dog.last = dog.position();
            dogs.push(dog);
        }
        herd.dogs = dogs;
        herd
    }

    /// Every dog the server owns, as the client draws it (D144).
    pub fn published_dogs(&self) -> Vec<PublishedDog> {
        self.dogs
            .iter()
            .map(|d| {
                let state = d.session.sim.state();
                PublishedDog {
                    id: d.id,
                    position: state.position,
                    yaw: d.yaw,
                    velocity: state.velocity,
                    distance: d.distance,
                }
            })
            .collect()
    }

    /// Every animal the server owns, as the client draws it.
    pub fn published(&self) -> Vec<PublishedAnimal> {
        self.animals
            .iter()
            .map(|a| {
                let state = a.session.sim.state();
                PublishedAnimal {
                    id: a.id,
                    position: state.position,
                    yaw: a.yaw,
                    velocity: state.velocity,
                    kind: a.kind,
                    distance: a.distance,
                    brand: a.brand,
                }
            })
            .collect()
    }

    /// What the animal with this id is (Phase 2, F2): the kind a kill
    /// objective matches against. `None` when the herd has no such animal.
    pub fn kind(&self, id: u32) -> Option<&'static str> {
        self.animals.iter().find(|a| a.id == id).map(|a| a.kind)
    }

    /// Advance the whole herd one tick, and the dogs with it (D144).
    pub fn tick(&mut self, world: &mut World) {
        for animal in &mut self.animals {
            animal.tick(world);
        }
        // The dogs work the herd's centre as it stands THIS tick: the dog
        // follows the herd it was published with, not the herd it was
        // published with last tick.
        for dog in &mut self.dogs {
            dog.tick(world, &self.animals);
        }
    }

    /// The animal nearest to `position` that is within `reach` blocks of it,
    /// and the distance to it. `None` when the herd is empty or nothing is
    /// in reach. The reach is measured against the **server's** position for
    /// the player, never the client's (D30).
    pub fn nearest_within(&self, position: [f32; 3], reach: f32) -> Option<(u32, f32)> {
        let mut best: Option<(u32, f32)> = None;
        for animal in &self.animals {
            let d = distance(animal.position(), position);
            if d <= reach && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((animal.id, d));
            }
        }
        best
    }

    /// Kill the animal with this id: the herd does not shrink, the animal is
    /// put back on the ground near the country's spawn and waits to be
    /// hunted again. Returns the id that was killed, or `None` when the herd
    /// has no such animal.
    pub fn kill(&mut self, world: &mut World, id: u32) -> Option<u32> {
        let spawn = world.spawn();
        let position = [spawn[0] as f32, spawn[1] as f32 + 1.0, spawn[2] as f32];
        for animal in &mut self.animals {
            if animal.id == id {
                animal.session.sim.teleport(position);
                animal.distance = 0.0;
                animal.last = position;
                animal.walking = false;
                animal.phase = PAUSE_TICKS;
                return Some(id);
            }
        }
        None
    }
}

impl Dog {
    fn position(&self) -> [f32; 3] {
        self.session.sim.state().position
    }

    /// One tick of the work: outside the herd's work radius the dog walks
    /// straight at the herd's centre; inside it, it loiters and drifts the
    /// way the herd's own wander does. The body is the simulation's capsule,
    /// so a wall stops it and the ground holds it — the same rules as every
    /// other body in this game (D30).
    fn tick(&mut self, world: &mut World, herd: &[Animal]) {
        // The herd's centre, as it stands.
        let (cx, cz) = if herd.is_empty() {
            (self.position()[0], self.position()[2])
        } else {
            (
                herd.iter().map(|a| a.position()[0]).sum::<f32>() / herd.len() as f32,
                herd.iter().map(|a| a.position()[2]).sum::<f32>() / herd.len() as f32,
            )
        };
        let me = self.position();
        let dx = cx - me[0];
        let dz = cz - me[2];
        let flat = (dx * dx + dz * dz).sqrt();
        if flat > DOG_WORK_RADIUS {
            // Closing on the herd: the NPC's own steering grammar (D49).
            self.yaw = (-dx).atan2(-dz);
            self.walking = true;
            self.phase = 0;
        } else {
            // Loitering: the herd's own walk/pause grammar, drifted.
            self.yaw += (self.phase as f32 / WALK_TICKS as f32 - 0.5) * DRIFT;
            self.phase += 1;
            if self.phase
                >= (if self.walking {
                    WALK_TICKS
                } else {
                    PAUSE_TICKS
                })
            {
                self.phase = 0;
                self.walking = !self.walking;
            }
        }
        self.session.enqueue(&[InputMessage {
            seq: self.session.last_seq().unwrap_or(0) + 1,
            forward: if self.walking { 1.0 } else { 0.0 },
            strafe: 0.0,
            jump: false,
            sprint: false,
            yaw: self.yaw,
        }]);
        self.session.tick(world, 0.0, 1.0);
        let p = self.position();
        let moved = [
            p[0] - self.last[0],
            p[1] - self.last[1],
            p[2] - self.last[2],
        ];
        self.distance += (moved[0] * moved[0] + moved[2] * moved[2]).sqrt();
        self.last = p;
    }
}

impl Animal {
    fn position(&self) -> [f32; 3] {
        self.session.sim.state().position
    }

    /// One tick of the wander: walk for a while, pause for a while, drift
    /// the heading the whole time. The body is the simulation's capsule, so
    /// a wall stops it and the ground holds it — the same rules as every
    /// other body in this game.
    fn tick(&mut self, world: &mut World) {
        self.yaw += (self.phase as f32 / WALK_TICKS as f32 - 0.5) * DRIFT;
        self.phase += 1;
        if self.phase
            >= (if self.walking {
                WALK_TICKS
            } else {
                PAUSE_TICKS
            })
        {
            self.phase = 0;
            self.walking = !self.walking;
        }
        // The session consumes one input a tick, exactly as the server feeds
        // a player's body (D30): the wander is an input, not a teleport.
        self.session.enqueue(&[InputMessage {
            seq: self.session.last_seq().unwrap_or(0) + 1,
            forward: if self.walking { 1.0 } else { 0.0 },
            strafe: 0.0,
            jump: false,
            sprint: false,
            yaw: self.yaw,
        }]);
        self.session.tick(world, 0.0, 1.0);
        let p = self.position();
        let moved = [
            p[0] - self.last[0],
            p[1] - self.last[1],
            p[2] - self.last[2],
        ];
        self.distance += (moved[0] * moved[0] + moved[2] * moved[2]).sqrt();
        self.last = p;
    }
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn herd(enabled: bool) -> Herd {
        Herd::spawn(&mut World::new(DEFAULT_SEED), enabled)
    }

    #[test]
    fn the_herd_is_placed_and_the_control_has_none() {
        assert_eq!(herd(true).published().len(), HERD);
        assert!(herd(false).published().is_empty());
    }

    #[test]
    fn the_herd_stands_on_the_ground_and_moves() {
        let mut h = herd(true);
        let before: Vec<_> = h.published().iter().map(|a| a.position).collect();
        for _ in 0..600 {
            h.tick(&mut World::new(DEFAULT_SEED));
        }
        let after: Vec<_> = h.published().iter().map(|a| a.position).collect();
        // Every animal is on the ground: the body landed, it did not fall
        // through the world.
        for p in &after {
            assert!(p[1] > 0.0, "an animal is under the world: {p:?}");
        }
        // And at least one of them moved: a wander that never wanders is a
        // statue, not an animal.
        let moved = before
            .iter()
            .zip(after.iter())
            .filter(|(b, a)| {
                let dx = a[0] - b[0];
                let dz = a[2] - b[2];
                (dx * dx + dz * dz).sqrt() > 0.5
            })
            .count();
        assert!(moved > 0, "the whole herd stood still for ten seconds");
    }

    #[test]
    fn the_drive_keeps_its_dogs_and_they_work_the_herd() {
        // D144, roadmap F8: the drive's dogs exist, they stand on the ground
        // like every other body, and they work the herd — a dog that ends a
        // minute's work a hundred blocks from the herd's centre is not a
        // herding dog, it is a stray.
        let mut h = herd(true);
        let dogs = h.published_dogs();
        assert_eq!(dogs.len(), DOGS, "the drive keeps the wrong number of dogs");
        for d in &dogs {
            assert!(d.position[1] > 0.0, "a dog is under the world: {d:?}");
        }
        let before: Vec<[f32; 3]> = dogs.iter().map(|d| d.position).collect();
        let mut world = World::new(DEFAULT_SEED);
        for _ in 0..600 {
            h.tick(&mut world);
        }
        let after = h.published_dogs();
        // Every dog worked: its gait distance grew, so the client's stride is
        // made of ground the dog actually covered (D47).
        for (b, a) in before.iter().zip(&after) {
            let moved = ((a.position[0] - b[0]).powi(2)
                + (a.position[2] - b[2]).powi(2)
                + (a.position[1] - b[1]).powi(2))
            .sqrt();
            assert!(
                moved > 0.5 || a.distance > 0.5,
                "a dog stood still all minute: {a:?}"
            );
            assert!(a.position[1] > 0.0, "a dog fell through the world: {a:?}");
        }
        // And the dogs stayed with the herd: the centre of the herd and the
        // centre of the dogs never drifted more than a few blocks apart —
        // the dog's own work radius, given a minute of loitering slack.
        let animals = h.published();
        let cx = animals.iter().map(|a| a.position[0]).sum::<f32>() / animals.len() as f32;
        let cz = animals.iter().map(|a| a.position[2]).sum::<f32>() / animals.len() as f32;
        for d in &after {
            let dx = d.position[0] - cx;
            let dz = d.position[2] - cz;
            let from_centre = (dx * dx + dz * dz).sqrt();
            assert!(
                from_centre < DOG_WORK_RADIUS + 12.0,
                "a dog wandered off the drive: {} blocks from the herd's centre",
                from_centre
            );
        }
    }

    #[test]
    fn the_nearest_animal_is_measured_against_the_server_position() {
        let h = herd(true);
        let spawn = World::new(DEFAULT_SEED).spawn();
        let at_spawn = [spawn[0] as f32, spawn[1] as f32, spawn[2] as f32];
        let _ = at_spawn;
        // The herd ranges 6..24 blocks from the spawn, so something is
        // always within a person's reach of the spawn point... unless the
        // nearest is further than the reach, which is what is asserted for
        // an absurd reach of zero.
        assert!(h.nearest_within(at_spawn, 0.0).is_none());
        // And with a reach that covers the herd, the nearest is found and
        // its distance is the smallest one.
        let (id, d) = h
            .nearest_within(at_spawn, 100.0)
            .expect("the herd is in reach");
        let all: Vec<f32> = h
            .published()
            .iter()
            .map(|a| {
                let dx = a.position[0] - at_spawn[0];
                let dy = a.position[1] - at_spawn[1];
                let dz = a.position[2] - at_spawn[2];
                (dx * dx + dy * dy + dz * dz).sqrt()
            })
            .collect();
        assert_eq!(d, all.iter().cloned().fold(f32::INFINITY, f32::min));
        assert!(h.published().iter().any(|a| a.id == id));
    }

    #[test]
    fn a_killed_animal_is_put_back_and_the_herd_does_not_shrink() {
        let mut h = herd(true);
        let n = h.published().len();
        let id = h.published()[0].id;
        assert_eq!(h.kill(&mut World::new(DEFAULT_SEED), id), Some(id));
        assert_eq!(h.published().len(), n, "the herd shrank");
        // The killed animal is back at the spawn, not wherever it died.
        let spawn = World::new(DEFAULT_SEED).spawn();
        let published = h.published();
        let p = published.iter().find(|a| a.id == id).unwrap();
        let dx = p.position[0] - spawn[0] as f32;
        let dz = p.position[2] - spawn[2] as f32;
        assert!(
            (dx * dx + dz * dz).sqrt() < 2.0,
            "the killed animal is at {:?}, not its home",
            p.position
        );
        // And an id the herd does not have is refused, not invented.
        assert_eq!(h.kill(&mut World::new(DEFAULT_SEED), 9999), None);
    }

    #[test]
    fn every_animal_wears_a_brand_the_atlas_has() {
        // D143: the brand count is the atlas's own — four tiles, four decal
        // GLBs, four blocks. A brand the client has no tile for would draw
        // nothing, so the herd's brands and the block table are held together
        // here, at the one place both ends meet.
        let branded = westworld_core::blocks()
            .iter()
            .filter(|b| b.name.starts_with("brand_"))
            .count();
        assert_eq!(
            branded as u32, BRAND_COUNT,
            "the block table carries {branded} brand blocks, the herd brands with {BRAND_COUNT}"
        );
        for a in herd(true).published() {
            assert!(
                a.brand < BRAND_COUNT,
                "animal {} wears brand {}, which the atlas does not have",
                a.id,
                a.brand
            );
        }
    }

    #[test]
    fn the_brands_are_drawn_from_the_worlds_seed() {
        // The same country brands the herd the same way wherever the server
        // runs — the same rule the herd's positions are placed by — and the
        // herd is not one brand worn eight ways by accident of a constant.
        let a: Vec<u32> = herd(true).published().iter().map(|x| x.brand).collect();
        let b: Vec<u32> = herd(true).published().iter().map(|x| x.brand).collect();
        assert_eq!(a, b, "the same seed branded the herd two ways");
        assert!(
            a.iter().any(|&x| x != a[0]),
            "the whole herd wears one brand: {a:?}"
        );
    }
}
