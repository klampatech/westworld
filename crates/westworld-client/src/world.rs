//! The client's copy of the world: chunks that arrived from the server.
//!
//! The client **owns nothing** (D24): every chunk in here came down the wire
//! from the server, and the client only turns them into geometry. A chunk
//! that is not here is not guessed at — it is air, and the streaming rules
//! in `stream.rs` are what make sure the camera is not standing next to one.

use std::collections::HashMap;
use std::sync::Arc;

use westworld_core::{is_opaque, is_solid, BlockId, Chunk, CHUNK_H, CHUNK_W};

#[derive(Default)]
pub struct ChunkStore {
    chunks: HashMap<(i32, i32), Arc<Chunk>>,
}

impl ChunkStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, chunk: Chunk) -> Arc<Chunk> {
        let key = (chunk.cx, chunk.cz);
        let arc = Arc::new(chunk);
        self.chunks.insert(key, Arc::clone(&arc));
        arc
    }

    pub fn remove(&mut self, cx: i32, cz: i32) {
        self.chunks.remove(&(cx, cz));
    }

    pub fn get(&self, cx: i32, cz: i32) -> Option<&Arc<Chunk>> {
        self.chunks.get(&(cx, cz))
    }

    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    /// Does the client hold the chunk this column is in?
    pub fn has(&self, x: i32, z: i32) -> bool {
        self.chunks
            .contains_key(&(x.div_euclid(CHUNK_W as i32), z.div_euclid(CHUNK_W as i32)))
    }

    pub fn keys(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.chunks.keys().copied()
    }

    /// The block at a world position. Outside the chunks the client holds,
    /// and above the top of the world, the answer is air; below the bottom
    /// it is solid, so nothing is ever drawn under the world.
    pub fn block(&self, x: i32, y: i32, z: i32) -> BlockId {
        if y < 0 {
            return 1;
        }
        if y >= CHUNK_H as i32 {
            return 0;
        }
        let Some(chunk) = self
            .chunks
            .get(&(x.div_euclid(CHUNK_W as i32), z.div_euclid(CHUNK_W as i32)))
        else {
            return 0;
        };
        chunk.get(
            x.rem_euclid(CHUNK_W as i32) as usize,
            y as usize,
            z.rem_euclid(CHUNK_W as i32) as usize,
        )
    }

    /// The sky light at a world position. A cell the client has not been
    /// told about is open sky rather than dark: a shadow that reaches into
    /// a chunk that has not arrived yet must not paint a black wall.
    pub fn light(&self, x: i32, y: i32, z: i32) -> u8 {
        if y < 0 {
            return 0;
        }
        if y >= CHUNK_H as i32 {
            return 15;
        }
        let Some(chunk) = self
            .chunks
            .get(&(x.div_euclid(CHUNK_W as i32), z.div_euclid(CHUNK_W as i32)))
        else {
            return 15;
        };
        chunk.light_at(
            x.rem_euclid(CHUNK_W as i32) as usize,
            y as usize,
            z.rem_euclid(CHUNK_W as i32) as usize,
        )
    }

    pub fn opaque(&self, x: i32, y: i32, z: i32) -> bool {
        is_opaque(self.block(x, y, z))
    }

    pub fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        is_solid(self.block(x, y, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    fn chunk_with(cx: i32, cz: i32, f: impl Fn(usize, usize, usize) -> BlockId) -> Chunk {
        let mut c = Chunk::empty(cx, cz);
        for y in 0..CHUNK_H {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.set(x, y, z, f(x, y, z));
                }
            }
        }
        c
    }

    #[test]
    fn a_block_outside_the_chunks_is_air() {
        let mut store = ChunkStore::new();
        store.insert(chunk_with(0, 0, |_, y, _| if y < 4 { 1 } else { 0 }));
        assert_eq!(store.block(0, 0, 0), 1);
        assert_eq!(store.block(100, 0, 0), 0);
        assert_eq!(store.block(0, 300, 0), 0);
    }

    #[test]
    fn below_the_world_is_solid_and_above_it_is_air() {
        let store = ChunkStore::new();
        assert!(store.solid(0, -1, 0));
        assert!(!store.solid(0, CHUNK_H as i32, 0));
        assert_eq!(store.light(0, CHUNK_H as i32, 0), 15);
    }

    #[test]
    fn a_cell_the_client_was_not_told_about_is_open_sky() {
        let store = ChunkStore::new();
        assert_eq!(store.light(500, 40, 500), 15);
    }

    #[test]
    fn a_chunk_is_replaced_not_duplicated() {
        let mut store = ChunkStore::new();
        store.insert(chunk_with(1, 2, |_, _, _| 0));
        store.insert(chunk_with(1, 2, |_, _, _| block_id("plank")));
        assert_eq!(store.len(), 1);
        assert_eq!(store.block(16, 10, 32), block_id("plank"));
    }

    #[test]
    fn removing_a_chunk_takes_its_blocks_away() {
        let mut store = ChunkStore::new();
        store.insert(chunk_with(0, 0, |_, _, _| 1));
        assert_eq!(store.block(3, 3, 3), 1);
        store.remove(0, 0);
        assert_eq!(store.block(3, 3, 3), 0);
    }

    #[test]
    fn negative_coordinates_land_in_the_right_chunk() {
        let mut store = ChunkStore::new();
        store.insert(chunk_with(-1, -1, |_, _, _| 7));
        assert_eq!(store.block(-1, 5, -1), 7);
        assert_eq!(store.block(-16, 5, -16), 7);
        assert_eq!(store.block(0, 5, 0), 0);
    }
}
