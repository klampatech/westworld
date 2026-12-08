//! The horses: entities the **server** owns (D30's rule, applied to a horse).
//!
//! A horse is not a client-side prop. The server places it, decides who may
//! mount it, moves it while it is ridden, and publishes where it is so that
//! every client draws the same horse in the same place. The client predicts
//! the ride with the same `westworld-sim` body the server simulates it with
//! (D12), and is corrected by the same reconciliation a walking player gets.
//!
//! **Where a horse comes from.** The generator: the town's hitching rails are
//! part of the world (D46), so the horses standing at them come back with the
//! country and are not something the edit log has to remember (D35). What is
//! *not* persisted is where a ridden horse ends up: a horse that has been
//! ridden across the country is back at its rail when the server restarts.
//! That is a stated limit, not an oversight — an entity's position is a
//! session fact today, and the world file is a log of block edits.

use serde::Serialize;
use westworld_core::is_solid;
use westworld_world::World;

/// How close a player must be to a horse to mount it, in blocks. The server
/// measures this against **its own** position for the player, so a client
/// cannot mount a horse from across the country.
pub const MOUNT_REACH: f32 = 3.5;

/// One horse.
#[derive(Clone, Debug, PartialEq)]
pub struct Horse {
    pub id: u32,
    /// Where the generator put it, so a test can say it is still at its rail
    /// when nobody has ridden it.
    pub home: [f32; 3],
    /// The feet.
    pub position: [f32; 3],
    /// The heading. `0` faces south (`-z`), `PI` faces north (`+z`), which
    /// is the direction the street runs.
    pub yaw: f32,
    pub velocity: [f32; 3],
    /// How far it has travelled: the gait's phase is distance over stride,
    /// so a horse's legs move with the ground rather than with the clock.
    pub distance: f32,
    /// The client riding it, if any.
    pub rider: Option<String>,
}

impl Horse {
    /// What the server publishes about a horse.
    pub fn published(&self) -> PublishedHorse {
        PublishedHorse {
            id: self.id,
            position: self.position,
            yaw: self.yaw,
            velocity: self.velocity,
            distance: self.distance,
            rider: self.rider.clone(),
        }
    }
}

/// A horse as it goes down the wire.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PublishedHorse {
    pub id: u32,
    pub position: [f32; 3],
    pub yaw: f32,
    pub velocity: [f32; 3],
    pub distance: f32,
    pub rider: Option<String>,
}

/// Every horse the server knows about.
#[derive(Clone, Debug, Default)]
pub struct Horses {
    horses: Vec<Horse>,
}

impl Horses {
    /// The horses this country has: one at each hitching rail, standing in
    /// the street beside it, facing along the street. An empty stable when
    /// the world has no town (`--no-town`) or when the horses are switched
    /// off (`--no-horse`, the negative control).
    pub fn spawn(world: &mut World, enabled: bool) -> Self {
        let mut horses = Vec::new();
        if enabled {
            let rails: Vec<(f32, f32, f32)> = world
                .town()
                .map(|plan| {
                    plan.hitching
                        .iter()
                        .map(|h| (h.x, h.z0, h.z1))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            for (i, (x, z0, z1)) in rails.into_iter().enumerate() {
                // Beside the rail, on the street side, in the middle of it.
                // 36.0 is the street's own midline (D94): cells 32..39.
                let street_side = if x < 36.0 { 1.0 } else { -1.0 };
                let px = (x + street_side * 1.1).floor() as i32;
                let pz = ((z0 + z1) * 0.5).floor() as i32;
                let ground = world.ground_height(px, pz) as f32 + 1.0;
                let position = [px as f32 + 0.5, ground, pz as f32 + 0.5];
                horses.push(Horse {
                    id: i as u32,
                    home: position,
                    position,
                    // The street runs north; a horse at a rail faces along it.
                    yaw: std::f32::consts::PI,
                    velocity: [0.0; 3],
                    distance: 0.0,
                    rider: None,
                });
            }
        }
        Self { horses }
    }

    pub fn all(&self) -> &[Horse] {
        &self.horses
    }

    pub fn get(&self, id: u32) -> Option<&Horse> {
        self.horses.iter().find(|h| h.id == id)
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Horse> {
        self.horses.iter_mut().find(|h| h.id == id)
    }

    pub fn len(&self) -> usize {
        self.horses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.horses.is_empty()
    }

    /// The horse a client is riding, if any.
    pub fn ridden_by(&self, client: &str) -> Option<u32> {
        self.horses
            .iter()
            .find(|h| h.rider.as_deref() == Some(client))
            .map(|h| h.id)
    }

    /// May this client mount this horse? **The server decides** (D32's rule
    /// for entities): the horse must exist, must not already be ridden, and
    /// must be within reach of where the server says the player is.
    pub fn check_mount(&self, client: &str, id: u32, player: [f32; 3]) -> Result<(), String> {
        let Some(horse) = self.get(id) else {
            return Err(format!("there is no horse {id}"));
        };
        if self.ridden_by(client).is_some() {
            return Err("you are already riding".to_string());
        }
        if horse.rider.is_some() {
            return Err("somebody else is riding that horse".to_string());
        }
        let dx = horse.position[0] - player[0];
        let dz = horse.position[2] - player[2];
        let dy = horse.position[1] - player[1];
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        if distance > MOUNT_REACH {
            return Err(format!(
                "that horse is {distance:.1} blocks away and the reach is {MOUNT_REACH}"
            ));
        }
        Ok(())
    }

    /// Put a client on a horse. The caller has already checked with
    /// `check_mount`.
    pub fn mount(&mut self, client: &str, id: u32) -> Result<Horse, String> {
        let Some(horse) = self.get_mut(id) else {
            return Err(format!("there is no horse {id}"));
        };
        horse.rider = Some(client.to_string());
        Ok(horse.clone())
    }

    /// Take a client off its horse. The horse stays where it is.
    pub fn dismount(&mut self, client: &str) -> Result<Horse, String> {
        let Some(id) = self.ridden_by(client) else {
            return Err("you are not riding".to_string());
        };
        let horse = self
            .get_mut(id)
            .ok_or_else(|| "the horse you were riding is gone".to_string())?;
        horse.rider = None;
        horse.velocity = [0.0; 3];
        Ok(horse.clone())
    }

    /// A ridden horse follows its rider: the server copies the authoritative
    /// body onto the horse and adds the distance travelled to the gait.
    pub fn follow(&mut self, id: u32, position: [f32; 3], velocity: [f32; 3], yaw: f32) {
        let Some(horse) = self.get_mut(id) else {
            return;
        };
        let dx = position[0] - horse.position[0];
        let dz = position[2] - horse.position[2];
        horse.distance += (dx * dx + dz * dz).sqrt();
        horse.position = position;
        horse.velocity = velocity;
        horse.yaw = yaw;
    }

    /// Where a rider's feet go when it dismounts: beside the horse, on the
    /// side that is free. A dismount that put the player inside a wall would
    /// be a dismount into the ground.
    pub fn dismount_spot(world: &mut World, horse: &Horse) -> [f32; 3] {
        let (s, c) = (horse.yaw.sin(), horse.yaw.cos());
        // Right of the heading, then left, then behind.
        let candidates = [[c * 1.3, -s * 1.3], [-c * 1.3, s * 1.3], [s * 1.6, c * 1.6]];
        for [ox, oz] in candidates {
            let x = (horse.position[0] + ox).floor() as i32;
            let z = (horse.position[2] + oz).floor() as i32;
            let y = horse.position[1].floor() as i32;
            let free = !is_solid(world.block_at(x, y, z))
                && !is_solid(world.block_at(x, y + 1, z))
                && is_solid(world.block_at(x, y - 1, z));
            if free {
                return [x as f32 + 0.5, y as f32, z as f32 + 0.5];
            }
        }
        // Nowhere beside it is free: the rider steps off on the spot, one
        // block up, and falls to wherever the ground is.
        [
            horse.position[0],
            horse.position[1] + 1.0,
            horse.position[2],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::DEFAULT_SEED;

    fn stable() -> (Horses, World) {
        let mut world = World::new(DEFAULT_SEED);
        let horses = Horses::spawn(&mut world, true);
        (horses, world)
    }

    #[test]
    fn a_town_has_a_horse_at_every_hitching_rail() {
        let (horses, world) = stable();
        let rails = world.town().expect("the town is there").hitching.len();
        assert!(rails > 0, "the town has no hitching rail");
        assert_eq!(horses.len(), rails);
    }

    #[test]
    fn the_horses_stand_on_the_ground_beside_their_rails() {
        let (horses, mut world) = stable();
        for horse in horses.all() {
            let x = horse.position[0].floor() as i32;
            let z = horse.position[2].floor() as i32;
            let y = horse.position[1].floor() as i32;
            assert!(
                is_solid(world.block_at(x, y - 1, z)),
                "horse {} is not standing on anything",
                horse.id
            );
            assert!(
                !is_solid(world.block_at(x, y, z)),
                "horse {} is standing inside a block",
                horse.id
            );
        }
    }

    #[test]
    fn no_horses_when_they_are_switched_off() {
        let mut world = World::new(DEFAULT_SEED);
        assert!(Horses::spawn(&mut world, false).is_empty());
    }

    #[test]
    fn no_horses_when_there_is_no_town() {
        let mut world = World::without_town(DEFAULT_SEED);
        assert!(Horses::spawn(&mut world, true).is_empty());
    }

    #[test]
    fn a_player_too_far_away_cannot_mount() {
        let (horses, _) = stable();
        let horse = horses.all()[0].clone();
        let far = [
            horse.position[0] + 20.0,
            horse.position[1],
            horse.position[2],
        ];
        assert!(horses.check_mount("c1", horse.id, far).is_err());
    }

    #[test]
    fn a_player_beside_the_horse_can_mount() {
        let (horses, _) = stable();
        let horse = horses.all()[0].clone();
        let near = [
            horse.position[0] + 1.5,
            horse.position[1],
            horse.position[2],
        ];
        assert!(horses.check_mount("c1", horse.id, near).is_ok());
    }

    #[test]
    fn a_horse_that_is_already_ridden_cannot_be_mounted_again() {
        let (mut horses, _) = stable();
        let horse = horses.all()[0].clone();
        let near = [
            horse.position[0] + 1.0,
            horse.position[1],
            horse.position[2],
        ];
        horses
            .mount("c1", horse.id)
            .expect("the first rider mounts");
        assert!(horses.check_mount("c2", horse.id, near).is_err());
    }

    #[test]
    fn a_rider_cannot_mount_a_second_horse() {
        let (mut horses, _) = stable();
        let first = horses.all()[0].clone();
        let second = horses.all()[1].clone();
        horses.mount("c1", first.id).expect("mount");
        let near = [
            second.position[0] + 1.0,
            second.position[1],
            second.position[2],
        ];
        assert!(horses.check_mount("c1", second.id, near).is_err());
    }

    #[test]
    fn there_is_no_horse_that_does_not_exist() {
        let (horses, _) = stable();
        assert!(horses.check_mount("c1", 999, [0.0; 3]).is_err());
    }

    #[test]
    fn dismounting_leaves_the_horse_where_it_is_and_frees_it() {
        let (mut horses, _) = stable();
        let horse = horses.all()[0].clone();
        horses.mount("c1", horse.id).expect("mount");
        horses.follow(horse.id, [40.0, 64.0, 40.0], [0.0; 3], 1.0);
        let after = horses.dismount("c1").expect("dismount");
        assert_eq!(after.position, [40.0, 64.0, 40.0]);
        assert!(after.rider.is_none());
        assert!(horses
            .check_mount("c2", horse.id, [40.5, 64.0, 40.5])
            .is_ok());
    }

    #[test]
    fn a_client_that_is_not_riding_cannot_dismount() {
        let (mut horses, _) = stable();
        assert!(horses.dismount("c1").is_err());
    }

    #[test]
    fn a_ridden_horse_accumulates_the_distance_it_travels() {
        let (mut horses, _) = stable();
        let horse = horses.all()[0].clone();
        horses.mount("c1", horse.id).expect("mount");
        let start = horse.position;
        horses.follow(
            horse.id,
            [start[0], start[1], start[2] + 6.0],
            [0.0, 0.0, 6.0],
            std::f32::consts::PI,
        );
        let moved = horses.get(horse.id).unwrap().distance;
        assert!(
            (moved - 6.0).abs() < 0.01,
            "the gait counted {moved} blocks for 6 blocks of travel"
        );
    }

    #[test]
    fn a_rider_steps_off_beside_the_horse_and_not_into_a_wall() {
        let (horses, mut world) = stable();
        let horse = horses.all()[0].clone();
        let spot = Horses::dismount_spot(&mut world, &horse);
        let x = spot[0].floor() as i32;
        let y = spot[1].floor() as i32;
        let z = spot[2].floor() as i32;
        assert!(
            !is_solid(world.block_at(x, y, z)),
            "the rider is in a block"
        );
        assert!(
            !is_solid(world.block_at(x, y + 1, z)),
            "the rider's head is in a block"
        );
        assert!(
            is_solid(world.block_at(x, y - 1, z)),
            "the rider was put in mid-air"
        );
    }

    #[test]
    fn a_horse_that_nobody_rides_stays_at_its_rail() {
        let (horses, _) = stable();
        for horse in horses.all() {
            assert_eq!(horse.position, horse.home);
        }
    }
}
