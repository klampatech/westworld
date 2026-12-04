//! A rectangular region of blocks, used to light a chunk from its
//! neighbourhood.
//!
//! Light crosses chunk borders, so a chunk cannot be lit from itself: the
//! sky light that reaches a cell under an overhang may have entered two
//! chunks away. The server lights a chunk from a **padded region** — the
//! chunk plus one chunk of margin on every side — and ships the central
//! part (D26's rule that the light is computed across the border, and the
//! stack's rule that the server computes it).

use westworld_core::blocks::is_opaque;
use westworld_core::BlockId;

use westworld_core::CHUNK_H;

/// A region of blocks, column-major: `y` varies fastest, so a column scan is
/// a contiguous slice.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// World x of the region's minimum corner.
    pub x0: i32,
    /// World z of the region's minimum corner.
    pub z0: i32,
    pub w: usize,
    pub d: usize,
    pub blocks: Vec<BlockId>,
}

impl Region {
    pub fn new(x0: i32, z0: i32, w: usize, d: usize) -> Self {
        Self {
            x0,
            z0,
            w,
            d,
            blocks: vec![0; w * d * CHUNK_H],
        }
    }

    #[inline]
    pub fn index(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.w + x) * CHUNK_H + y
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockId {
        self.blocks[self.index(x, y, z)]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, id: BlockId) {
        let i = self.index(x, y, z);
        self.blocks[i] = id;
    }

    /// The y of the highest opaque block in this column, or `None` when the
    /// column is empty all the way down.
    pub fn top_opaque(&self, x: usize, z: usize) -> Option<usize> {
        let base = (z * self.w + x) * CHUNK_H;
        (0..CHUNK_H)
            .rev()
            .find(|&y| is_opaque(self.blocks[base + y]))
    }

    /// Sky light for the whole region, 0..=15 per cell, same layout as the
    /// blocks.
    ///
    /// Cells with a clear view of the sky are 15; light spreads from them
    /// and loses one level per block, which is what puts a gradient under an
    /// overhang and into a dug hole.
    pub fn sky_light(&self) -> Vec<u8> {
        let mut light = vec![0u8; self.blocks.len()];
        let mut queue: Vec<u32> = Vec::new();

        // 1. Direct sky: everything above a column's highest opaque block.
        let mut highest = 0usize;
        for z in 0..self.d {
            for x in 0..self.w {
                let base = (z * self.w + x) * CHUNK_H;
                let top = self.top_opaque(x, z);
                let open_to = match top {
                    Some(t) => {
                        highest = highest.max(t);
                        t + 1
                    }
                    None => 0,
                };
                for y in open_to..CHUNK_H {
                    light[base + y] = 15;
                }
            }
        }

        // 2. Seed the flood from every lit cell that has a darker, open
        //    neighbour. Only cells at or below the highest ground can have
        //    one, so the sky above the country is never queued.
        let ceiling = (highest + 2).min(CHUNK_H);
        for z in 0..self.d {
            for x in 0..self.w {
                let base = (z * self.w + x) * CHUNK_H;
                for y in 0..ceiling {
                    if light[base + y] != 15 {
                        continue;
                    }
                    let mut seeds = false;
                    for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let nx = x as i32 + dx;
                        let nz = z as i32 + dz;
                        if nx < 0 || nz < 0 || nx as usize >= self.w || nz as usize >= self.d {
                            continue;
                        }
                        let n = self.index(nx as usize, y, nz as usize);
                        if light[n] < 14 && !is_opaque(self.blocks[n]) {
                            seeds = true;
                            break;
                        }
                    }
                    if !seeds && y > 0 {
                        let n = base + y - 1;
                        if light[n] < 14 && !is_opaque(self.blocks[n]) {
                            seeds = true;
                        }
                    }
                    if seeds {
                        queue.push((base + y) as u32);
                    }
                }
            }
        }

        // 3. Flood. Breadth-first, one level per step, so the first value to
        //    reach a cell is the brightest one.
        let mut head = 0usize;
        while head < queue.len() {
            let i = queue[head] as usize;
            head += 1;
            let level = light[i];
            if level <= 1 {
                continue;
            }
            let y = i % CHUNK_H;
            let col = i / CHUNK_H;
            let x = col % self.w;
            let z = col / self.w;
            let next = level - 1;
            let visit = |n: usize, light: &mut Vec<u8>, queue: &mut Vec<u32>| {
                if !is_opaque(self.blocks[n]) && light[n] < next {
                    light[n] = next;
                    queue.push(n as u32);
                }
            };
            if x + 1 < self.w {
                visit(i + CHUNK_H, &mut light, &mut queue);
            }
            if x > 0 {
                visit(i - CHUNK_H, &mut light, &mut queue);
            }
            if z + 1 < self.d {
                visit(i + self.w * CHUNK_H, &mut light, &mut queue);
            }
            if z > 0 {
                visit(i - self.w * CHUNK_H, &mut light, &mut queue);
            }
            if y + 1 < CHUNK_H {
                visit(i + 1, &mut light, &mut queue);
            }
            if y > 0 {
                visit(i - 1, &mut light, &mut queue);
            }
        }

        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    fn flat_region(w: usize, d: usize, ground: usize) -> Region {
        let mut r = Region::new(0, 0, w, d);
        let stone = block_id("red_sandstone");
        for z in 0..d {
            for x in 0..w {
                for y in 0..=ground {
                    r.set(x, y, z, stone);
                }
            }
        }
        r
    }

    #[test]
    fn open_sky_is_fifteen() {
        let r = flat_region(4, 4, 10);
        let light = r.sky_light();
        for z in 0..4 {
            for x in 0..4 {
                for y in 12..CHUNK_H {
                    assert_eq!(light[r.index(x, y, z)], 15);
                }
            }
        }
    }

    #[test]
    fn the_ground_itself_is_dark() {
        let r = flat_region(4, 4, 10);
        let light = r.sky_light();
        for z in 0..4 {
            for x in 0..4 {
                assert_eq!(light[r.index(x, 10, z)], 0, "solid rock is lit");
            }
        }
    }

    #[test]
    fn under_an_overhang_the_light_falls_away_from_the_edge() {
        // A slab over the western half of the region: the cells under it are
        // lit only by light coming in from the open eastern side, one level
        // per block.
        let mut r = flat_region(8, 4, 10);
        let stone = block_id("red_sandstone");
        for z in 0..4 {
            for x in 0..4 {
                r.set(x, 14, z, stone);
            }
        }
        let light = r.sky_light();
        let at = |x: usize| light[r.index(x, 13, 1)];
        // The cell under the slab's eastern edge is one step from open sky.
        assert_eq!(at(3), 14, "the edge cell is not one step from the sky");
        // And it falls away westward, one level a block.
        assert_eq!(at(2), 13);
        assert_eq!(at(1), 12);
        assert_eq!(at(0), 11);
    }

    #[test]
    fn a_tunnel_into_the_ground_darkens_with_distance() {
        // A horizontal drive into a cliff: the mouth sees the sky and the
        // far end is dark. (A one-block vertical shaft would be sky-lit all
        // the way down, which is why this is a tunnel.)
        let mut r = flat_region(8, 3, 20);
        let air = 0u16;
        for x in 1..7 {
            r.set(x, 10, 1, air);
        }
        // Open the mouth to the sky at the west end.
        for y in 10..=20 {
            r.set(0, y, 1, air);
        }
        let light = r.sky_light();
        let mouth = light[r.index(0, 10, 1)];
        let middle = light[r.index(3, 10, 1)];
        let far = light[r.index(6, 10, 1)];
        assert_eq!(mouth, 15, "the mouth of the tunnel is not sky-lit");
        assert!(
            middle < mouth,
            "the middle of the tunnel is as bright as the mouth"
        );
        assert!(far < middle, "the far end is as bright as the middle");
        assert!(far > 0, "the far end is black rather than dim");
    }

    #[test]
    fn light_never_increases_into_the_ground() {
        let mut r = flat_region(6, 6, 12);
        let stone = block_id("red_sandstone");
        r.set(3, 15, 3, stone);
        r.set(3, 16, 3, stone);
        let light = r.sky_light();
        for (i, l) in light.iter().enumerate() {
            if is_opaque(r.blocks[i]) {
                assert_eq!(*l, 0, "an opaque cell carries light");
            }
        }
    }

    #[test]
    fn light_crosses_a_region_border_rather_than_stopping_at_it() {
        // The same world lit in one region and in two halves must agree in
        // the middle: this is the property that makes chunk lighting seamless.
        let mut whole = flat_region(8, 4, 10);
        let stone = block_id("red_sandstone");
        for z in 0..4 {
            for x in 2..6 {
                whole.set(x, 14, z, stone);
            }
        }
        let full = whole.sky_light();

        // The left half alone, with no knowledge of the right half.
        let mut left = Region::new(0, 0, 4, 4);
        for z in 0..4 {
            for x in 0..4 {
                for y in 0..CHUNK_H {
                    left.set(x, y, z, whole.get(x, y, z));
                }
            }
        }
        let left_light = left.sky_light();

        // The cell at x=3 is under the slab in both; the two must agree,
        // because in both cases the nearest open sky is to the west.
        for y in 11..14 {
            assert_eq!(
                left_light[left.index(3, y, 1)],
                full[whole.index(3, y, 1)],
                "light at y={y} differs across the border"
            );
        }
    }

    #[test]
    fn a_region_of_air_is_fully_lit() {
        let r = Region::new(0, 0, 3, 3);
        let light = r.sky_light();
        assert!(light.iter().all(|&l| l == 15));
    }
}
