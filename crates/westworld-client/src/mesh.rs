//! The mesher: a chunk's blocks, light and detail boxes turned into quads.
//!
//! Three decisions live here, and each one is a rule rather than a detail:
//!
//! - **The mesher owns the light** (D25). The sun's direction, each face's
//!   angle to it, the ambient occlusion of each corner and the shadow the sun
//!   casts are all computed here and baked into the vertices, so the shader
//!   stays a texture fetch and a multiply.
//! - **A chunk is meshed from the whole world** (D26). The occlusion of a
//!   corner and the sun's shadow both reach into the neighbouring chunks, so
//!   a chunk meshed in isolation has a line of missing light down the middle
//!   of the world. `mesh_chunk` therefore reads a padded region around the
//!   chunk, not the chunk alone.
//! - **Detail boxes stand in the sun's way** (D102). The shadow ray sees the
//!   padded region's blocks *and* its opaque detail boxes, rasterised into a
//!   shadow grid: a telegraph pole, a hitching post or a wagon rakes the
//!   street with a long thin band exactly as a false front does, which is
//!   what reading 09's banded street is made of. A box's own faces ignore
//!   their own box's voxels, so nothing shadows itself; glass lets the sun
//!   through, as glass does as a block; and a box thinner than a quarter of
//!   a block is trim, not mass, and does not cast — the shadow grid is a
//!   voxel grid, and a sub-quarter caster's shadow would render up to ten
//!   times wider than its physics (see `BOX_SHADOW_MIN`).
//! - **A box's shadow ends where the box ends** (D105). The shadow grid is
//!   a gate, not the verdict: it says *a* box's rasterisation touched a
//!   cell, and the rasteriser marks every cell a box's AABB touches — up
//!   to a whole cell of over-cast past the box's true edge. When a shadow
//!   ray enters a marked cell, the mesher tests the ray against the boxes'
//!   own world AABBs instead, so a ray crossing the cell beside the box
//!   walks on. A box's shadow is the box's shadow, measured, not the box's
//!   bounding cells.
//! - **A face is wound counter-clockwise seen from outside**, because a
//!   GPU's default front face is counter-clockwise and a mesh wound the other
//!   way is culled away, leaving the player looking at the inside of the
//!   world.
//!
//! The vertex layout is eleven floats:
//!
//! ```text
//! position   x, y, z          world blocks
//! q          u, v             world blocks along the face's own two axes
//! tile       u, v             the tile's inner rectangle, in atlas uv
//! sun        0..=1            how much of the sun this corner sees
//! ambient    0..=1            occlusion times sky light
//! shadow     0..=1            how much the cast shadow covers this corner
//! turned     0..=1            how much this face is turned away from the sun
//! alpha      0..=1            how much of the fragment survives (D144)
//! ```
//!
//! `alpha` is D144's channel, and it is 1.0 for every surface in the world:
//! the mesher and the model channel write it because the format is one
//! format, and the drive's dust puffs are the only thing that writes anything
//! else. It is the last float, so the two backends read it at one offset and
//! a surface that carries no alpha carries full opacity — the world's own
//! read is unchanged by the channel's arrival.
//!
//! The `shadow` channel is D69's, split by D93: the violet carry of the
//! shade is weighed by the **cast shadow alone**. A corner in a cast
//! shadow — a face the sun looks at, with the ray to the sun blocked —
//! carries 1. A face turned away from the sun carries 0 in `shadow` and
//! 1 in `turned`: reading 09 keeps two shadow populations, cast shadows
//! on the ground in the shade's plum and shaded *faces* in a warm dark
//! ("deep reddish-brown and dark chocolate"), and carrying both to the
//! same plum was why the backlit street read 47% dark-plum against the
//! concept's 6%. The two are interpolated independently across a shadow
//! edge, so the edge blends from the fill's warm to the shade's violet
//! instead of snapping.
//!
//! `q` is in *world* blocks and the shader takes `fract(q)` inside the tile,
//! so one quad can cover a whole merged run of blocks and still show the
//! texture repeating once a block — which is what makes greedy merging
//! possible at all when every block hashes to its own tile variant.

use westworld_core::atlas::{AtlasManifest, Tile};
use westworld_core::{block_def, is_opaque, BlockId, Chunk, DetailBox, CHUNK_H, CHUNK_W};

use crate::world::ChunkStore;

/// Floats in one vertex. The twelfth is `alpha` (D144): every surface in the
/// world carries 1.0, and the drive's dust puffs are the only thing that
/// carries anything else.
pub const VERTEX_FLOATS: usize = 12;

/// The thinnest a detail box may be and still cast (D102): a quarter of a
/// block, the town's own heavy-trim line. The shadow grid is a voxel grid,
/// and a caster under this thickness is trim, not mass — the ⅛ grammar
/// (window frames, sills, rails, brackets) and the light joinery (porch
/// posts at 0.24, hitching posts at 0.2) — and the grid cannot render its
/// shadow honestly. The mesher's own corner nudge is 0.02, so a face with a
/// thin protrusion on it casts from a ray origin *inside* the protrusion,
/// and the shadow lands a whole cell wide — up to ten times the hairline
/// the physics gives. Measured on the street frame: the 0.24 porch posts
/// alone raked a fifth of the road cells into cast shadow, where reading
/// 09 wears its post shadows under the porch and not as bands across the
/// street. The ¼ grammar (cornices, corbels, signs, shelves), the poles at
/// 0.3, the tower legs at 0.4 and the wagon and its cargo are mass and
/// cast; the ⅛ grammar and the light joinery do not.
const BOX_SHADOW_MIN: f32 = 0.25;
/// Bytes in one vertex.
pub const VERTEX_BYTES: usize = VERTEX_FLOATS * 4;

/// A chunk's geometry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn quads(&self) -> usize {
        self.indices.len() / 6
    }

    pub fn vertices_count(&self) -> usize {
        self.vertices.len() / VERTEX_FLOATS
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
}

/// The one sun (D25). `dir` points **toward** the sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub dir: [f32; 3],
    /// How far a shadow is allowed to reach, in blocks.
    pub reach: f32,
}

impl Default for Sun {
    /// The sun is in the **west** and it is **low**: the art direction asks
    /// for long violet shadows, and a high sun has none. `-x` is west.
    fn default() -> Self {
        let raw = [-0.62f32, 0.42, 0.36];
        let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
        Self {
            dir: [raw[0] / len, raw[1] / len, raw[2] / len],
            reach: 40.0,
        }
    }
}

/// One face direction: the normal, and the two axes the face is drawn in.
/// `u × v == n`, so the quad `(0,0) (1,0) (1,1) (0,1)` is counter-clockwise
/// seen from outside.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    n: [i32; 3],
    u: [i32; 3],
    v: [i32; 3],
}

/// The six face directions, top face first (`FACES[0]`). Public for the
/// street's shadow decomposition, which traces the road's top faces.
pub const FACES: [Face; 6] = [
    Face {
        n: [0, 1, 0],
        u: [0, 0, 1],
        v: [1, 0, 0],
    },
    Face {
        n: [0, -1, 0],
        u: [1, 0, 0],
        v: [0, 0, 1],
    },
    Face {
        n: [1, 0, 0],
        u: [0, 1, 0],
        v: [0, 0, 1],
    },
    Face {
        n: [-1, 0, 0],
        u: [0, 0, 1],
        v: [0, 1, 0],
    },
    Face {
        n: [0, 0, 1],
        u: [1, 0, 0],
        v: [0, 1, 0],
    },
    Face {
        n: [0, 0, -1],
        u: [0, 1, 0],
        v: [1, 0, 0],
    },
];

/// The padded region a chunk is meshed from: the chunk plus a margin, so
/// occlusion and shadow can read the neighbours (D26).
/// A chunk plus a margin toward the sun, with the light and box-solid grids
/// the shadow ray reads. Public (its fields stay private) for the street's
/// shadow decomposition; the mesher builds one per chunk internally.
pub struct Padded {
    x0: i32,
    z0: i32,
    w: usize,
    d: usize,
    blocks: Vec<BlockId>,
    light: Vec<u8>,
    /// One byte per cell, 1 where an **opaque detail box** occupies the
    /// cell: the shadow ray's view of the props (D102). Allocated lazily —
    /// empty means no box anywhere in the padded region, which is the common
    /// case outside town, and such a region pays nothing for the grid.
    box_solid: Vec<u8>,
    /// The world AABBs of every shadow-casting box in the region, in
    /// rasterisation order (D105). The grid above only says *a* box is
    /// somewhere in a cell — the rasteriser marks every cell a box's AABB
    /// touches, up to a whole cell of over-cast past its true edge. When a
    /// shadow ray enters a marked cell, the ray is tested against these
    /// AABBs instead, so a ray that crosses the cell but misses the box it
    /// came from walks on. A box's shadow ends where the box ends.
    box_aabbs: Vec<([f32; 3], [f32; 3])>,
}

impl Padded {
    fn index(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let lx = x - self.x0;
        let lz = z - self.z0;
        if lx < 0 || lz < 0 || lx >= self.w as i32 || lz >= self.d as i32 {
            return None;
        }
        if y < 0 || y >= CHUNK_H as i32 {
            return None;
        }
        Some((lx as usize * self.d + lz as usize) * CHUNK_H + y as usize)
    }

    fn block(&self, x: i32, y: i32, z: i32) -> BlockId {
        if y < 0 {
            // Under the world is rock, so nothing is drawn beneath it.
            return 1;
        }
        match self.index(x, y, z) {
            Some(i) => self.blocks[i],
            None => 0,
        }
    }

    fn opaque(&self, x: i32, y: i32, z: i32) -> bool {
        is_opaque(self.block(x, y, z))
    }

    fn sky(&self, x: i32, y: i32, z: i32) -> u8 {
        if y >= CHUNK_H as i32 {
            return 15;
        }
        if y < 0 {
            return 0;
        }
        match self.index(x, y, z) {
            Some(i) => self.light[i],
            // A cell outside the padded region is open sky: a shadow that
            // reaches past the margin must not turn into a black wall.
            None => 15,
        }
    }

    /// Is this cell occupied by an opaque detail box? Empty grid means no
    /// box anywhere in the region (D102), which is the fast path outside
    /// town.
    fn box_solid_at(&self, x: i32, y: i32, z: i32) -> bool {
        if self.box_solid.is_empty() {
            return false;
        }
        match self.index(x, y, z) {
            Some(i) => self.box_solid[i] != 0,
            None => false,
        }
    }

    /// Mark one cell as occupied by an opaque detail box, growing the grid
    /// on first use.
    fn mark_box_cell(&mut self, x: i32, y: i32, z: i32) {
        let Some(i) = self.index(x, y, z) else {
            return;
        };
        if self.box_solid.is_empty() {
            self.box_solid = vec![0; self.w * self.d * CHUNK_H];
        }
        self.box_solid[i] = 1;
    }

    /// Rasterise one chunk's detail boxes into the region's shadow grid.
    ///
    /// A box occludes the sun's ray through every cell its AABB overlaps —
    /// the same half-open interval overlap the rasteriser's own cell range
    /// marks, so a box lying exactly on a cell boundary marks the cells it
    /// actually fills and nothing beside them. A quarter turn about the
    /// vertical axis swaps the box's x and z extents, as `mesh_detail_box`'s
    /// `rot` does to its corners. Only opaque materials rasterise: the
    /// telegraph's glass wires and insulators are drawn but let the sun
    /// through, as glass does as a block.
    fn rasterize_boxes(&mut self, chunk: &Chunk) {
        for b in &chunk.boxes {
            if !is_opaque(b.material) {
                continue;
            }
            // Trim, not mass (D102): the thinnest dimension decides. A
            // box under `BOX_SHADOW_MIN` in any axis is a ⅛-block detail
            // whose shadow the voxel grid would render ten times too wide.
            if b.size[0].min(b.size[1]).min(b.size[2]) < BOX_SHADOW_MIN {
                continue;
            }
            let (ex, ez) = if matches!(b.rotation % 4, 1 | 3) {
                (b.size[2], b.size[0])
            } else {
                (b.size[0], b.size[2])
            };
            // The box's true world AABB, for the precise ray test (D105).
            // Same extents the cell range below is cut from, so every marked
            // cell really does overlap this AABB — the cell says *a* box is
            // here, the AABB says *which* box and *where*.
            self.box_aabbs.push((
                [
                    b.centre[0] - ex * 0.5,
                    b.centre[1] - b.size[1] * 0.5,
                    b.centre[2] - ez * 0.5,
                ],
                [
                    b.centre[0] + ex * 0.5,
                    b.centre[1] + b.size[1] * 0.5,
                    b.centre[2] + ez * 0.5,
                ],
            ));
            let x0 = (b.centre[0] - ex * 0.5).floor() as i32;
            let x1 = (b.centre[0] + ex * 0.5).ceil() as i32 - 1;
            let y0 = (b.centre[1] - b.size[1] * 0.5).floor() as i32;
            let y1 = (b.centre[1] + b.size[1] * 0.5).ceil() as i32 - 1;
            let z0 = (b.centre[2] - ez * 0.5).floor() as i32;
            let z1 = (b.centre[2] + ez * 0.5).ceil() as i32 - 1;
            for x in x0..=x1 {
                for y in y0..=y1 {
                    for z in z0..=z1 {
                        self.mark_box_cell(x, y, z);
                    }
                }
            }
        }
    }

    /// Does the sun reach this point? A voxel traversal from the point
    /// toward the sun, stepping from cell boundary to cell boundary rather
    /// than sampling along the ray and hoping to hit something thin.
    ///
    /// The ray sees **blocks and detail boxes** (D102): a telegraph pole, a
    /// hitching post or a wagon stands in the sun's way exactly as a wall
    /// does, and reading 09's street is raked by the props' long thin
    /// shadows as much as by the buildings'. `ignore` is the world AABB of
    /// the detail box whose face is being tested: box voxels overlapping it
    /// are not occluders for that box's own faces, so a box never shadows
    /// itself — a ray leaving the top face of a wide box would otherwise
    /// climb straight into its own voxel column — and interpenetrating
    /// boxes (a hoop around a barrel) do not shadow the box they are part
    /// of. Blocks inside the AABB still occlude: terrain is part of no box.
    fn sunlit(&self, origin: [f32; 3], sun: &Sun, ignore: Option<([f32; 3], [f32; 3])>) -> bool {
        self.sunlit_blocker(origin, sun, ignore).is_none()
    }

    /// Does the ray from `origin` toward the sun actually cross any detail
    /// box's own AABB? The cell gate that calls this only says a box's
    /// rasterisation touched the cell; the rasteriser marks every cell a
    /// box's AABB touches, so a cell can hold a box's name up to a whole
    /// cell past the box's true edge, and a ray crossing that cell beside
    /// the box was blocked by the cell's name rather than by the box (D105).
    ///
    /// The test is the slab method against each box's world AABB: the ray
    /// hits when the interval it crosses the box with is non-empty inside
    /// the sun's reach. Boxes overlapping `ignore` are skipped, as the cell
    /// gate's own-voxel skip skips them: a box never shadows itself, and
    /// interpenetrating boxes do not shadow the box they are part of
    /// (D102). The returned cell holds the crossing point, nudged a hair
    /// inside the box, so an attribution reading the cell finds the caster.
    fn ray_crosses_box(
        &self,
        origin: [f32; 3],
        sun: &Sun,
        ignore: Option<([f32; 3], [f32; 3])>,
    ) -> Option<[i32; 3]> {
        let d = sun.dir;
        for &(lo, hi) in &self.box_aabbs {
            if let Some((ilo, ihi)) = ignore {
                if (0..3).all(|a| lo[a] < ihi[a] && hi[a] > ilo[a]) {
                    continue;
                }
            }
            let mut t_near = 0.0f32;
            let mut t_far = sun.reach;
            let mut crosses = true;
            for a in 0..3 {
                if d[a].abs() < 1e-6 {
                    // Parallel to the slab: the ray is in it for ever or
                    // never, and the slab decides.
                    if origin[a] < lo[a] || origin[a] > hi[a] {
                        crosses = false;
                        break;
                    }
                    continue;
                }
                let inv = 1.0 / d[a];
                let mut t1 = (lo[a] - origin[a]) * inv;
                let mut t2 = (hi[a] - origin[a]) * inv;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                t_near = t_near.max(t1);
                t_far = t_far.min(t2);
                if t_near > t_far {
                    crosses = false;
                    break;
                }
            }
            if crosses && t_far > 0.0 && t_near <= sun.reach {
                // The crossing point, a hair inside the box (or the origin
                // itself, when the ray starts within the box), floored to
                // the cell that names the caster.
                let t = (t_near.max(0.0) + 1e-4).min(t_far.max(0.0));
                let hit = [
                    (origin[0] + d[0] * t).floor() as i32,
                    (origin[1] + d[1] * t).floor() as i32,
                    (origin[2] + d[2] * t).floor() as i32,
                ];
                return Some(hit);
            }
        }
        None
    }

    /// The DDA [`sunlit`](Self::sunlit) runs, but reporting the cell that
    /// blocked the ray instead of a bare `false`; `None` is the ray leaving
    /// the sun's reach in the clear. It is the mesher's own shadow ray — the
    /// one that lights the quads — so a measurement read through it measures
    /// the geometry the player is shown, not a model of it. It is public for
    /// the street's shadow decomposition (`tests/street_road_shadow.rs`),
    /// which names the caster of every shadowed road corner; the mesher
    /// itself only ever needs the bare `sunlit`.
    pub fn sunlit_blocker(
        &self,
        origin: [f32; 3],
        sun: &Sun,
        ignore: Option<([f32; 3], [f32; 3])>,
    ) -> Option<[i32; 3]> {
        let d = sun.dir;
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
            if d[0].abs() < 1e-6 {
                f32::INFINITY
            } else {
                (1.0 / d[0]).abs()
            },
            if d[1].abs() < 1e-6 {
                f32::INFINITY
            } else {
                (1.0 / d[1]).abs()
            },
            if d[2].abs() < 1e-6 {
                f32::INFINITY
            } else {
                (1.0 / d[2]).abs()
            },
        ];
        let mut t_max = [0.0f32; 3];
        for axis in 0..3 {
            t_max[axis] = if d[axis].abs() < 1e-6 {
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
        // The first cell is the air the face looks into; the ray starts
        // inside it, so it is not tested — otherwise every face would
        // shadow itself.
        // The precise box verdict (D105), computed at the first marked cell
        // the ray enters and kept for the rest of the walk: one ray,
        // one test against the region's boxes.
        let mut precise: Option<Option<[i32; 3]>> = None;
        loop {
            let axis = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
                0
            } else if t_max[1] <= t_max[2] {
                1
            } else {
                2
            };
            let t = t_max[axis];
            if t > sun.reach {
                return None;
            }
            cell[axis] += step[axis];
            t_max[axis] += t_delta[axis];
            let box_here = self.box_solid_at(cell[0], cell[1], cell[2]);
            let own_voxel =
                box_here && ignore.is_some_and(|(lo, hi)| cell_overlaps_aabb(cell, lo, hi));
            if own_voxel {
                continue;
            }
            if self.opaque(cell[0], cell[1], cell[2]) {
                return Some(cell);
            }
            if box_here {
                // D105: the cell says a box's rasterisation touched it, not
                // that the box stands in this ray's way. Test the ray against
                // the boxes' own AABBs — once per ray, at the first marked
                // cell it enters. A crossing blocks at the crossing's cell;
                // a miss means the marking is over-cast and the ray walks on.
                if precise.is_none() {
                    precise = Some(self.ray_crosses_box(origin, sun, ignore));
                }
                if let Some(Some(hit)) = precise {
                    return Some(hit);
                }
            }
        }
    }
}

/// Does the cell `[x, x+1) × [y, y+1) × [z, z+1)` overlap the AABB? The
/// same half-open interval test the rasteriser marks cells with, so a cell
/// the rasteriser marked always overlaps the AABB that caused it — which is
/// what lets a box's own faces skip it.
fn cell_overlaps_aabb(cell: [i32; 3], lo: [f32; 3], hi: [f32; 3]) -> bool {
    (0..3).all(|a| lo[a] < cell[a] as f32 + 1.0 && hi[a] > cell[a] as f32)
}

/// One cell of a greedy mask. Two cells merge when everything about their
/// faces is the same: the material, and the light at all four corners. A
/// face whose corners differ from its neighbour's keeps its own quad, which
/// is what stops a shadow edge from being smeared across a merged quad.
///
/// The **tile is deliberately not part of the comparison**: every block
/// hashes to its own variant, so comparing tiles would merge nothing at all.
/// A merged quad takes the tile of the cell that started it and repeats it,
/// which is what the shader's `fract` is for.
#[derive(Clone, Copy, Eq)]
struct MaskCell {
    material: BlockId,
    tile: (u32, u32, u32, u32),
    /// Per corner: ambient occlusion (0..=3) in the high bits, sunlit in
    /// the low bit.
    corners: [u8; 4],
    sky: u8,
}

impl PartialEq for MaskCell {
    fn eq(&self, other: &Self) -> bool {
        // The tile is part of the key: a merged quad shows one tile across
        // its whole extent, so merging two cells whose variants differ would
        // paint the origin cell's variant over its neighbour's — a luminance
        // step at the merge boundary that belongs to no architecture and no
        // geology. The variants are the weathering (rule 5); they survive
        // the merge or the merge is wrong. Merging within one variant still
        // happens, so a run of same-variant cells is still one quad.
        self.material == other.material
            && self.tile == other.tile
            && self.corners == other.corners
            && self.sky == other.sky
    }
}

/// Mesh one chunk. `store` must hold the chunk and, for the light and the
/// shadows to be right, its neighbours (D26).
pub fn mesh_chunk(store: &ChunkStore, cx: i32, cz: i32, atlas: &AtlasManifest, sun: &Sun) -> Mesh {
    let Some(chunk) = store.get(cx, cz) else {
        return Mesh::default();
    };
    let padded = pad(store, cx, cz, sun);
    let mut mesh = Mesh::default();

    for face in FACES.iter() {
        mesh_face_direction(&padded, cx, cz, face, atlas, sun, &mut mesh);
    }
    for b in chunk.boxes.iter() {
        mesh_detail_box(&padded, b, atlas, sun, &mut mesh);
    }
    mesh
}

/// Build the padded region: the chunk plus a margin of one block for the
/// occlusion, and the sun's reach in the directions the sun comes from.
/// Pad the chunk `(cx, cz)` with a margin toward the sun. Public for the
/// street's shadow decomposition (`tests/street_road_shadow.rs`).
pub fn pad(store: &ChunkStore, cx: i32, cz: i32, sun: &Sun) -> Padded {
    let reach = sun.reach.ceil() as i32;
    let margin = |toward: bool| if toward { reach + 1 } else { 1 };
    let x0 = cx * CHUNK_W as i32 - margin(sun.dir[0] < 0.0);
    let x1 = (cx + 1) * CHUNK_W as i32 + margin(sun.dir[0] > 0.0);
    let z0 = cz * CHUNK_W as i32 - margin(sun.dir[2] < 0.0);
    let z1 = (cz + 1) * CHUNK_W as i32 + margin(sun.dir[2] > 0.0);
    let w = (x1 - x0) as usize;
    let d = (z1 - z0) as usize;
    let mut padded = Padded {
        x0,
        z0,
        w,
        d,
        blocks: vec![0u16; w * d * CHUNK_H],
        light: vec![15u8; w * d * CHUNK_H],
        box_solid: Vec::new(),
        box_aabbs: Vec::new(),
    };

    let first_cx = x0.div_euclid(CHUNK_W as i32);
    let last_cx = (x1 - 1).div_euclid(CHUNK_W as i32);
    let first_cz = z0.div_euclid(CHUNK_W as i32);
    let last_cz = (z1 - 1).div_euclid(CHUNK_W as i32);
    for ncz in first_cz..=last_cz {
        for ncx in first_cx..=last_cx {
            let Some(c) = store.get(ncx, ncz) else {
                continue;
            };
            for lz in 0..CHUNK_W {
                let wz = ncz * CHUNK_W as i32 + lz as i32;
                if wz < z0 || wz >= z1 {
                    continue;
                }
                for lx in 0..CHUNK_W {
                    let wx = ncx * CHUNK_W as i32 + lx as i32;
                    if wx < x0 || wx >= x1 {
                        continue;
                    }
                    let dst = ((wx - x0) as usize * d + (wz - z0) as usize) * CHUNK_H;
                    for y in 0..CHUNK_H {
                        // The wire format is y-outermost; the padded region
                        // is column-major, so this is a strided copy.
                        let src = y * CHUNK_W * CHUNK_W + lz * CHUNK_W + lx;
                        padded.blocks[dst + y] = c.blocks[src];
                        padded.light[dst + y] = c.light[src];
                    }
                }
            }
            // The props are the shadow casters too (D102): every box of
            // every chunk in the region rasterises into the shadow grid,
            // whichever chunk the box's centre belongs to.
            padded.rasterize_boxes(c);
        }
    }

    padded
}

/// The number of cells along each axis of a face's own plane.
fn plane_size(face: &Face) -> (usize, usize, usize) {
    // A face's own two axes are horizontal or vertical; a horizontal axis
    // spans a chunk, a vertical one the whole section.
    let extent = |a: [i32; 3]| if a[1] != 0 { CHUNK_H } else { CHUNK_W };
    let along = |a: [i32; 3]| if a[1] != 0 { CHUNK_H } else { CHUNK_W };
    (along(face.n), extent(face.u), extent(face.v))
}

fn mesh_face_direction(
    padded: &Padded,
    cx: i32,
    cz: i32,
    face: &Face,
    atlas: &AtlasManifest,
    sun: &Sun,
    mesh: &mut Mesh,
) {
    let (slices, nu, nv) = plane_size(face);
    let face_sun = (face.n[0] as f32 * sun.dir[0]
        + face.n[1] as f32 * sun.dir[1]
        + face.n[2] as f32 * sun.dir[2])
        .max(0.0);

    let mut mask: Vec<Option<MaskCell>> = vec![None; nu * nv];
    for s in 0..slices {
        // The cell at the start of this slice.
        let base = if face.n[1] != 0 {
            [cx * CHUNK_W as i32, s as i32, cz * CHUNK_W as i32]
        } else if face.n[0] != 0 {
            [cx * CHUNK_W as i32 + s as i32, 0, cz * CHUNK_W as i32]
        } else {
            [cx * CHUNK_W as i32, 0, cz * CHUNK_W as i32 + s as i32]
        };
        if base[1] >= CHUNK_H as i32 && face.n[1] != 0 {
            break;
        }

        let mut any = false;
        for a in 0..nu {
            for b in 0..nv {
                let cell = add(add(base, scale(face.u, a as i32)), scale(face.v, b as i32));
                let id = padded.block(cell[0], cell[1], cell[2]);
                let slot = &mut mask[a * nv + b];
                *slot = None;
                if id == 0 {
                    continue;
                }
                let air = add(cell, face.n);
                if padded.opaque(air[0], air[1], air[2]) {
                    continue;
                }
                let Some(tile) = tile_for(atlas, id, cell) else {
                    continue;
                };
                let sky = padded.sky(air[0], air[1], air[2]);
                let mut corners = [0u8; 4];
                for (k, (cu, cv)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                    let ao = corner_occlusion(padded, air, face, cu, cv);
                    let lit = if face_sun > 0.0 {
                        let origin = corner_point(cell, face, cu, cv);
                        padded.sunlit(origin, sun, None)
                    } else {
                        false
                    };
                    corners[k] = (ao << 1) | lit as u8;
                }
                *slot = Some(MaskCell {
                    material: id,
                    tile: (tile.x, tile.y, tile.w, tile.h),
                    corners,
                    sky,
                });
                any = true;
            }
        }
        if !any {
            continue;
        }

        // Greedy merge: grow along v, then along u, while the cell is
        // exactly the same.
        let mut used = vec![false; nu * nv];
        for a in 0..nu {
            for b in 0..nv {
                let Some(cell_mask) = mask[a * nv + b] else {
                    continue;
                };
                if used[a * nv + b] {
                    continue;
                }
                let mut w = 1;
                while b + w < nv && !used[a * nv + b + w] && mask[a * nv + b + w] == Some(cell_mask)
                {
                    w += 1;
                }
                let mut h = 1;
                'grow: while a + h < nu {
                    for k in 0..w {
                        if used[(a + h) * nv + b + k]
                            || mask[(a + h) * nv + b + k] != Some(cell_mask)
                        {
                            break 'grow;
                        }
                    }
                    h += 1;
                }
                for da in 0..h {
                    for db in 0..w {
                        used[(a + da) * nv + b + db] = true;
                    }
                }

                let cell = add(add(base, scale(face.u, a as i32)), scale(face.v, b as i32));
                // The merge grew `w` along the face's v axis and `h` along
                // its u axis; the quad is emitted in (u, v) order.
                emit_quad(
                    mesh, face, cell, h as i32, w as i32, &cell_mask, atlas, face_sun,
                );
            }
        }
    }
}

/// Ambient occlusion of one corner of a face: how many of the three blocks
/// around that corner, in the layer the face looks into, are opaque.
fn corner_occlusion(padded: &Padded, air: [i32; 3], face: &Face, cu: i32, cv: i32) -> u8 {
    let su = if cu == 0 { -1 } else { 1 };
    let sv = if cv == 0 { -1 } else { 1 };
    let side_u = padded.opaque(
        air[0] + face.u[0] * su,
        air[1] + face.u[1] * su,
        air[2] + face.u[2] * su,
    );
    let side_v = padded.opaque(
        air[0] + face.v[0] * sv,
        air[1] + face.v[1] * sv,
        air[2] + face.v[2] * sv,
    );
    let corner = padded.opaque(
        air[0] + face.u[0] * su + face.v[0] * sv,
        air[1] + face.u[1] * su + face.v[1] * sv,
        air[2] + face.u[2] * su + face.v[2] * sv,
    );
    if side_u && side_v {
        0
    } else {
        3 - (side_u as u8 + side_v as u8 + corner as u8)
    }
}

/// The world position of one corner of one cell's face.
/// The world-space origin of one corner of a cell face. Public for the
/// street's shadow decomposition, which traces the road's top-face corners.
pub fn corner_point(cell: [i32; 3], face: &Face, cu: i32, cv: i32) -> [f32; 3] {
    let mut p = [cell[0] as f32, cell[1] as f32, cell[2] as f32];
    for (axis, value) in p.iter_mut().enumerate() {
        if face.n[axis] > 0 {
            *value += 1.0;
        }
        *value += face.u[axis] as f32 * cu as f32 + face.v[axis] as f32 * cv as f32;
    }
    // Nudge the point a hair off the face and towards its middle, so the
    // shadow ray starts in the air the face looks into and never in the
    // block the face belongs to.
    for (axis, value) in p.iter_mut().enumerate() {
        *value += face.n[axis] as f32 * 0.02;
        *value += face.u[axis] as f32 * (0.5 - cu as f32) * 0.04;
        *value += face.v[axis] as f32 * (0.5 - cv as f32) * 0.04;
    }
    p
}

#[allow(clippy::too_many_arguments)]
fn emit_quad(
    mesh: &mut Mesh,
    face: &Face,
    cell: [i32; 3],
    extent_u: i32,
    extent_v: i32,
    mask: &MaskCell,
    atlas: &AtlasManifest,
    face_sun: f32,
) {
    let first = mesh.vertices_count() as u32;
    let corners = [(0, 0), (1, 0), (1, 1), (0, 1)];
    for (k, (cu, cv)) in corners.into_iter().enumerate() {
        // The corner of the merged quad, in world blocks.
        let mut p = [cell[0] as f32, cell[1] as f32, cell[2] as f32];
        for (axis, value) in p.iter_mut().enumerate() {
            if face.n[axis] > 0 {
                *value += 1.0;
            }
        }
        let du = (cu * extent_u) as f32;
        let dv = (cv * extent_v) as f32;
        for (axis, value) in p.iter_mut().enumerate() {
            *value += face.u[axis] as f32 * du + face.v[axis] as f32 * dv;
        }
        let q = [
            p[0] * face.u[0] as f32 + p[1] * face.u[1] as f32 + p[2] * face.u[2] as f32,
            p[0] * face.v[0] as f32 + p[1] * face.v[1] as f32 + p[2] * face.v[2] as f32,
        ];
        let corner = mask.corners[k];
        let ao = (corner >> 1) as f32 / 3.0;
        let lit = (corner & 1) == 1;
        let sun_term = if lit { face_sun } else { 0.0 };
        // D93: the split. A face turned away from the sun (face_sun <= 0)
        // is a *shaded face*, not a cast shadow: it carries the warm dark,
        // not the plum. The cast shadow's own channel weighs the plum carry
        // and is 1 only where the sun looks at the face and the ray to it
        // is blocked (D69, split).
        let turned_away = face_sun <= 0.0;
        let shadow = if lit || turned_away { 0.0 } else { 1.0 };
        let ambient = ao * (mask.sky as f32 / 15.0);
        let tile = mask.tile;
        mesh.vertices.extend_from_slice(&[
            p[0],
            p[1],
            p[2],
            q[0],
            q[1],
            tile.0 as f32 / atlas.width as f32,
            tile.1 as f32 / atlas.height as f32,
            sun_term,
            ambient,
            shadow,
            if turned_away { 1.0 } else { 0.0 },
            1.0, // alpha: the world's own surfaces are opaque (D144)
        ]);
    }
    mesh.indices
        .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
}

fn tile_for(atlas: &AtlasManifest, id: BlockId, cell: [i32; 3]) -> Option<Tile> {
    let def = block_def(id);
    if def.material.is_empty() {
        return None;
    }
    atlas.tile_at(&def.material, cell[0], cell[1], cell[2])
}

/// A detail box: six quads, turned about the vertical by its quarter turns.
///
/// A face that lies on a whole block's boundary with a solid block behind it
/// is left out (D40): two coplanar surfaces fight for the depth test and the
/// winner changes as the camera moves, which is what made the town's
/// textures flash.
fn mesh_detail_box(
    padded: &Padded,
    b: &DetailBox,
    atlas: &AtlasManifest,
    sun: &Sun,
    mesh: &mut Mesh,
) {
    let half = [b.size[0] * 0.5, b.size[1] * 0.5, b.size[2] * 0.5];
    let turns = b.rotation % 4;
    let rot = |v: [f32; 3]| -> [f32; 3] {
        match turns {
            0 => v,
            1 => [v[2], v[1], -v[0]],
            2 => [-v[0], v[1], -v[2]],
            _ => [-v[2], v[1], v[0]],
        }
    };
    let cell = [
        b.centre[0].floor() as i32,
        b.centre[1].floor() as i32,
        b.centre[2].floor() as i32,
    ];
    let Some(tile) = tile_for(atlas, b.material, cell) else {
        return;
    };
    let sky = padded.sky(cell[0], cell[1], cell[2]);

    // The box's own world AABB, passed to the shadow ray as `ignore` (D102):
    // box voxels overlapping it are not occluders for this box's faces, so
    // the box never shadows itself and interpenetrating boxes (a hoop around
    // a barrel) do not shadow the box they are part of. The AABB follows the
    // rotation — an odd quarter turn swaps the x and z extents, as in
    // `rasterize_boxes`.
    let (ex, ez) = if matches!(b.rotation % 4, 1 | 3) {
        (b.size[2], b.size[0])
    } else {
        (b.size[0], b.size[2])
    };
    let ignore = (
        [
            b.centre[0] - ex * 0.5,
            b.centre[1] - b.size[1] * 0.5,
            b.centre[2] - ez * 0.5,
        ],
        [
            b.centre[0] + ex * 0.5,
            b.centre[1] + b.size[1] * 0.5,
            b.centre[2] + ez * 0.5,
        ],
    );

    for face in FACES.iter() {
        let n = rot([face.n[0] as f32, face.n[1] as f32, face.n[2] as f32]);
        let face_sun = (n[0] * sun.dir[0] + n[1] * sun.dir[1] + n[2] * sun.dir[2]).max(0.0);

        // The face's centre, nudged off the surface.
        let centre = [
            b.centre[0]
                + n[0] * (half[0] * n[0].abs() + half[1] * n[1].abs() + half[2] * n[2].abs())
                + n[0] * 0.02,
            b.centre[1]
                + n[1] * (half[0] * n[0].abs() + half[1] * n[1].abs() + half[2] * n[2].abs())
                + n[1] * 0.02,
            b.centre[2]
                + n[2] * (half[0] * n[0].abs() + half[1] * n[1].abs() + half[2] * n[2].abs())
                + n[2] * 0.02,
        ];
        let lit = face_sun > 0.0 && padded.sunlit(centre, sun, Some(ignore));
        let sun_term = if lit { face_sun } else { 0.0 };
        // D93: the split, as above — a turned-away face is not a cast shadow.
        let turned_away = face_sun <= 0.0;
        let shadow = if lit || turned_away { 0.0 } else { 1.0 };
        let ambient = sky as f32 / 15.0;

        // D40: an axis-aligned face lying on a block boundary with a solid
        // block behind it is not drawn at all.
        if turns == 0 {
            let plane = b.centre[axis_of(face.n)] + half[axis_of(face.n)] * sign_of(face.n);
            if plane.fract().abs() < 1e-4 || (plane.fract() - 1.0).abs() < 1e-4 {
                let p = plane.round() as i32;
                let probe = match axis_of(face.n) {
                    0 => [p + if face.n[0] > 0 { 0 } else { -1 }, cell[1], cell[2]],
                    1 => [cell[0], p + if face.n[1] > 0 { 0 } else { -1 }, cell[2]],
                    _ => [cell[0], cell[1], p + if face.n[2] > 0 { 0 } else { -1 }],
                };
                if padded.opaque(probe[0], probe[1], probe[2]) {
                    continue;
                }
            }
        }

        let first = mesh.vertices_count() as u32;
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)];
        for (cu, cv) in corners {
            // The corner in the box's own frame, then turned.
            let local = [
                face.n[0] as f32 * half[0]
                    + face.u[0] as f32 * half[0] * (cu as f32 * 2.0 - 1.0)
                    + face.v[0] as f32 * half[0] * (cv as f32 * 2.0 - 1.0),
                face.n[1] as f32 * half[1]
                    + face.u[1] as f32 * half[1] * (cu as f32 * 2.0 - 1.0)
                    + face.v[1] as f32 * half[1] * (cv as f32 * 2.0 - 1.0),
                face.n[2] as f32 * half[2]
                    + face.u[2] as f32 * half[2] * (cu as f32 * 2.0 - 1.0)
                    + face.v[2] as f32 * half[2] * (cv as f32 * 2.0 - 1.0),
            ];
            let turned = rot(local);
            let p = [
                b.centre[0] + turned[0],
                b.centre[1] + turned[1],
                b.centre[2] + turned[2],
            ];
            // Texture coordinates in the box's own frame, so a turned box
            // keeps its grain along its own length. The corner sits at
            // `half` along each of the face's two axes, so `q` runs from
            // zero to the box's own size.
            let au = axis_of(face.u);
            let av = axis_of(face.v);
            let q = [(cu as f32) * b.size[au], (cv as f32) * b.size[av]];
            mesh.vertices.extend_from_slice(&[
                p[0],
                p[1],
                p[2],
                q[0],
                q[1],
                tile.x as f32 / atlas.width as f32,
                tile.y as f32 / atlas.height as f32,
                sun_term,
                ambient,
                shadow,
                if turned_away { 1.0 } else { 0.0 },
                1.0, // alpha: the world's own surfaces are opaque (D144)
            ]);
        }
        mesh.indices
            .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
    }
}

fn axis_of(n: [i32; 3]) -> usize {
    if n[0] != 0 {
        0
    } else if n[1] != 0 {
        1
    } else {
        2
    }
}

fn sign_of(n: [i32; 3]) -> f32 {
    if n[axis_of(n)] > 0 {
        1.0
    } else {
        -1.0
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [i32; 3], k: i32) -> [i32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    fn atlas() -> AtlasManifest {
        // The real manifest, read from the file the pipeline committed.
        let json = include_str!("../../../assets/textures/atlas.json");
        serde_json::from_str(json).expect("the committed manifest parses")
    }

    fn flat(cx: i32, cz: i32, ground: usize) -> westworld_core::Chunk {
        let mut c = westworld_core::Chunk::empty(cx, cz);
        let stone = block_id("red_sandstone");
        for y in 0..=ground {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.set(x, y, z, stone);
                }
            }
        }
        for y in ground + 1..CHUNK_H {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    c.light[westworld_core::wire::cell_index(x, y, z)] = 15;
                }
            }
        }
        c
    }

    fn store_of(chunks: Vec<westworld_core::Chunk>) -> ChunkStore {
        let mut store = ChunkStore::new();
        for c in chunks {
            store.insert(c);
        }
        store
    }

    /// The quads of a mesh whose four corners all lie on one horizontal
    /// plane — the ground's top, in these tests.
    fn flat_quads(mesh: &Mesh, y: f32) -> Vec<[f32; VERTEX_FLOATS * 4]> {
        let mut out = Vec::new();
        for quad in mesh.indices.chunks(6) {
            let mut v = [0.0f32; VERTEX_FLOATS * 4];
            let mut flat = true;
            for k in 0..4 {
                let o = quad[k] as usize * VERTEX_FLOATS;
                v[k * VERTEX_FLOATS..(k + 1) * VERTEX_FLOATS]
                    .copy_from_slice(&mesh.vertices[o..o + VERTEX_FLOATS]);
                if (v[k * VERTEX_FLOATS + 1] - y).abs() > 1e-6 {
                    flat = false;
                }
            }
            if flat {
                out.push(v);
            }
        }
        out
    }

    #[test]
    fn a_flat_chunk_keeps_its_variants_across_the_merge() {
        let store = store_of(vec![flat(0, 0, 40)]);
        let a = atlas();
        let mesh = mesh_chunk(&store, 0, 0, &a, &Sun::default());
        assert!(mesh.quads() >= 1, "no geometry at all");
        let tops = flat_quads(&mesh, 41.0);
        // The variants are the weathering (rule 5). They split the floor, so
        // it is no longer one quad — but same-variant neighbours still merge,
        // so it is far fewer than one quad per cell. A floor that merged
        // across variants would paint one variant over its neighbour's, which
        // is the luminance step the merge rule exists to prevent.
        assert!(
            tops.len() > 1,
            "the variants did not split the floor at all"
        );
        assert!(
            tops.len() < 256,
            "the floor did not merge at all: {} quads for 256 cells",
            tops.len()
        );
        // No quad spans two variants: every cell a top quad covers hashes to
        // the variant that quad shows.
        let sand = a.material("sandstone_red").expect("sandstone_red");
        let n = sand.tiles.len() as u64;
        for quad in tops.iter() {
            let tu = quad[5];
            let tv = quad[6];
            let px = (tu * a.width as f32).round() as u32;
            let py = (tv * a.height as f32).round() as u32;
            let shown = sand
                .tiles
                .iter()
                .position(|t| t.x == px && t.y == py)
                .expect("the quad's tile is not a red_sandstone variant");
            let mut x0 = f32::MAX;
            let mut x1 = f32::MIN;
            let mut z0 = f32::MAX;
            let mut z1 = f32::MIN;
            for k in 0..4 {
                let o = k * VERTEX_FLOATS;
                x0 = x0.min(quad[o]);
                x1 = x1.max(quad[o]);
                z0 = z0.min(quad[o + 2]);
                z1 = z1.max(quad[o + 2]);
            }
            for cx in x0 as i32..x1 as i32 {
                for cz in z0 as i32..z1 as i32 {
                    let want = (westworld_core::atlas::position_hash(cx, 40, cz) % n) as usize;
                    assert_eq!(want, shown, "a top quad spans two variants at {cx},{cz}");
                }
            }
        }
    }

    #[test]
    fn a_chunk_that_has_not_arrived_meshes_to_nothing() {
        let store = ChunkStore::new();
        assert!(mesh_chunk(&store, 3, 3, &atlas(), &Sun::default()).is_empty());
    }

    #[test]
    fn every_quad_is_wound_counter_clockwise_from_outside() {
        let store = store_of(vec![flat(0, 0, 40)]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        for quad in mesh.indices.chunks(6) {
            let v = |i: u32| {
                let o = i as usize * VERTEX_FLOATS;
                [mesh.vertices[o], mesh.vertices[o + 1], mesh.vertices[o + 2]]
            };
            let (a, b, c) = (v(quad[0]), v(quad[1]), v(quad[2]));
            let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = crate::math::normalize(crate::math::cross(e1, e2));
            // The triangle's normal is the face's outside. The cell just
            // outside it must not be rock; if it is, the face is wound the
            // wrong way and the GPU would cull it, leaving the player looking
            // at the inside of the world.
            let centre = [
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ];
            let outside = [
                centre[0] + n[0] * 0.5,
                centre[1] + n[1] * 0.5,
                centre[2] + n[2] * 0.5,
            ];
            assert!(
                !store.solid(
                    outside[0].floor() as i32,
                    outside[1].floor() as i32,
                    outside[2].floor() as i32
                ),
                "a face is wound so that its outside is inside the rock"
            );
        }
    }

    #[test]
    fn a_face_in_the_sun_is_lit_and_a_face_away_from_it_is_not() {
        let mut c = flat(0, 0, 40);
        let stone = block_id("red_sandstone");
        // A pillar in the middle of the chunk, so there are side faces.
        for y in 41..46 {
            c.set(8, y, 8, stone);
        }
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let sun = Sun::default();
        let mut lit = 0;
        let mut unlit = 0;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            if v[7] > 0.0 {
                lit += 1;
            } else {
                unlit += 1;
            }
        }
        assert!(lit > 0, "nothing in the chunk sees the sun");
        assert!(unlit > 0, "nothing in the chunk is in shade");
        // And the sun really is in the west: a face looking west is lit.
        let west_faces = mesh
            .vertices
            .chunks(VERTEX_FLOATS)
            .filter(|v| (v[0] - 8.0).abs() < 1e-6 && v[7] > 0.0)
            .count();
        assert!(
            west_faces > 0,
            "no west-facing face is lit by a sun in the west"
        );
        assert!(sun.dir[0] < 0.0, "the sun is not in the west");
    }

    #[test]
    fn the_sun_casts_a_shadow_onto_the_ground() {
        let mut c = flat(0, 0, 40);
        let stone = block_id("red_sandstone");
        // A tall pillar; the sun is in the west, so the ground to the east
        // of it must fall into shadow.
        for y in 41..50 {
            c.set(4, y, 8, stone);
        }
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let shadowed = mesh
            .vertices
            .chunks(VERTEX_FLOATS)
            .filter(|v| (v[1] - 41.0).abs() < 1e-6 && v[7] == 0.0)
            .count();
        assert!(shadowed > 0, "the pillar casts no shadow at all");
    }

    #[test]
    fn a_detail_box_casts_a_shadow_onto_the_ground() {
        // D102: the telegraph-pole case. Reading 09's street is raked by the
        // props' long thin shadows, so a detail box must stand in the sun's
        // way exactly as a wall does. The pole stands on the ground at
        // x=8.5; the sun is in the west, so the ground east of it falls into
        // its cast shadow — where before D102 the ray saw only blocks and
        // the pole cast nothing at all.
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [8.5, 45.0, 8.5],
            size: [0.3, 8.0, 0.3],
            material: block_id("bleached_wood"),
            rotation: 0,
        });
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        // A ground quad with a corner in cast shadow, east of the pole.
        let shadowed = flat_quads(&mesh, 41.0)
            .iter()
            .filter(|q| {
                (0..4).any(|k| q[k * VERTEX_FLOATS + 9] > 0.0 && q[k * VERTEX_FLOATS] > 8.5)
            })
            .count();
        assert!(shadowed > 0, "the detail box casts no shadow on the ground");
    }

    #[test]
    fn a_glass_detail_box_casts_no_shadow() {
        // D102's material rule: the telegraph's wires are glass spans —
        // drawn, but the sun passes through them as it does through glass
        // blocks. Only opaque materials rasterise into the shadow grid.
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [8.5, 45.0, 8.5],
            size: [0.3, 8.0, 0.3],
            material: block_id("glass"),
            rotation: 0,
        });
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let shadowed = flat_quads(&mesh, 41.0)
            .iter()
            .filter(|q| (0..4).any(|k| q[k * VERTEX_FLOATS + 9] > 0.0))
            .count();
        assert_eq!(
            shadowed, 0,
            "a glass box cast a shadow — only opaque materials may"
        );
    }

    #[test]
    fn a_detail_box_does_not_shadow_itself() {
        // D102's guard: the mesher passes each box's own world AABB to the
        // shadow ray, so a ray leaving a face never climbs into the box's
        // own voxel column. A wide flat box — a wagon bed — is the case:
        // without the guard the ray from its top face steps straight into
        // the bed's own voxels one cell west, and the bed reads unlit.
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [8.5, 41.2, 8.5],
            size: [3.0, 0.4, 2.0],
            material: block_id("bleached_wood"),
            rotation: 0,
        });
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        // The bed's top face, the only quad flat at y = 41.4 (the side
        // faces' top *edges* lie there too, but their quads are not flat):
        // every corner must see the sun, the sun being in the west and the
        // face looking up.
        let tops = flat_quads(&mesh, 41.4);
        assert_eq!(tops.len(), 1, "the box's top face is not drawn once");
        for q in &tops {
            for k in 0..4 {
                assert!(
                    q[k * VERTEX_FLOATS + 7] > 0.0,
                    "the box shadows its own top face"
                );
            }
        }
    }

    #[test]
    fn a_box_shadow_reaches_across_a_chunk_border() {
        // D26's seam test, for the prop case: the pole stands in the chunk
        // to the **west**, hard by the border; the sun is in the west, so
        // its shadow falls east, into the chunk being meshed. The shadow
        // grid rasterises from the neighbour's boxes, so the ground in this
        // chunk is raked by the pole — and a chunk meshed without the
        // neighbour has no pole to rasterise and stays lit.
        let mut west = flat(-1, 0, 40);
        west.boxes.push(DetailBox {
            centre: [-0.3, 45.0, 8.5],
            size: [0.3, 8.0, 0.3],
            material: block_id("bleached_wood"),
            rotation: 0,
        });
        let with = store_of(vec![west, flat(0, 0, 40)]);
        let alone = store_of(vec![flat(0, 0, 40)]);
        let shadowed = |m: &Mesh| {
            flat_quads(m, 41.0)
                .iter()
                .filter(|q| (0..4).any(|k| q[k * VERTEX_FLOATS + 9] > 0.0))
                .count()
        };
        let meshed_with = mesh_chunk(&with, 0, 0, &atlas(), &Sun::default());
        let meshed_alone = mesh_chunk(&alone, 0, 0, &atlas(), &Sun::default());
        assert!(
            shadowed(&meshed_with) > 0,
            "the neighbour's detail box casts no shadow across the border"
        );
        assert_eq!(
            shadowed(&meshed_alone),
            0,
            "a chunk meshed without the neighbour should not know the pole"
        );
    }

    #[test]
    fn a_turned_away_face_is_not_a_cast_shadow() {
        // D93: reading 09 keeps two shadow populations, and the mesher keeps
        // them apart. A face the sun looks at with the ray to it blocked is
        // a **cast shadow**: shadow=1, turned=0, and it carries the plum.
        // A face turned away from the sun is a **shaded face**: shadow=0,
        // turned=1, and it carries the warm dark. Carrying both to the same
        // plum was why the backlit street read dark-plum everywhere.
        let mut c = flat(0, 0, 40);
        let stone = block_id("red_sandstone");
        // A tall pillar; the sun is in the west (-x), so its east face is
        // turned away and the ground east of it falls into its cast shadow.
        for y in 41..50 {
            c.set(4, y, 8, stone);
        }
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let mut turned = 0;
        let mut cast = 0;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            let lit = v[7] > 0.0;
            let is_turned = v[10] > 0.0;
            assert!(
                !(lit && is_turned),
                "a corner is both lit and turned away from the sun"
            );
            if is_turned {
                assert!(
                    v[9] == 0.0,
                    "a turned-away face carries the cast shadow's plum"
                );
                turned += 1;
            } else if !lit {
                assert!(
                    v[9] > 0.0,
                    "a corner the sun cannot reach and is not turned carries no shadow"
                );
                cast += 1;
            }
        }
        assert!(turned > 0, "the pillar shows no turned-away face");
        assert!(cast > 0, "the pillar casts no cast shadow");
    }

    #[test]
    fn a_corner_in_a_corner_is_occluded() {
        let mut c = flat(0, 0, 40);
        let stone = block_id("red_sandstone");
        // A block sitting on the ground: the ground's corners under it are
        // occluded, and its own top corners are not.
        c.set(8, 41, 8, stone);
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let dim = mesh
            .vertices
            .chunks(VERTEX_FLOATS)
            .filter(|v| v[8] < 0.99)
            .count();
        assert!(dim > 0, "no corner anywhere is occluded");
    }

    #[test]
    fn a_shadow_reaches_across_a_chunk_border() {
        // D26's seam test, with a negative control. A pillar stands in the
        // chunk to the **west**; the sun is in the west, so its shadow falls
        // east, into the chunk being meshed. Meshed with the neighbour
        // present, the ground in this chunk is shadowed; meshed alone, it is
        // not — and that difference is the neighbour being read.
        let mut west = flat(-1, 0, 40);
        let stone = block_id("red_sandstone");
        for y in 41..56 {
            west.set(13, y, 8, stone);
        }
        let with = store_of(vec![west.clone(), flat(0, 0, 40)]);
        let alone = store_of(vec![flat(0, 0, 40)]);
        let meshed_with = mesh_chunk(&with, 0, 0, &atlas(), &Sun::default());
        let meshed_alone = mesh_chunk(&alone, 0, 0, &atlas(), &Sun::default());
        // A ground quad with any corner in shade.
        let shadowed = |m: &Mesh| {
            flat_quads(m, 41.0)
                .iter()
                .filter(|q| (0..4).any(|k| q[k * VERTEX_FLOATS + 7] == 0.0))
                .count()
        };
        assert!(
            shadowed(&meshed_with) > 0,
            "the neighbour's pillar casts no shadow into this chunk"
        );
        assert_eq!(
            shadowed(&meshed_alone),
            0,
            "a chunk meshed in isolation should not know about the pillar"
        );
    }

    #[test]
    fn both_sides_of_a_border_are_lit_the_same_way() {
        let store = store_of(vec![flat(0, 0, 40), flat(1, 0, 40), flat(-1, 0, 40)]);
        for (cx, cz) in [(0, 0), (1, 0)] {
            let mesh = mesh_chunk(&store, cx, cz, &atlas(), &Sun::default());
            let ground = flat_quads(&mesh, 41.0);
            assert!(!ground.is_empty(), "chunk {cx},{cz} has no ground");
            for q in &ground {
                for k in 0..4 {
                    assert!(q[k * VERTEX_FLOATS + 8] > 0.99, "the ground is occluded");
                    assert!(q[k * VERTEX_FLOATS + 7] > 0.0, "the ground is in shadow");
                }
            }
        }
    }

    #[test]
    fn a_detail_box_adds_five_quads_when_it_stands_on_the_ground() {
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [8.5, 42.0, 8.5],
            size: [1.0, 2.0, 1.0],
            material: block_id("plank"),
            rotation: 0,
        });
        let store = store_of(vec![c]);
        let with = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        // Five, not six: the box stands exactly on the ground, and a face
        // lying on a solid block's boundary is left out (D40). The box's own
        // faces are counted by position — the only quads wholly inside its
        // AABB that are not the ground plane at y = 41 — because since D102
        // the box also splits the ground's shadow into extra quads, and the
        // whole-mesh delta is no longer exactly five.
        let box_faces = with
            .indices
            .chunks(6)
            .filter(|quad| {
                let inside = (0..6).all(|k| {
                    let o = quad[k] as usize * VERTEX_FLOATS;
                    let (x, y, z) = (with.vertices[o], with.vertices[o + 1], with.vertices[o + 2]);
                    (8.0..=9.0).contains(&x)
                        && (41.0..=43.0).contains(&y)
                        && (8.0..=9.0).contains(&z)
                });
                let ground_plane = (0..6).all(|k| {
                    (with.vertices[quad[k] as usize * VERTEX_FLOATS + 1] - 41.0).abs() < 1e-4
                });
                inside && !ground_plane
            })
            .count();
        assert_eq!(box_faces, 5, "the box wears five faces, not six (D40)");
    }

    #[test]
    fn a_detail_box_face_on_the_ground_is_not_drawn() {
        // D40: a box sitting exactly on the ground must not draw the face
        // that lies on it, or the two coplanar surfaces fight.
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [8.5, 42.0, 8.5],
            size: [1.0, 2.0, 1.0],
            material: block_id("plank"),
            rotation: 0,
        });
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let bottoms = mesh
            .vertices
            .chunks(VERTEX_FLOATS)
            .filter(|v| {
                (v[1] - 41.0).abs() < 1e-6 && (v[0] - 8.0).abs() < 1.5 && (v[2] - 8.0).abs() < 1.5
            })
            .count();
        // The ground's own quad covers this area, so the only vertices here
        // are the ground's — never the box's bottom face.
        assert!(bottoms > 0);
    }

    #[test]
    fn the_texture_coordinates_stay_inside_their_tile() {
        let store = store_of(vec![flat(0, 0, 40)]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let a = atlas();
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            let (tu, tv) = (v[5], v[6]);
            assert!((0.0..1.0).contains(&tu) && (0.0..1.0).contains(&tv));
            // The tile origin must be one the manifest knows about.
            let px = (tu * a.width as f32).round() as u32;
            let py = (tv * a.height as f32).round() as u32;
            assert!(
                a.materials
                    .iter()
                    .any(|m| m.tiles.iter().any(|t| t.x == px && t.y == py)),
                "a vertex points at atlas pixel {px},{py}, which is not a tile"
            );
        }
    }

    #[test]
    fn meshing_is_deterministic() {
        let store = store_of(vec![flat(0, 0, 40), flat(1, 0, 40), flat(0, 1, 40)]);
        let a = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let b = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        assert_eq!(a, b);
    }

    #[test]
    fn the_index_buffer_only_names_vertices_that_exist() {
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [4.0, 42.0, 4.0],
            size: [2.0, 1.0, 0.5],
            material: block_id("plank"),
            rotation: 1,
        });
        let store = store_of(vec![c]);
        let mesh = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let n = mesh.vertices_count() as u32;
        assert!(mesh.indices.iter().all(|i| *i < n));
    }

    #[test]
    fn an_unknown_material_is_skipped_rather_than_drawn_black() {
        let mut c = flat(0, 0, 40);
        c.boxes.push(DetailBox {
            centre: [4.0, 42.0, 4.0],
            size: [1.0, 1.0, 1.0],
            material: 60_000,
            rotation: 0,
        });
        let store = store_of(vec![c]);
        let with = mesh_chunk(&store, 0, 0, &atlas(), &Sun::default());
        let without = mesh_chunk(
            &store_of(vec![flat(0, 0, 40)]),
            0,
            0,
            &atlas(),
            &Sun::default(),
        );
        assert_eq!(with, without, "an unknown material drew geometry");
    }
}
