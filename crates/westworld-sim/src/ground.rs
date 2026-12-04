//! The ground: the collision of a chunk, built from its blocks.
//!
//! The ground **is** the collision (D33): a chunk that arrives brings its
//! ground with it and a chunk that goes takes its ground away, and a chunk
//! that changes brings a new ground. The shape is a **stack of solid runs**
//! per column (D34), so air under a lintel is air.

use westworld_core::wire::CHUNK_H;
use westworld_core::{is_solid, BlockId, CHUNK_W};

/// One run of solid blocks in a column: `y0..=y1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroundRun {
    pub x: usize,
    pub z: usize,
    pub y0: usize,
    pub y1: usize,
}

/// The runs of one chunk, ready to become colliders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChunkGround {
    pub runs: Vec<GroundRun>,
}

impl ChunkGround {
    /// The runs of a chunk's block array (column-major: `y` varies fastest).
    pub fn from_blocks(blocks: &[BlockId]) -> Self {
        let mut runs = Vec::new();
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                let base = (z * CHUNK_W + x) * CHUNK_H;
                let mut start: Option<usize> = None;
                for y in 0..CHUNK_H {
                    let solid = is_solid(blocks[base + y]);
                    match (solid, start) {
                        (true, None) => start = Some(y),
                        (false, Some(s)) => {
                            runs.push(GroundRun {
                                x,
                                z,
                                y0: s,
                                y1: y - 1,
                            });
                            start = None;
                        }
                        _ => {}
                    }
                }
                if let Some(s) = start {
                    runs.push(GroundRun {
                        x,
                        z,
                        y0: s,
                        y1: CHUNK_H - 1,
                    });
                }
            }
        }
        Self { runs }
    }

    /// Is the cell at this local position solid?
    pub fn solid_at(&self, x: usize, y: usize, z: usize) -> bool {
        self.runs
            .iter()
            .any(|r| r.x == x && r.z == z && y >= r.y0 && y <= r.y1)
    }

    /// The centre and half-extents of a run, in chunk-local coordinates with
    /// the chunk's origin at its minimum corner.
    pub fn run_box(r: &GroundRun) -> ([f32; 3], [f32; 3]) {
        let h = (r.y1 - r.y0 + 1) as f32;
        (
            [r.x as f32 + 0.5, r.y0 as f32 + h * 0.5, r.z as f32 + 0.5],
            [0.5, h * 0.5, 0.5],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    fn blocks_with_ground(height: usize) -> Vec<BlockId> {
        let mut blocks = vec![0u16; CHUNK_W * CHUNK_W * CHUNK_H];
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                for y in 0..=height {
                    blocks[(z * CHUNK_W + x) * CHUNK_H + y] = stone;
                }
            }
        }
        blocks
    }

    #[test]
    fn flat_ground_is_one_run_a_column() {
        // The whole point of the simplification was that it is cheap.
        let ground = ChunkGround::from_blocks(&blocks_with_ground(40));
        assert_eq!(ground.runs.len(), CHUNK_W * CHUNK_W);
    }

    #[test]
    fn a_floating_block_is_its_own_run_and_the_air_below_stays_air() {
        let mut blocks = blocks_with_ground(40);
        let stone = block_id("red_sandstone");
        // An arch: a lintel at y=44..=45 above column (3, 3), air beneath.
        for y in 44..=45 {
            blocks[(3 * CHUNK_W + 3) * CHUNK_H + y] = stone;
        }
        let ground = ChunkGround::from_blocks(&blocks);
        let column: Vec<&GroundRun> = ground
            .runs
            .iter()
            .filter(|r| r.x == 3 && r.z == 3)
            .collect();
        assert_eq!(column.len(), 2, "the lintel did not become its own run");
        assert_eq!(column[0].y1, 40);
        assert_eq!(column[1].y0, 44);
        assert_eq!(column[1].y1, 45);
        // And the air under it is air.
        assert!(!ground.solid_at(3, 42, 3));
        assert!(ground.solid_at(3, 44, 3));
    }

    #[test]
    fn a_dug_hole_is_a_hole() {
        let mut blocks = blocks_with_ground(40);
        for y in 30..=40 {
            blocks[(5 * CHUNK_W + 5) * CHUNK_H + y] = 0;
        }
        let ground = ChunkGround::from_blocks(&blocks);
        assert!(!ground.solid_at(5, 40, 5));
        assert!(ground.solid_at(5, 29, 5));
    }

    #[test]
    fn a_run_box_is_the_right_size() {
        let r = GroundRun {
            x: 2,
            z: 7,
            y0: 10,
            y1: 19,
        };
        let (centre, half) = ChunkGround::run_box(&r);
        assert_eq!(centre, [2.5, 15.0, 7.5]);
        assert_eq!(half, [0.5, 5.0, 0.5]);
    }

    #[test]
    fn an_empty_chunk_has_no_runs() {
        let ground = ChunkGround::from_blocks(&vec![0u16; CHUNK_W * CHUNK_W * CHUNK_H]);
        assert!(ground.runs.is_empty());
    }
}
