//! The voxel ray: what block is the crosshair on?
//!
//! It is an Amanatides and Woo traversal — it steps from cell boundary to
//! cell boundary instead of sampling along the ray and hoping to hit
//! something thin. It is a pure function of the world the client was sent,
//! so it is tested without a browser (D32).

use westworld_core::is_solid;

use crate::world::ChunkStore;

/// What the ray found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The block that was hit.
    pub block: [i32; 3],
    /// The face the ray came in through, as a unit normal.
    pub face: [i32; 3],
    /// The cell a new block would go in: the hit block, pushed out through
    /// the face.
    pub place: [i32; 3],
    /// How far along the ray the hit is.
    pub distance: f32,
}

/// Cast a ray through the world the client holds.
///
/// The ray stops at `max` blocks, and it stops at the edge of the world the
/// client was told about: a cell in a chunk that has not arrived is not
/// guessed at.
pub fn ray_cast(store: &ChunkStore, origin: [f32; 3], dir: [f32; 3], max: f32) -> Option<Hit> {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if len < 1e-9 {
        return None;
    }
    let d = [dir[0] / len, dir[1] / len, dir[2] / len];
    let mut cell = [
        origin[0].floor() as i32,
        origin[1].floor() as i32,
        origin[2].floor() as i32,
    ];
    let step = [
        if d[0] > 0.0 { 1 } else { -1 },
        if d[1] > 0.0 { 1 } else { -1 },
        if d[2] > 0.0 { 1 } else { -1 },
    ];
    let t_delta = [
        if d[0].abs() < 1e-9 {
            f32::INFINITY
        } else {
            (1.0 / d[0]).abs()
        },
        if d[1].abs() < 1e-9 {
            f32::INFINITY
        } else {
            (1.0 / d[1]).abs()
        },
        if d[2].abs() < 1e-9 {
            f32::INFINITY
        } else {
            (1.0 / d[2]).abs()
        },
    ];
    let mut t_max = [0.0f32; 3];
    for axis in 0..3 {
        t_max[axis] = if d[axis].abs() < 1e-9 {
            f32::INFINITY
        } else {
            let boundary = if step[axis] > 0 {
                cell[axis] as f32 + 1.0
            } else {
                cell[axis] as f32
            };
            (boundary - origin[axis]) / d[axis]
        };
    }

    // The cell the ray starts in is not a hit — the eye is inside it.
    loop {
        let axis = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
            0
        } else if t_max[1] <= t_max[2] {
            1
        } else {
            2
        };
        let t = t_max[axis];
        if t > max {
            return None;
        }
        cell[axis] += step[axis];
        t_max[axis] += t_delta[axis];
        let mut face = [0, 0, 0];
        face[axis] = -step[axis];

        // The edge of the world the client was told about.
        if !store.has(cell[0], cell[2]) {
            return None;
        }
        if is_solid(store.block(cell[0], cell[1], cell[2])) {
            return Some(Hit {
                block: cell,
                face,
                place: [cell[0] + face[0], cell[1] + face[1], cell[2] + face[2]],
                distance: t,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::{block_id, Chunk, CHUNK_H, CHUNK_W};

    fn store_with(cells: &[([i32; 3], u16)]) -> ChunkStore {
        let mut store = ChunkStore::new();
        for cx in -2..=2 {
            for cz in -2..=2 {
                store.insert(Chunk::empty(cx, cz));
            }
        }
        // Write through the store's chunks by rebuilding them.
        let mut chunks: Vec<Chunk> = Vec::new();
        for cx in -2..=2 {
            for cz in -2..=2 {
                chunks.push(Chunk::empty(cx, cz));
            }
        }
        for (cell, id) in cells {
            let cx = cell[0].div_euclid(CHUNK_W as i32);
            let cz = cell[2].div_euclid(CHUNK_W as i32);
            let chunk = chunks
                .iter_mut()
                .find(|c| c.cx == cx && c.cz == cz)
                .expect("the chunk is in range");
            chunk.set(
                cell[0].rem_euclid(CHUNK_W as i32) as usize,
                cell[1] as usize,
                cell[2].rem_euclid(CHUNK_W as i32) as usize,
                *id,
            );
        }
        let mut store = ChunkStore::new();
        for c in chunks {
            store.insert(c);
        }
        store
    }

    #[test]
    fn a_ray_finds_the_block_it_is_pointed_at() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone)]);
        let hit = ray_cast(&store, [8.5, 45.0, 8.5], [0.0, -1.0, 0.0], 10.0).expect("a hit");
        assert_eq!(hit.block, [8, 40, 8]);
        assert_eq!(hit.face, [0, 1, 0], "the ray came in through the top");
        assert_eq!(hit.place, [8, 41, 8]);
        assert!((hit.distance - 4.0).abs() < 1e-4);
    }

    #[test]
    fn a_ray_pointed_away_misses() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone)]);
        assert_eq!(
            ray_cast(&store, [8.5, 45.0, 8.5], [0.0, 1.0, 0.0], 10.0),
            None
        );
    }

    #[test]
    fn a_ray_stops_at_the_distance_it_was_given() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone)]);
        assert_eq!(
            ray_cast(&store, [8.5, 45.0, 8.5], [0.0, -1.0, 0.0], 3.0),
            None
        );
        assert!(ray_cast(&store, [8.5, 45.0, 8.5], [0.0, -1.0, 0.0], 5.0).is_some());
    }

    #[test]
    fn the_face_is_the_one_the_ray_came_in_through() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone)]);
        // From the west, looking east: the face is the block's west face.
        let hit = ray_cast(&store, [4.5, 40.5, 8.5], [1.0, 0.0, 0.0], 10.0).expect("a hit");
        assert_eq!(hit.face, [-1, 0, 0]);
        assert_eq!(
            hit.place,
            [7, 40, 8],
            "a new block goes in front of the face"
        );
    }

    #[test]
    fn a_diagonal_ray_reports_the_face_it_crossed() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone)]);
        let hit = ray_cast(&store, [6.5, 44.5, 8.5], [1.0, -2.0, 0.0], 10.0).expect("a hit");
        assert_eq!(hit.block, [8, 40, 8]);
        assert_eq!(
            hit.face,
            [0, 1, 0],
            "a steep ray still enters through the top"
        );
    }

    #[test]
    fn the_ray_stops_at_the_edge_of_the_world_the_client_was_told_about() {
        // A block two chunks away, in a chunk the client does not hold. The
        // ray must not report a hit in a world it was never shown.
        let mut store = ChunkStore::new();
        store.insert(Chunk::empty(0, 0));
        let mut far = Chunk::empty(2, 0);
        far.set(0, 40, 8, block_id("red_sandstone"));
        let alone = ray_cast(&store, [8.5, 40.5, 8.5], [1.0, 0.0, 0.0], 60.0);
        assert_eq!(
            alone, None,
            "the ray reported a block in a chunk it does not have"
        );

        // The control: with the chunk in hand, the same ray finds it.
        store.insert(Chunk::empty(1, 0));
        store.insert(far);
        let hit = ray_cast(&store, [8.5, 40.5, 8.5], [1.0, 0.0, 0.0], 60.0).expect("a hit");
        assert_eq!(hit.block, [32, 40, 8]);
    }

    #[test]
    fn water_is_not_something_to_break() {
        let store = store_with(&[([8, 40, 8], block_id("water"))]);
        assert_eq!(
            ray_cast(&store, [8.5, 45.0, 8.5], [0.0, -1.0, 0.0], 10.0),
            None
        );
    }

    #[test]
    fn a_ray_with_no_direction_is_not_a_ray() {
        let store = store_with(&[]);
        assert_eq!(
            ray_cast(&store, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 10.0),
            None
        );
    }

    #[test]
    fn the_ray_finds_the_first_block_not_the_last() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone), ([8, 41, 8], stone)]);
        let hit = ray_cast(&store, [8.5, 45.0, 8.5], [0.0, -1.0, 0.0], 10.0).expect("a hit");
        assert_eq!(hit.block, [8, 41, 8]);
    }

    #[test]
    fn the_eye_is_never_inside_a_hit() {
        let stone = block_id("red_sandstone");
        let store = store_with(&[([8, 40, 8], stone)]);
        // The eye is inside the block: the ray leaves it and must not report
        // the block it started in.
        let hit = ray_cast(&store, [8.5, 40.5, 8.5], [0.0, 1.0, 0.0], 10.0);
        assert_eq!(hit, None);
        let _ = CHUNK_H;
    }
}
