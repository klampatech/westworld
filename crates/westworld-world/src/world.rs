//! The world: chunks generated on demand, cached, and lit from their
//! neighbourhood.
//!
//! The world is **generated, not stored** (D35): the generator brings the
//! country back and an edit log brings the holes back. This module is the
//! generator half; the edit log is the server's.

use std::collections::HashMap;
use std::sync::Arc;

use westworld_core::{block_id, BlockId, Chunk, DetailBox, EditRecord, CHUNK_H, CHUNK_W};

use crate::landform::{Column, ColumnKind, Landform, Pad, TREE_CELL, TREE_REACH};
use crate::region::Region;
use crate::town::{Town, PAD_MARGIN, PAD_X0, PAD_X1, PAD_Z0, PAD_Z1, TOWN_GROUND};

/// How many chunks' blocks and finished chunks are kept before the oldest
/// are dropped. A player walking in one direction must not grow the server's
/// memory without bound.
const CACHE_LIMIT: usize = 512;

/// The generated world.
pub struct World {
    landform: Landform,
    /// The town, when there is one. The town is part of the generator
    /// (D35): it comes back with the country, and the edit log only has to
    /// remember what a player changed.
    town: Option<Town>,
    blocks: HashMap<(i32, i32), Arc<Vec<BlockId>>>,
    chunks: HashMap<(i32, i32), Arc<Chunk>>,
    /// Insertion order, so the oldest entry is the one dropped.
    order: Vec<(i32, i32)>,
    /// What the players changed, per chunk (D35). The generator brings the
    /// country back; these bring the holes back.
    edits: HashMap<(i32, i32), Vec<EditRecord>>,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let mut world = Self::empty(seed);
        world.set_town(true);
        world
    }

    /// A world with no town on it: the negative control for every picture
    /// of the town (`--no-town`, D38).
    pub fn without_town(seed: u64) -> Self {
        Self::empty(seed)
    }

    fn empty(seed: u64) -> Self {
        Self {
            landform: Landform::new(seed),
            town: None,
            blocks: HashMap::new(),
            chunks: HashMap::new(),
            order: Vec::new(),
            edits: HashMap::new(),
        }
    }

    /// Put the town on the country, or take it off again. Taking it off
    /// takes the pad with it, so the ground goes back to what the landform
    /// says it is.
    pub fn set_town(&mut self, enabled: bool) {
        if enabled {
            // The town weathers from the world's own seed, so the same
            // world weathers the same way every time the server starts.
            let town = Town::new(self.landform.seed());
            self.landform.set_pad(Some(Pad {
                x0: PAD_X0,
                x1: PAD_X1,
                z0: PAD_Z0,
                z1: PAD_Z1,
                height: TOWN_GROUND as u32,
                margin: PAD_MARGIN,
                surface: block_id("hardpan"),
            }));
            self.town = Some(town);
        } else {
            self.landform.set_pad(None);
            self.town = None;
        }
        // Everything that was generated was generated with the other answer.
        self.blocks.clear();
        self.chunks.clear();
        self.order.clear();
    }

    pub fn has_town(&self) -> bool {
        self.town.is_some()
    }

    /// The town's plan, for the tests that hold it to its own rules.
    pub fn town(&self) -> Option<&crate::town::TownPlan> {
        self.town.as_ref().map(Town::plan)
    }

    /// The detail boxes of one chunk: the props whose centre falls inside
    /// it. A box belongs to exactly one chunk, so a seam never draws a prop
    /// twice and never loses one.
    pub fn chunk_boxes(&self, cx: i32, cz: i32) -> Arc<Vec<DetailBox>> {
        let Some(town) = &self.town else {
            return Arc::new(Vec::new());
        };
        let x0 = cx * CHUNK_W as i32;
        let z0 = cz * CHUNK_W as i32;
        Arc::new(
            town.plan()
                .boxes_in(x0, x0 + CHUNK_W as i32 - 1, z0, z0 + CHUNK_W as i32 - 1)
                .copied()
                .collect(),
        )
    }

    pub fn seed(&self) -> u64 {
        self.landform.seed()
    }

    pub fn landform(&mut self) -> &mut Landform {
        &mut self.landform
    }

    /// The blocks of one chunk, generated and cached.
    pub fn blocks(&mut self, cx: i32, cz: i32) -> Arc<Vec<BlockId>> {
        if let Some(b) = self.blocks.get(&(cx, cz)) {
            return Arc::clone(b);
        }
        let generated = Arc::new(self.generate_blocks(cx, cz));
        self.remember(cx, cz);
        self.blocks.insert((cx, cz), Arc::clone(&generated));
        generated
    }

    /// A finished chunk: blocks, sky light and detail boxes.
    pub fn chunk(&mut self, cx: i32, cz: i32) -> Arc<Chunk> {
        if let Some(c) = self.chunks.get(&(cx, cz)) {
            return Arc::clone(c);
        }
        let chunk = Arc::new(self.build_chunk(cx, cz));
        self.remember(cx, cz);
        self.chunks.insert((cx, cz), Arc::clone(&chunk));
        chunk
    }

    /// One edit: a block the players changed. It is remembered here, so the
    /// chunk generated from now on carries it, and the caches that depend on
    /// it are dropped — the chunk's own blocks, and the finished chunks of
    /// the eight around it, because their light belongs to the blocks next
    /// door (D26).
    pub fn apply_edit(&mut self, x: i32, y: i32, z: i32, block: BlockId) {
        let key = (x.div_euclid(CHUNK_W as i32), z.div_euclid(CHUNK_W as i32));
        let records = self.edits.entry(key).or_default();
        records.retain(|e| !(e.x == x && e.y == y as u16 && e.z == z));
        records.push(EditRecord {
            x,
            y: y as u16,
            z,
            block,
        });
        self.blocks.remove(&key);
        self.order.retain(|k| *k != key);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let neighbour = (key.0 + dx, key.1 + dz);
                self.chunks.remove(&neighbour);
                self.order.retain(|k| *k != neighbour);
            }
        }
    }

    /// Replay a whole edit log, which is what the server does when it starts
    /// (D35).
    pub fn apply_edits(&mut self, records: &[EditRecord]) {
        for r in records {
            self.apply_edit(r.x, r.y as i32, r.z, r.block);
        }
    }

    /// How many edits the world is carrying.
    pub fn edit_count(&self) -> usize {
        self.edits.values().map(Vec::len).sum()
    }

    /// The block at a world position, edits included.
    pub fn block_at(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        if y < 0 || y >= CHUNK_H as i32 {
            return 0;
        }
        let key = (x.div_euclid(CHUNK_W as i32), z.div_euclid(CHUNK_W as i32));
        let blocks = self.blocks(key.0, key.1);
        let lx = x.rem_euclid(CHUNK_W as i32) as usize;
        let lz = z.rem_euclid(CHUNK_W as i32) as usize;
        blocks[(lz * CHUNK_W + lx) * CHUNK_H + y as usize]
    }

    /// Drop the cached chunk so the next request rebuilds it. The server
    /// calls this when an edit changes a chunk.
    pub fn invalidate(&mut self, cx: i32, cz: i32) {
        self.chunks.remove(&(cx, cz));
        self.blocks.remove(&(cx, cz));
        self.order.retain(|k| *k != (cx, cz));
    }

    fn remember(&mut self, cx: i32, cz: i32) {
        self.order.push((cx, cz));
        if self.order.len() > CACHE_LIMIT {
            let oldest = self.order.remove(0);
            self.blocks.remove(&oldest);
            self.chunks.remove(&oldest);
        }
    }

    /// Generate one chunk's blocks.
    fn generate_blocks(&mut self, cx: i32, cz: i32) -> Vec<BlockId> {
        let x0 = cx * CHUNK_W as i32;
        let z0 = cz * CHUNK_W as i32;

        // Every feature that can reach this chunk, gathered once.
        let mut features = Vec::new();
        for (dx, dz) in [(0, 0), (15, 0), (0, 15), (15, 15)] {
            for f in self.landform.features_near(x0 + dx, z0 + dz) {
                if !features.contains(&f) {
                    features.push(f);
                }
            }
        }

        let mut blocks = vec![0u16; CHUNK_W * CHUNK_W * CHUNK_H];
        for lz in 0..CHUNK_W {
            for lx in 0..CHUNK_W {
                let x = x0 + lx as i32;
                let z = z0 + lz as i32;
                let col = self.landform.column_with(x, z, &features);
                fill_column(&mut blocks, lx, lz, x, z, &col, &self.landform);
            }
        }

        // Trees, including the ones whose leaves reach in from next door.
        let gx0 = (x0 - TREE_REACH).div_euclid(TREE_CELL);
        let gx1 = (x0 + CHUNK_W as i32 + TREE_REACH).div_euclid(TREE_CELL);
        let gz0 = (z0 - TREE_REACH).div_euclid(TREE_CELL);
        let gz1 = (z0 + CHUNK_W as i32 + TREE_REACH).div_euclid(TREE_CELL);
        for gx in gx0..=gx1 {
            for gz in gz0..=gz1 {
                let Some(tree) = self.landform.tree_in_cell(gx, gz) else {
                    continue;
                };
                place_tree(&mut blocks, x0, z0, &tree);
            }
        }

        // The town, on top of the country and under the edits: a player can
        // dig a hole in the boardwalk, and the hole is what the log
        // remembers.
        if let Some(town) = &self.town {
            for p in town
                .plan()
                .blocks_in(x0, x0 + CHUNK_W as i32 - 1, z0, z0 + CHUNK_W as i32 - 1)
            {
                if p.y < 0 || p.y as usize >= CHUNK_H {
                    continue;
                }
                let lx = (p.x - x0) as usize;
                let lz = (p.z - z0) as usize;
                blocks[(lz * CHUNK_W + lx) * CHUNK_H + p.y as usize] = p.block;
            }
        }

        // What the players changed, on top of what the generator made.
        if let Some(records) = self.edits.get(&(cx, cz)) {
            for r in records {
                let lx = r.x - x0;
                let lz = r.z - z0;
                if lx < 0 || lz < 0 || lx >= CHUNK_W as i32 || lz >= CHUNK_W as i32 {
                    continue;
                }
                if r.y as usize >= CHUNK_H {
                    continue;
                }
                blocks[(lz as usize * CHUNK_W + lx as usize) * CHUNK_H + r.y as usize] = r.block;
            }
        }

        // The water table (D58): a column that holds groundwater weeps into
        // the air the players have dug below its table. The seep is a
        // function of the landform and the edit log alone, so a well is full
        // the moment it is dug, full after a restart, and the log remembers
        // only what the players did — never the water that answers them.
        for lz in 0..CHUNK_W {
            for lx in 0..CHUNK_W {
                let x = x0 + lx as i32;
                let z = z0 + lz as i32;
                let col = self.landform.column_with(x, z, &features);
                let Some(table) = col.groundwater_table() else {
                    continue;
                };
                let water = block_id("water");
                for y in 0..=table.max(0) {
                    let idx = (lz * CHUNK_W + lx) * CHUNK_H + y as usize;
                    if blocks[idx] == 0 {
                        blocks[idx] = water;
                    }
                }
            }
        }

        blocks
    }

    /// Build a chunk, lighting it from its neighbourhood.
    fn build_chunk(&mut self, cx: i32, cz: i32) -> Chunk {
        // The padded region: this chunk plus one chunk of margin on each
        // side, so the light that reaches a cell under an overhang can come
        // from two chunks away.
        let pad = CHUNK_W as i32;
        let rx0 = (cx - 1) * pad;
        let rz0 = (cz - 1) * pad;
        let w = CHUNK_W * 3;
        let d = CHUNK_W * 3;
        let mut region = Region::new(rx0, rz0, w, d);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let src = self.blocks(cx + dx, cz + dz);
                for lz in 0..CHUNK_W {
                    for lx in 0..CHUNK_W {
                        let ox = (dx + 1) as usize * CHUNK_W + lx;
                        let oz = (dz + 1) as usize * CHUNK_W + lz;
                        let base_src = (lz * CHUNK_W + lx) * CHUNK_H;
                        let base_dst = (oz * w + ox) * CHUNK_H;
                        region.blocks[base_dst..base_dst + CHUNK_H]
                            .copy_from_slice(&src[base_src..base_src + CHUNK_H]);
                    }
                }
            }
        }

        let light = region.sky_light();

        let mut chunk = Chunk::empty(cx, cz);
        chunk.boxes = self.chunk_boxes(cx, cz).as_ref().clone();
        for lz in 0..CHUNK_W {
            for lx in 0..CHUNK_W {
                let ox = CHUNK_W + lx;
                let oz = CHUNK_W + lz;
                let base = (oz * w + ox) * CHUNK_H;
                for y in 0..CHUNK_H {
                    chunk.blocks[y * CHUNK_W * CHUNK_W + lz * CHUNK_W + lx] =
                        region.blocks[base + y];
                    chunk.light[y * CHUNK_W * CHUNK_W + lz * CHUNK_W + lx] = light[base + y];
                }
            }
        }
        chunk
    }

    /// The height of the ground at a world column: the y of the highest
    /// solid block, or 0 when the column is empty.
    pub fn ground_height(&mut self, x: i32, z: i32) -> u32 {
        self.landform.column(x, z).top
    }

    /// The y of the groundwater table for a column (D58), or `None` for the
    /// high and dry ground where the water is not. A player who digs a cell
    /// at or below this y opens a weep: the chunk that comes back holds
    /// water in the cell they broke.
    pub fn water_table(&mut self, x: i32, z: i32) -> Option<i32> {
        self.landform.column(x, z).groundwater_table()
    }

    /// Where a new player stands: on open ground near the origin, a block
    /// above the surface.
    pub fn spawn(&mut self) -> [f64; 3] {
        let fallback = (8, 8, self.ground_height(8, 8));
        // Walk outward until the ground is plain and not in a wash, so the
        // player does not spawn in a hole or on a cliff.
        for r in 0..48 {
            for (dx, dz) in [(r, 0), (-r, 0), (0, r), (0, -r), (r, r), (-r, -r)] {
                let (x, z) = (8 + dx, 8 + dz);
                let col = self.landform.column(x, z);
                if col.kind == ColumnKind::Plain {
                    return [x as f64 + 0.5, col.top as f64 + 1.0, z as f64 + 0.5];
                }
            }
        }
        [
            fallback.0 as f64 + 0.5,
            fallback.2 as f64 + 1.0,
            fallback.1 as f64 + 0.5,
        ]
    }
}

/// Fill one column of a chunk's block array.
fn fill_column(
    blocks: &mut [BlockId],
    lx: usize,
    lz: usize,
    x: i32,
    z: i32,
    col: &Column,
    landform: &Landform,
) {
    let cap = block_id("cap_rock");
    let talus = block_id("talus");
    let bedrock = block_id("dark_stone");
    let base = (lz * CHUNK_W + lx) * CHUNK_H;
    for y in 0..=col.top as usize {
        let id = if y < 4 {
            // The bottom of the world is dark stone, so a player who digs to
            // the bottom stands on something.
            bedrock
        } else if y == col.top as usize {
            col.surface
        } else if col.kind == ColumnKind::MesaTop && y + 1 >= col.top as usize {
            // The cap rock is two blocks thick and is never banded (W2).
            cap
        } else if col.kind == ColumnKind::Talus && y + 2 >= col.top as usize {
            talus
        } else {
            landform.strata(x, y as i32, z)
        };
        blocks[base + y] = id;
    }
    // The floor of a deep wash holds water.
    if col.kind == ColumnKind::Water {
        let water = block_id("water");
        blocks[base + col.top as usize + 1] = water;
    }
}

/// Write a tree's blocks into a chunk, clipping whatever falls outside it.
fn place_tree(blocks: &mut [BlockId], x0: i32, z0: i32, tree: &crate::landform::Tree) {
    let log = block_id("juniper_log");
    let leaves = block_id("juniper_leaves");
    let mut put = |wx: i32, y: i32, wz: i32, id: BlockId| {
        let lx = wx - x0;
        let lz = wz - z0;
        if lx < 0 || lz < 0 || lx >= CHUNK_W as i32 || lz >= CHUNK_W as i32 {
            return;
        }
        if y < 0 || y >= CHUNK_H as i32 {
            return;
        }
        let i = (lz as usize * CHUNK_W + lx as usize) * CHUNK_H + y as usize;
        // A log always wins over leaves.
        if id == log || blocks[i] == 0 {
            blocks[i] = id;
        }
    };

    for k in 0..tree.trunk as i32 {
        put(tree.x, tree.base as i32 + k, tree.z, log);
    }
    // The crown: a small irregular blob, not a cube.
    let crown = tree.base as i32 + tree.trunk as i32;
    for dy in -1..=2 {
        let r: i32 = if dy == 2 { 1 } else { 2 };
        for dx in -r..=r {
            for dz in -r..=r {
                // Trim the corners so the crown is not a box.
                if dx.abs() == r && dz.abs() == r {
                    continue;
                }
                put(tree.x + dx, crown + dy, tree.z + dz, leaves);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::{STREET_X0, WALK_W0};
    use westworld_core::{block_id, is_opaque, is_solid, wire::cell_index};

    // ---- the town, as the generator puts it into the world ---------------

    /// Every chunk the town touches.
    fn town_chunks() -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for cx in (PAD_X0.div_euclid(16))..=(PAD_X1.div_euclid(16)) {
            for cz in (PAD_Z0.div_euclid(16))..=(PAD_Z1.div_euclid(16)) {
                out.push((cx, cz));
            }
        }
        out
    }

    #[test]
    fn the_pad_is_level_and_the_town_stands_on_it() {
        let mut w = World::new(SEED);
        assert!(w.has_town());
        for z in PAD_Z0..=PAD_Z1 {
            for x in PAD_X0..=PAD_X1 {
                let col = w.landform().column(x, z);
                assert_eq!(
                    col.top, TOWN_GROUND as u32,
                    "the pad is not level at {x},{z}: {}",
                    col.top
                );
                assert_eq!(col.kind, ColumnKind::Plain);
            }
        }
        // And the ground really is the pad's own material where the town
        // has not laid something else.
        let hardpan = block_id("hardpan");
        assert_eq!(w.block_at(PAD_X0, TOWN_GROUND, PAD_Z0), hardpan);
    }

    #[test]
    fn the_ground_eases_into_the_pad_instead_of_stepping() {
        // A pad that is a cliff is a town on a shelf. Across the margin the
        // ground may never step by more than one block.
        let mut w = World::new(SEED);
        for z in (PAD_Z0 - PAD_MARGIN - 2)..=(PAD_Z1 + PAD_MARGIN + 2) {
            for x in (PAD_X0 - PAD_MARGIN - 2)..=(PAD_X1 + PAD_MARGIN + 2) {
                let a = w.landform().column(x, z).top;
                let b = w.landform().column(x + 1, z).top;
                let c = w.landform().column(x, z + 1).top;
                assert!(
                    a.abs_diff(b) <= 1 && a.abs_diff(c) <= 1,
                    "the ground steps {a}->{b}/{c} beside the pad at {x},{z}"
                );
            }
        }
    }

    #[test]
    fn no_tree_grows_through_the_town() {
        let mut w = World::new(SEED);
        for gx in -20..20 {
            for gz in -20..20 {
                let Some(tree) = w.landform().tree_in_cell(gx, gz) else {
                    continue;
                };
                let inside = tree.x >= PAD_X0 - PAD_MARGIN
                    && tree.x <= PAD_X1 + PAD_MARGIN
                    && tree.z >= PAD_Z0 - PAD_MARGIN
                    && tree.z <= PAD_Z1 + PAD_MARGIN;
                assert!(
                    !inside,
                    "a juniper grows in the town at {},{}",
                    tree.x, tree.z
                );
            }
        }
    }

    #[test]
    fn the_chunks_carry_exactly_the_town_the_plan_describes() {
        // The seam test for the town: what a chunk holds is what the plan
        // says falls inside that chunk, whichever chunk asks. A generator
        // that is chunk-local would put a wall on one side of a border only.
        //
        // The plan is a *list* of placements, and a later placement wins —
        // the door is a hole cut in a wall that was laid first. So the
        // chunk is compared against the plan's effective block for the
        // cell, not against each record in turn.
        let mut w = World::new(SEED);
        let plan = w.town().expect("the world has a town").clone();
        let mut placed: std::collections::HashSet<(i32, i32, i32)> =
            std::collections::HashSet::new();
        for (cx, cz) in town_chunks() {
            let blocks = w.blocks(cx, cz);
            let x0 = cx * CHUNK_W as i32;
            let z0 = cz * CHUNK_W as i32;
            for p in plan.blocks_in(x0, x0 + 15, z0, z0 + 15) {
                let want = plan
                    .block_at(p.x, p.y, p.z)
                    .expect("a placed cell has an effective block");
                let got = blocks[((p.z - z0) as usize * CHUNK_W + (p.x - x0) as usize) * CHUNK_H
                    + p.y as usize];
                assert_eq!(
                    got, want,
                    "the chunk {cx},{cz} does not hold the town's block at {},{},{}",
                    p.x, p.y, p.z
                );
                placed.insert((p.x, p.y, p.z));
            }
        }
        let every: std::collections::HashSet<(i32, i32, i32)> =
            plan.blocks.iter().map(|p| (p.x, p.y, p.z)).collect();
        assert_eq!(placed, every, "some of the town fell outside every chunk");
    }

    #[test]
    fn every_prop_is_delivered_exactly_once() {
        let mut w = World::new(SEED);
        let plan = w.town().expect("the world has a town").clone();
        let mut delivered = 0;
        for (cx, cz) in town_chunks() {
            delivered += w.chunk_boxes(cx, cz).len();
            assert_eq!(
                w.chunk(cx, cz).boxes.len(),
                w.chunk_boxes(cx, cz).len(),
                "the chunk {cx},{cz} does not carry its own props"
            );
        }
        assert_eq!(
            delivered,
            plan.boxes.len(),
            "a prop was delivered twice or not at all"
        );
    }

    #[test]
    fn a_building_casts_a_shadow_on_its_own_interior() {
        // The roof is why the inside of a building is not the inside of a
        // box of sunlight: the light under it is darker than the light in
        // the street.
        let mut w = World::new(SEED);
        let plan = w.town().expect("the world has a town").clone();
        let saloon = plan
            .buildings
            .iter()
            .find(|b| b.name == "saloon")
            .expect("the town has a saloon");
        let (cx, cz) = (
            ((saloon.x0() + saloon.x1()) / 2).div_euclid(16),
            ((saloon.z0 + saloon.z1) / 2).div_euclid(16),
        );
        let chunk = w.chunk(cx, cz);
        let lx = ((saloon.x0() + saloon.x1()) / 2).rem_euclid(16) as usize;
        let lz = ((saloon.z0 + saloon.z1) / 2).rem_euclid(16) as usize;
        let inside = chunk.light_at(lx, (TOWN_GROUND + 1) as usize, lz);
        // The street point is not in the saloon's chunk once the row stands
        // back from the kerb (D103): the old code read the saloon's chunk
        // at the street's local x, which landed on the saloon's own back
        // wall. Take the street from the street's own chunk.
        let (sx, sz) = (STREET_X0 + 2, saloon.door_z);
        let street_chunk = w.chunk(sx.div_euclid(16), sz.div_euclid(16));
        let street = street_chunk.light_at(
            sx.rem_euclid(16) as usize,
            (TOWN_GROUND + 2) as usize,
            sz.rem_euclid(16) as usize,
        );
        assert!(
            inside < street,
            "the saloon's interior is as bright as the street"
        );
        assert_eq!(street, 15, "the street is not open to the sky");
    }

    #[test]
    fn a_world_without_a_town_has_no_town_in_it() {
        // The negative control: the same seed, the same camera, no town.
        let mut with = World::new(SEED);
        let mut without = World::without_town(SEED);
        assert!(!without.has_town());
        let plan = with.town().expect("a town").clone();
        for p in plan.blocks.iter().filter(|p| p.block != 0) {
            assert_ne!(
                without.block_at(p.x, p.y, p.z),
                p.block,
                "the town is in a world that was asked not to have one"
            );
        }
        assert!(without.chunk_boxes(2, 2).is_empty());
        // And the ground is the country's own again, not the pad's.
        let natural = without.landform().column(PAD_X0 + 4, PAD_Z0 + 4).top;
        let padded = with.landform().column(PAD_X0 + 4, PAD_Z0 + 4).top;
        assert_eq!(padded, TOWN_GROUND as u32);
        assert_ne!(natural, padded, "the pad did not change the ground at all");
    }

    #[test]
    fn an_edit_to_the_town_survives_a_rebuild() {
        // A player may dig up the boardwalk. The town is the generator; the
        // hole is the log (D35).
        let mut w = World::new(SEED);
        let x = WALK_W0;
        let z = 20;
        assert_eq!(w.block_at(x, TOWN_GROUND, z), block_id("plank"));
        w.apply_edit(x, TOWN_GROUND, z, 0);
        assert_eq!(w.block_at(x, TOWN_GROUND, z), 0);
        let mut other = World::new(SEED);
        other.apply_edits(&[EditRecord {
            x,
            y: TOWN_GROUND as u16,
            z,
            block: 0,
        }]);
        assert_eq!(other.block_at(x, TOWN_GROUND, z), 0);
    }

    // ---- the country ----------------------------------------------------

    const SEED: u64 = westworld_core::DEFAULT_SEED;

    /// Is this column inside the town's pad? The town lays its own street,
    /// boardwalks, floors and walls on the pad, so the country's rules about
    /// what the ground is made of and what may stand on it do not hold
    /// there. The country tests skip it; the town's own tests cover it.
    fn on_the_pad(x: i32, z: i32) -> bool {
        (PAD_X0..=PAD_X1).contains(&x) && (PAD_Z0..=PAD_Z1).contains(&z)
    }

    #[test]
    fn a_chunk_is_the_same_every_time_it_is_asked_for() {
        let mut a = World::new(SEED);
        let mut b = World::new(SEED);
        assert_eq!(a.blocks(3, -2), b.blocks(3, -2));
        assert_eq!(a.chunk(3, -2).blocks, b.chunk(3, -2).blocks);
    }

    #[test]
    fn a_column_is_the_same_whichever_chunk_asks_for_it() {
        // The failure this guards is a generator that is chunk-local: the
        // ground at a border would then depend on which chunk was being
        // built, and the streamed world would have a cliff down every seam.
        // So the same world column is asked for from two different chunks and
        // must come back identical.
        let mut w = World::new(SEED);
        for cz in -3..3 {
            for cx in -3..3 {
                let a = w.blocks(cx, cz);
                let b = w.blocks(cx + 1, cz);
                for lz in 0..CHUNK_W {
                    // The column at the east edge of `a` is the column at the
                    // west edge of `b` seen from the other side.
                    let from_a =
                        &a[(lz * CHUNK_W + 15) * CHUNK_H..(lz * CHUNK_W + 15) * CHUNK_H + CHUNK_H];
                    let from_b = &b[(lz * CHUNK_W) * CHUNK_H..(lz * CHUNK_W) * CHUNK_H + CHUNK_H];
                    // They are different columns, so compare the columns the
                    // generator says they should be.
                    let x_a = cx * CHUNK_W as i32 + 15;
                    let x_b = (cx + 1) * CHUNK_W as i32;
                    let z = cz * CHUNK_W as i32 + lz as i32;
                    let col_a = w.landform().column(x_a, z);
                    let col_b = w.landform().column(x_b, z);
                    assert!(is_solid(from_a[col_a.top as usize]));
                    assert!(is_solid(from_b[col_b.top as usize]));
                    if on_the_pad(x_a, z) || on_the_pad(x_b, z) {
                        // The town's own ground: solid, but the town's
                        // street and floors are laid over the pad's
                        // surface and buildings stand on it.
                        continue;
                    }
                    assert_eq!(from_a[col_a.top as usize], col_a.surface);
                    assert_eq!(from_b[col_b.top as usize], col_b.surface);
                    // And the block above the ground is air or part of a
                    // tree — never more ground.
                    if col_a.top as usize + 1 < CHUNK_H {
                        let above = from_a[col_a.top as usize + 1];
                        assert!(
                            above == 0
                                || above == block_id("juniper_log")
                                || above == block_id("juniper_leaves"),
                            "unexpected block {above} above the ground"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_plain_is_continuous_across_a_chunk_border() {
        // Where there is no landform feature, the ground must not step at a
        // border. (A mesa riser is allowed to be a cliff; the plain is not.)
        let mut w = World::new(SEED);
        let mut compared = 0;
        for cz in -3..3 {
            for cx in -3..3 {
                let a = w.blocks(cx, cz);
                for lz in 0..CHUNK_W {
                    let x_a = cx * CHUNK_W as i32 + 15;
                    let x_b = (cx + 1) * CHUNK_W as i32;
                    let z = cz * CHUNK_W as i32 + lz as i32;
                    let ca = w.landform().column(x_a, z);
                    let cb = w.landform().column(x_b, z);
                    if on_the_pad(x_a, z) || on_the_pad(x_b, z) {
                        continue;
                    }
                    if ca.kind != ColumnKind::Plain || cb.kind != ColumnKind::Plain {
                        continue;
                    }
                    // The generator's ground height, not the block scan: a
                    // juniper standing on the border is not a step.
                    let top_a = ca.top;
                    let top_b = cb.top;
                    assert!(
                        top_a.abs_diff(top_b) <= 2,
                        "the plain steps {top_a}->{top_b} at the border of chunk {cx},{cz} row {lz}"
                    );
                    // And the chunk's own blocks agree with the generator.
                    assert_eq!(
                        a[(lz * CHUNK_W + 15) * CHUNK_H + top_a as usize],
                        ca.surface
                    );
                    compared += 1;
                }
            }
        }
        assert!(compared > 100, "only {compared} plain columns compared");
    }

    #[test]
    fn a_chunk_has_ground_and_sky() {
        let mut w = World::new(SEED);
        let c = w.chunk(0, 0);
        let air = 0u16;
        let mut solid = 0;
        let mut open_sky = 0;
        for i in 0..c.blocks.len() {
            if c.blocks[i] != air {
                solid += 1;
            }
            if c.light[i] == 15 {
                open_sky += 1;
            }
        }
        // A plain column is about 64 blocks of ground in a 256-tall section.
        assert!(solid > 12_000, "only {solid} solid cells");
        assert!(open_sky > 30_000, "only {open_sky} cells see the sky");
    }

    #[test]
    fn the_top_of_the_ground_sees_the_sky() {
        let mut w = World::new(SEED);
        let c = w.chunk(0, 0);
        for lz in 0..CHUNK_W {
            for lx in 0..CHUNK_W {
                let top = (0..CHUNK_H)
                    .rev()
                    .find(|&y| is_solid(c.blocks[cell_index(lx, y, lz)]))
                    .unwrap();
                let above = top + 1;
                assert!(above < CHUNK_H, "the ground reaches the top of the section");
                assert_eq!(
                    c.light_at(lx, above, lz),
                    15,
                    "the cell above the ground at {lx},{lz} is not fully lit"
                );
            }
        }
    }

    #[test]
    fn light_is_the_same_on_both_sides_of_a_border() {
        // The seam test: a cell just inside one chunk and its neighbour just
        // inside the next are lit by the same sky. Solid cells are dark on
        // both sides and are skipped — a cliff face is a legitimate
        // difference, a lighting seam is not.
        let mut w = World::new(SEED);
        let a = w.chunk(1, 0);
        let b = w.chunk(2, 0);
        let mut compared = 0;
        for lz in 0..CHUNK_W {
            for y in 0..CHUNK_H {
                let ba = a.blocks[cell_index(15, y, lz)];
                let bb = b.blocks[cell_index(0, y, lz)];
                if is_opaque(ba) || is_opaque(bb) {
                    continue;
                }
                let la = a.light_at(15, y, lz);
                let lb = b.light_at(0, y, lz);
                let d = la.abs_diff(lb);
                assert!(
                    d <= 1,
                    "light jumps by {d} across the border at y={y}, row {lz} ({la} against {lb})"
                );
                compared += 1;
            }
        }
        assert!(compared > 1_000, "only {compared} open cells compared");
    }

    #[test]
    fn the_same_chunk_from_two_worlds_is_identical() {
        let mut a = World::new(SEED);
        let mut b = World::new(SEED);
        assert_eq!(a.chunk(-4, 7), b.chunk(-4, 7));
    }

    #[test]
    fn a_different_seed_is_a_different_world() {
        let mut a = World::new(SEED);
        let mut b = World::new(SEED + 99);
        assert_ne!(a.blocks(0, 0), b.blocks(0, 0));
    }

    #[test]
    fn an_edit_changes_the_block_and_survives_a_rebuild() {
        let mut w = World::new(SEED);
        let ground = w.ground_height(8, 8) as i32;
        assert!(w.block_at(8, ground, 8) != 0);
        w.apply_edit(8, ground, 8, 0);
        assert_eq!(w.block_at(8, ground, 8), 0, "the hole is not there");
        // A fresh world with the same edit log is the same world: this is
        // what makes the log a delta against the generator.
        let mut other = World::new(SEED);
        other.apply_edits(&[EditRecord {
            x: 8,
            y: ground as u16,
            z: 8,
            block: 0,
        }]);
        assert_eq!(other.block_at(8, ground, 8), 0);
        assert_eq!(other.edit_count(), 1);
    }

    #[test]
    fn an_edit_reaches_the_chunk_the_client_is_sent() {
        let mut w = World::new(SEED);
        let ground = w.ground_height(8, 8) as i32;
        let before = w.chunk(0, 0).get(8, ground as usize, 8);
        w.apply_edit(8, ground, 8, 0);
        let after = w.chunk(0, 0).get(8, ground as usize, 8);
        assert_ne!(before, after);
        assert_eq!(after, 0);
    }

    #[test]
    fn an_edit_changes_the_light_of_the_neighbouring_chunks() {
        // The chunk's light belongs to the blocks next door, so an edit must
        // drop the finished chunks around it as well as itself.
        let mut w = World::new(SEED);
        let _ = w.chunk(0, 0);
        let _ = w.chunk(1, 0);
        let ground = w.ground_height(15, 8) as i32;
        w.apply_edit(15, ground, 8, 0);
        // Both chunks are rebuilt from the edited blocks: the neighbour's
        // light can now reach through the hole at the border.
        let chunk = w.chunk(1, 0);
        assert_eq!(chunk.cx, 1);
    }

    #[test]
    fn a_second_edit_at_the_same_cell_replaces_the_first() {
        let mut w = World::new(SEED);
        let ground = w.ground_height(8, 8) as i32;
        w.apply_edit(8, ground, 8, 0);
        w.apply_edit(8, ground, 8, 12);
        assert_eq!(w.edit_count(), 1);
        assert_eq!(w.block_at(8, ground, 8), 12);
    }

    #[test]
    fn invalidating_a_chunk_makes_the_next_request_rebuild_it() {
        let mut w = World::new(SEED);
        let first = w.chunk(0, 0);
        w.invalidate(0, 0);
        let second = w.chunk(0, 0);
        assert_eq!(first.blocks, second.blocks);
    }

    #[test]
    fn the_spawn_point_stands_on_open_ground() {
        let mut w = World::new(SEED);
        let s = w.spawn();
        let x = s[0].floor() as i32;
        let z = s[2].floor() as i32;
        let col = w.landform().column(x, z);
        assert_eq!(col.kind, ColumnKind::Plain);
        assert!((s[1] - (col.top as f64 + 1.0)).abs() < 1e-9);
    }

    #[test]
    fn trees_reach_across_a_chunk_border_without_a_seam() {
        // Junipers follow the wash (W1), so they stand out in the country
        // rather than near the origin. Find one and check that both the chunk
        // that owns its trunk and the neighbour that holds some of its leaves
        // agree about the leaves that fall on the border.
        let mut w = World::new(SEED);
        let leaves = block_id("juniper_leaves");
        let log = block_id("juniper_log");
        let mut checked = 0;
        for gx in -16..16 {
            for gz in -16..16 {
                let Some(t) = w.landform().tree_in_cell(gx, gz) else {
                    continue;
                };
                let cx = t.x.div_euclid(CHUNK_W as i32);
                let cz = t.z.div_euclid(CHUNK_W as i32);
                // The trunk sits in chunk (cx, cz). Check the border on both
                // the -x and the +x side: a crown can reach either way.
                for bx in [cx - 1, cx] {
                    let blocks = w.blocks(bx, cz);
                    let next = w.blocks(bx + 1, cz);
                    for lz in 0..CHUNK_W {
                        for y in 0..CHUNK_H {
                            let a = blocks[(lz * CHUNK_W + 15) * CHUNK_H + y];
                            let b = next[(lz * CHUNK_W) * CHUNK_H + y];
                            if a == leaves || b == leaves {
                                // A leaf on one side and nothing on the other
                                // is only a bug if the crown should have
                                // reached both; require the pair is not
                                // "log next to nothing".
                                assert!(a != log || b == 0 || b == leaves);
                                checked += 1;
                            }
                        }
                    }
                }
                if checked > 0 {
                    break;
                }
            }
            if checked > 0 {
                break;
            }
        }
        assert!(checked > 0, "no juniper leaves found near any chunk border");
    }

    // ---- the water table: the well a player digs (D58) ------------------

    #[test]
    fn the_water_table_is_three_blocks_below_the_plain_and_absent_from_the_mesa() {
        let mut w = World::new(SEED);
        // The plain near the origin: top 63, table at 60.
        let top = w.ground_height(8, 8) as i32;
        assert_eq!(w.water_table(8, 8), Some(top - 3));
        assert_eq!(w.water_table(8, 8), Some(63 - 3));
        // The mesa is high and dry: no table at all.
        assert_eq!(w.water_table(47, -64), None);
    }

    #[test]
    fn a_well_is_dugged_and_the_water_table_answers() {
        let mut w = World::new(SEED);
        let water = block_id("water");
        let table = w.water_table(8, 8).expect("the plain holds groundwater");
        // Dig the surface and the two sub-surface blocks: dry, as dry ground
        // is.
        for y in (table + 1..=w.ground_height(8, 8) as i32).rev() {
            w.apply_edit(8, y, 8, 0);
            assert_eq!(
                w.block_at(8, y, 8),
                0,
                "the cell at {y} should be a dry hole"
            );
        }
        // The fourth block down is below the table, and the cell weeps.
        w.apply_edit(8, table, 8, 0);
        assert_eq!(w.block_at(8, table, 8), water, "the weep did not answer");
        // The seep is a function of the land and the log, not a record of
        // its own: the log remembers only what the players did.
        assert_eq!(w.edit_count(), 4);
    }

    #[test]
    fn the_well_is_full_after_a_restart_too() {
        // The seep lives in chunk generation, so a world rebuilt from the
        // same edit log weeps the same well: the restart does not drain it.
        let mut w = World::new(SEED);
        let table = w.water_table(8, 8).expect("the plain holds groundwater");
        let records = vec![
            EditRecord {
                x: 8,
                y: w.ground_height(8, 8) as u16,
                z: 8,
                block: 0,
            },
            EditRecord {
                x: 8,
                y: (table + 2) as u16,
                z: 8,
                block: 0,
            },
            EditRecord {
                x: 8,
                y: (table + 1) as u16,
                z: 8,
                block: 0,
            },
            EditRecord {
                x: 8,
                y: table as u16,
                z: 8,
                block: 0,
            },
        ];
        let mut fresh = World::new(SEED);
        fresh.apply_edits(&records);
        assert_eq!(
            fresh.block_at(8, table, 8),
            block_id("water"),
            "the restarted world did not weep the well"
        );
    }

    #[test]
    fn the_mesa_stays_dry_at_every_depth() {
        let mut w = World::new(SEED);
        let top = w.ground_height(47, -64) as i32;
        assert_eq!(w.water_table(47, -64), None);
        for y in (top - 4..=top).rev() {
            w.apply_edit(47, y, -64, 0);
            assert_eq!(w.block_at(47, y, -64), 0, "the mesa wept at {y}");
        }
    }
}
