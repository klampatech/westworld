//! Which chunks the client wants, which it keeps, and when a chunk is meshed.
//!
//! The rules live here, in plain Rust, so they can be tested without a
//! browser and without a server (D26). Three of them matter:
//!
//! - **The client keeps a square of chunks around the camera**, and keeps
//!   one ring more than it needs, so a walking player does not make the
//!   world appear and disappear at every chunk border.
//! - **A chunk is meshed from the whole world** (D26), so a chunk waits for
//!   its neighbours before it is meshed, and is re-meshed once when the last
//!   of them turns up.
//! - **Meshing is spread over frames** (D33): the mesher runs on the
//!   browser's main thread, and five chunks in one frame is a frozen
//!   picture. The queue takes a budget of chunks per frame.

use std::collections::HashSet;

use westworld_core::CHUNK_W;

use crate::world::ChunkStore;

/// How many chunks out from the camera the client wants.
///
/// D89: three, not two. The client *requests* exactly this square, so the
/// streamed world ends between `WANT_RADIUS * CHUNK_W` and
/// `(WANT_RADIUS + 1) * CHUNK_W` blocks from the camera — at radius two that
/// was 32 to 48, and the haze ramp (which ends at `WANT_RADIUS * CHUNK_W`,
/// the nearest the edge can ever be) could not cover the closest possible
/// edge: at 32 blocks the ramp put only two thirds of the sky there, and the
/// foundation frame showed the world ending on a hard, straight line. One
/// more ring pushes the edge out to 48 to 64 blocks, past the ramp's end in
/// every direction, so the edge is always fully dissolved. The cost is the
/// chunk count — 25 wanted becomes 49 — and that is measured, not assumed.
pub const WANT_RADIUS: i32 = 3;
/// How many rings beyond that it keeps before dropping.
pub const KEEP_EXTRA: i32 = 1;
/// How many chunks may be meshed in one frame.
pub const MESH_BUDGET: usize = 2;
/// How many chunk requests may be in flight at once.
pub const MAX_IN_FLIGHT: usize = 6;

/// The chunk a world position falls in.
pub fn chunk_of(x: f32, z: f32) -> (i32, i32) {
    (
        (x / CHUNK_W as f32).floor() as i32,
        (z / CHUNK_W as f32).floor() as i32,
    )
}

/// The chunks inside a square of `radius` around `centre`, nearest first, so
/// the chunks under the camera arrive before the ones at the edge.
pub fn square(centre: (i32, i32), radius: i32) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            out.push((centre.0 + dx, centre.1 + dz));
        }
    }
    out.sort_by_key(|k| {
        let (dx, dz) = (k.0 - centre.0, k.1 - centre.1);
        (dx * dx + dz * dz, k.0, k.1)
    });
    out
}

/// How many of a chunk's eight neighbours are missing.
pub fn missing_neighbours(store: &ChunkStore, key: (i32, i32)) -> usize {
    let mut missing = 0;
    for dz in -1..=1 {
        for dx in -1..=1 {
            if (dx, dz) == (0, 0) {
                continue;
            }
            if store.get(key.0 + dx, key.1 + dz).is_none() {
                missing += 1;
            }
        }
    }
    missing
}

/// Are all eight neighbours of a chunk here?
pub fn neighbours_present(store: &ChunkStore, key: (i32, i32)) -> bool {
    missing_neighbours(store, key) == 0
}

/// Is this chunk ready to be meshed from the point of view of a camera in
/// `centre`?
///
/// A chunk is meshed from the whole world (D26), so it waits for the
/// neighbours its light depends on. But a neighbour *outside* the wanted
/// square will never be asked for, and waiting for it would leave a hole at
/// the edge of the world for ever — so a neighbour beyond the wanted radius
/// does not hold a chunk back. The shadow that neighbour would have cast is
/// missing, and the haze is what hides that (D28).
pub fn ready_to_mesh(store: &ChunkStore, key: (i32, i32), centre: (i32, i32)) -> bool {
    for dz in -1..=1 {
        for dx in -1..=1 {
            if (dx, dz) == (0, 0) {
                continue;
            }
            let n = (key.0 + dx, key.1 + dz);
            let wanted =
                (n.0 - centre.0).abs() <= WANT_RADIUS && (n.1 - centre.1).abs() <= WANT_RADIUS;
            if wanted && store.get(n.0, n.1).is_none() {
                return false;
            }
        }
    }
    store.get(key.0, key.1).is_some()
}

/// The streaming state: what is wanted, what is in flight, and what is
/// waiting to be meshed.
#[derive(Default)]
pub struct Streamer {
    in_flight: HashSet<(i32, i32)>,
    /// Chunks whose mesh is waiting for a neighbour, or for a frame.
    dirty: HashSet<(i32, i32)>,
    /// Chunks that have been meshed at least once.
    meshed: HashSet<(i32, i32)>,
    /// How many times each chunk has been meshed, so the "at most once after
    /// it first arrives" rule can be checked.
    mesh_counts: std::collections::HashMap<(i32, i32), u32>,
}

impl Streamer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn in_flight(&self) -> usize {
        self.in_flight.len()
    }

    pub fn is_in_flight(&self, key: (i32, i32)) -> bool {
        self.in_flight.contains(&key)
    }

    pub fn mark_requested(&mut self, key: (i32, i32)) {
        self.in_flight.insert(key);
    }

    /// A request failed: ask again rather than leaving a hole in the world.
    pub fn mark_failed(&mut self, key: (i32, i32)) {
        self.in_flight.remove(&key);
    }

    /// The chunks the client wants and does not have, nearest first, capped
    /// by how many requests may be in flight at once.
    pub fn to_request(&self, store: &ChunkStore, centre: (i32, i32)) -> Vec<(i32, i32)> {
        let room = MAX_IN_FLIGHT.saturating_sub(self.in_flight.len());
        square(centre, WANT_RADIUS)
            .into_iter()
            .filter(|k| store.get(k.0, k.1).is_none() && !self.in_flight.contains(k))
            .take(room)
            .collect()
    }

    /// A chunk arrived. It is dirty, and so is every neighbour that has
    /// already been meshed — a chunk's light belongs to the blocks next door.
    pub fn on_chunk(&mut self, key: (i32, i32)) {
        self.in_flight.remove(&key);
        self.dirty.insert(key);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let n = (key.0 + dx, key.1 + dz);
                if n != key && self.meshed.contains(&n) {
                    self.dirty.insert(n);
                }
            }
        }
    }

    /// A chunk changed on the server: it and its neighbours need new
    /// geometry.
    pub fn on_edit(&mut self, key: (i32, i32)) {
        self.dirty.insert(key);
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.dirty.insert((key.0 + dx, key.1 + dz));
            }
        }
    }

    pub fn dirty_len(&self) -> usize {
        self.dirty.len()
    }

    pub fn meshed_len(&self) -> usize {
        self.meshed.len()
    }

    /// How many times a chunk has been meshed.
    pub fn mesh_count(&self, key: (i32, i32)) -> u32 {
        self.mesh_counts.get(&key).copied().unwrap_or(0)
    }

    /// The chunks to mesh this frame: those whose wanted neighbours are all
    /// here, nearest first, up to the budget. A chunk whose neighbours are
    /// still on their way is left dirty until they arrive.
    pub fn take_mesh_jobs(
        &mut self,
        store: &ChunkStore,
        centre: (i32, i32),
        budget: usize,
    ) -> Vec<(i32, i32)> {
        let mut ready: Vec<(i32, i32)> = self
            .dirty
            .iter()
            .copied()
            .filter(|k| ready_to_mesh(store, *k, centre))
            .collect();
        ready.sort_by_key(|k| {
            let (dx, dz) = (k.0 - centre.0, k.1 - centre.1);
            (dx * dx + dz * dz, k.0, k.1)
        });
        ready.truncate(budget);
        for k in &ready {
            self.dirty.remove(k);
            self.meshed.insert(*k);
            *self.mesh_counts.entry(*k).or_insert(0) += 1;
        }
        ready
    }

    /// The chunks to drop: further than the keep radius from the camera.
    pub fn to_drop(&self, centre: (i32, i32), held: &[(i32, i32)]) -> Vec<(i32, i32)> {
        let keep = WANT_RADIUS + KEEP_EXTRA;
        held.iter()
            .copied()
            .filter(|(cx, cz)| (cx - centre.0).abs() > keep || (cz - centre.1).abs() > keep)
            .collect()
    }

    /// A chunk went away: it is no longer meshed and no longer dirty.
    pub fn on_drop(&mut self, key: (i32, i32)) {
        self.dirty.remove(&key);
        self.meshed.remove(&key);
        self.in_flight.remove(&key);
        self.mesh_counts.remove(&key);
    }

    /// A count of what the streamer is doing, for the HUD.
    pub fn stats(&self, store: &ChunkStore) -> StreamStats {
        StreamStats {
            held: store.len(),
            meshed: self.meshed.len(),
            dirty: self.dirty.len(),
            in_flight: self.in_flight.len(),
        }
    }
}

/// A count of what the streamer is doing, for the HUD.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamStats {
    pub held: usize,
    pub meshed: usize,
    pub dirty: usize,
    pub in_flight: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::Chunk;

    fn store_with(keys: &[(i32, i32)]) -> ChunkStore {
        let mut store = ChunkStore::new();
        for (cx, cz) in keys {
            store.insert(Chunk::empty(*cx, *cz));
        }
        store
    }

    #[test]
    fn a_square_is_centred_and_nearest_first() {
        let s = square((0, 0), 1);
        assert_eq!(s.len(), 9);
        assert_eq!(s[0], (0, 0));
        for k in &s[1..5] {
            let d = k.0 * k.0 + k.1 * k.1;
            assert_eq!(d, 1, "the ring next to the centre is not next");
        }
    }

    #[test]
    fn a_position_falls_in_the_chunk_that_contains_it() {
        assert_eq!(chunk_of(0.0, 0.0), (0, 0));
        assert_eq!(chunk_of(15.9, 15.9), (0, 0));
        assert_eq!(chunk_of(16.0, 0.0), (1, 0));
        assert_eq!(chunk_of(-0.5, -0.5), (-1, -1));
    }

    #[test]
    fn the_client_asks_for_what_it_wants_and_does_not_have() {
        let store = store_with(&[(0, 0)]);
        let s = Streamer::new();
        let want = s.to_request(&store, (0, 0));
        assert!(!want.contains(&(0, 0)), "it asked for a chunk it has");
        assert!(
            want.contains(&(1, 0)),
            "the nearest missing chunk was not asked for"
        );
        assert!(want.len() <= MAX_IN_FLIGHT);
    }

    #[test]
    fn a_request_in_flight_is_not_asked_for_twice() {
        let store = ChunkStore::new();
        let mut s = Streamer::new();
        let first = s.to_request(&store, (0, 0));
        for k in &first {
            s.mark_requested(*k);
        }
        let second = s.to_request(&store, (0, 0));
        assert!(second.iter().all(|k| !first.contains(k)));
    }

    #[test]
    fn a_chunk_is_meshed_when_its_neighbours_are_here() {
        let mut store = ChunkStore::new();
        let mut s = Streamer::new();
        store.insert(Chunk::empty(0, 0));
        s.on_chunk((0, 0));
        assert!(
            s.take_mesh_jobs(&store, (0, 0), 4).is_empty(),
            "a chunk with no neighbours was meshed"
        );
        for dz in -1..=1 {
            for dx in -1..=1 {
                if (dx, dz) != (0, 0) {
                    store.insert(Chunk::empty(dx, dz));
                    s.on_chunk((dx, dz));
                }
            }
        }
        let jobs = s.take_mesh_jobs(&store, (0, 0), 8);
        assert!(jobs.contains(&(0, 0)));
    }

    #[test]
    fn the_mesh_budget_is_respected() {
        let mut store = ChunkStore::new();
        let mut s = Streamer::new();
        for dz in -2..=2 {
            for dx in -2..=2 {
                store.insert(Chunk::empty(dx, dz));
                s.on_chunk((dx, dz));
            }
        }
        assert_eq!(s.take_mesh_jobs(&store, (0, 0), 2).len(), 2);
        assert!(s.dirty_len() > 0, "the budget took everything");
    }

    #[test]
    fn a_chunk_that_arrives_remeshes_its_meshed_neighbours() {
        let mut store = ChunkStore::new();
        let mut s = Streamer::new();
        for dz in -1..=1 {
            for dx in -1..=1 {
                store.insert(Chunk::empty(dx, dz));
                s.on_chunk((dx, dz));
            }
        }
        while !s.take_mesh_jobs(&store, (0, 0), 16).is_empty() {}
        assert_eq!(s.mesh_count((0, 0)), 1, "the middle chunk was not meshed");
        // The chunk at (1,1) arrives again — an edit, say. Its meshed
        // neighbours must be re-meshed, because their light belongs to the
        // blocks next door.
        s.on_chunk((1, 1));
        let jobs = s.take_mesh_jobs(&store, (0, 0), 16);
        assert!(
            jobs.contains(&(0, 0)),
            "a meshed neighbour was not re-meshed"
        );
    }

    #[test]
    fn a_chunk_at_the_edge_of_the_world_is_meshed_without_its_neighbours() {
        // The ring beyond the wanted square will never have all eight
        // neighbours; waiting for them would leave a hole for ever.
        let mut store = ChunkStore::new();
        let mut s = Streamer::new();
        store.insert(Chunk::empty(9, 0));
        s.on_chunk((9, 0));
        let jobs = s.take_mesh_jobs(&store, (0, 0), 4);
        assert_eq!(jobs, vec![(9, 0)]);
    }

    #[test]
    fn an_edit_dirties_the_chunk_and_its_neighbours() {
        let mut s = Streamer::new();
        s.on_edit((3, -2));
        assert_eq!(s.dirty_len(), 9);
    }

    #[test]
    fn chunks_beyond_the_keep_radius_are_dropped() {
        let s = Streamer::new();
        // The keep radius is WANT_RADIUS + KEEP_EXTRA (D89: 3 + 1 = 4), so
        // chunks exactly at it are kept and one past it are dropped.
        let held: Vec<(i32, i32)> = vec![(0, 0), (4, 0), (5, 0), (0, -5)];
        let drop = s.to_drop((0, 0), &held);
        assert_eq!(drop, vec![(5, 0), (0, -5)]);
    }

    #[test]
    fn a_dropped_chunk_is_forgotten() {
        let mut s = Streamer::new();
        s.on_chunk((5, 5));
        s.on_drop((5, 5));
        assert_eq!(s.dirty_len(), 0);
        assert_eq!(s.mesh_count((5, 5)), 0);
    }

    #[test]
    fn the_stats_count_what_the_streamer_is_doing() {
        let store = store_with(&[(0, 0), (1, 0)]);
        let mut s = Streamer::new();
        s.on_chunk((0, 0));
        let stats = s.stats(&store);
        assert_eq!(stats.held, 2);
        assert_eq!(stats.dirty, 1);
        assert_eq!(stats.meshed, 0);
    }

    #[test]
    fn a_chunk_with_missing_neighbours_is_counted() {
        let store = store_with(&[(0, 0)]);
        assert_eq!(missing_neighbours(&store, (0, 0)), 8);
        assert!(!neighbours_present(&store, (0, 0)));
    }

    #[test]
    fn a_chunk_is_meshed_at_most_twice_while_nothing_changes() {
        // D26's rule: a chunk is re-meshed at most once after it first
        // arrives, when the last of its eight neighbours turns up.
        let mut store = ChunkStore::new();
        let mut s = Streamer::new();
        store.insert(Chunk::empty(0, 0));
        s.on_chunk((0, 0));
        for dz in -1..=1 {
            for dx in -1..=1 {
                if (dx, dz) != (0, 0) {
                    store.insert(Chunk::empty(dx, dz));
                    s.on_chunk((dx, dz));
                }
            }
        }
        while !s.take_mesh_jobs(&store, (0, 0), 8).is_empty() {}
        assert!(
            s.mesh_count((0, 0)) <= 2,
            "meshed {} times",
            s.mesh_count((0, 0))
        );
    }
}
