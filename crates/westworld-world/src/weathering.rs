//! Weathering — rule 5: **everything is weathered**, and the town is aged
//! from the world's seed.
//!
//! The focus's rule for this unit: weathering is **geometry** wherever it
//! can be. The atlas is byte-reproducible and CI-diffed (guardrail 1), so a
//! worn street is worn *blocks*, not a worn tile, and an aged town is aged
//! with aged *boxes*: a sign that has fallen off its false front lies on the
//! boardwalk beside its door, roofs wear scrap-tin patches, the corral rails
//! sag between their posts and some posts have settled into the ground,
//! boards heave out of the boardwalk, and the street is worn through to the
//! alkali hardpan where the wheels and hooves have cut it.
//!
//! Every mutation is stamped from the world's seed through a splitmix64
//! stream, so the same world weathers the same way every time the server
//! starts — and a different world weathers differently. Nothing here may
//! break a town invariant: the street stays clear of blocks, every doorstep
//! stays walkable, the detail count stays detail, and a fallen sign may not
//! land in its own doorway or on top of a barrel. The tests in `town.rs`
//! hold those lines, across a range of seeds and not just the tested one.
//!
//! What this pass deliberately does *not* do: change a texture (the atlas
//! is the country and the country is measured), move a structural block
//! (the ground is the collision, D34 — weathering boxes are detail boxes,
//! D36, and nothing they add is something a body stops against), or age the
//! country outside the pad (the town is the unit; the far country's weather
//! is the terrain's business).

use westworld_core::{block_id, BlockId, DetailBox};

use crate::town::{TownPlan, TOWN_GROUND, WALK_Z0, WALK_Z1};

/// splitmix64: small, seedable, and stable across releases. The town is
/// hand-authored (D31) and the weathering is stamped over it; the stream is
/// the only randomness either one is allowed.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in `0..n`.
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// Uniform in `lo..=hi`.
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo + 1) as u64) as i32
    }
}

/// Age the town. Deterministic in `seed`: the same seed weathers the same
/// way, every time.
pub fn weather(plan: &mut TownPlan, seed: u64) {
    let mut rng = Rng(seed ^ 0x5E44_3D10);
    worn_ruts(plan, &mut rng);
    patched_roofs(plan, &mut rng);
    fallen_sign(plan, &mut rng);
    sagging_corral(plan, &mut rng);
    heaved_boards(plan, &mut rng);
    sun_faded_facades(plan, &mut rng);
    chalked_adobe_facades(plan, &mut rng);
    stained_stone_bases(plan, &mut rng);
    worn_joinery(plan, &mut rng);
}

/// The street is worn by wheels and hooves into a **path**, not a
/// patchwork (D98): two wheel ruts run its length, nearly unbroken so they
/// read as lines; the band between them — where the horses walked — is worn
/// bright; and the wear fades out towards the kerbs, where the dust drifts
/// back in. The wear field is smooth value noise, not per-cell coin flips,
/// so the hardpan comes in coherent patches instead of speckle. Blocks, not
/// boxes — the road is the ground (D34), so the wear is in the ground.
fn worn_ruts(plan: &mut TownPlan, rng: &mut Rng) {
    use crate::noise::value_noise;
    use crate::town::{STREET_X0, STREET_X1, STREET_Z0, STREET_Z1};
    let hardpan = block_id("hardpan");
    // The wear field is a pure function of this seed: the same world weathers
    // the same way, every time (D87), and the field is smooth, so the same
    // world weathers the same way *in the same shape*.
    let wear_seed = rng.next_u64();
    // The street's midline (x=36, D94's camera line) and the wagon gauge:
    // two rut columns straddle it, symmetric about the midline.
    let mid = (STREET_X0 + STREET_X1) as f32 * 0.5 + 0.5;
    for p in plan.blocks.iter_mut() {
        if p.y != TOWN_GROUND
            || p.x < STREET_X0
            || p.x > STREET_X1
            || p.z < STREET_Z0
            || p.z > STREET_Z1
        {
            continue;
        }
        let d = ((p.x as f32) + 0.5 - mid).abs();
        // Where the wheels cut: the ruts, then the band between them, then
        // a taper to the kerbs. Each is a threshold on one smooth noise
        // field, so the worn cells come in patches that follow the gauge.
        let (threshold, scale) = if (d - 1.5).abs() < 0.5 {
            (0.86, 0.30) // the ruts: nearly unbroken, small breaks
        } else if d < 1.5 {
            (0.62, 0.45) // the centre band: worn bright between the ruts
        } else {
            let t = (0.34 - 0.11 * (d - 1.5)).max(0.08);
            (t, 0.55) // the taper: dust drifts back in at the kerbs
        };
        let n =
            ((value_noise(wear_seed, p.x as f64 * scale, p.z as f64 * scale) + 1.0) * 0.5) as f32;
        if n < threshold {
            p.block = hardpan;
        }
    }
}

/// A roof that has been patched is a roof that has lived: a scrap of tin
/// laid over the seam, sunk a hair into the roof so no face is coplanar
/// (the D40 trap), never on the front column where the parapet stands.
fn patched_roofs(plan: &mut TownPlan, rng: &mut Rng) {
    let tin = block_id("tin");
    let n = plan.buildings.len();
    for bi in 0..n {
        if rng.unit() > 0.45 {
            continue;
        }
        let b = &plan.buildings[bi];
        let x_lo = b.x0() + 1;
        let x_hi = b.x1() - 1;
        let patches = 1 + rng.below(2);
        for _ in 0..patches {
            let px = rng.range(x_lo, x_hi);
            let pz = rng.range(b.z0, b.z1);
            plan.boxes.push(DetailBox {
                centre: [px as f32 + 0.5, b.roof_y as f32 + 1.02, pz as f32 + 0.5],
                size: [0.85, 0.06, 0.65],
                material: tin,
                rotation: rng.below(2) as u16,
            });
        }
    }
}

/// One seeded building's sign comes off its false front and lies on the
/// boardwalk beside its door — clear of the doorway, clear of the kerb rail,
/// clear of the barrels and crates already standing on the walk. The board
/// keeps its length and lies with it along the wall, because the boardwalk
/// is two blocks wide and a six-block sign cannot lie across it.
fn fallen_sign(plan: &mut TownPlan, rng: &mut Rng) {
    if plan.signs.is_empty() {
        return;
    }
    let pick = rng.below(plan.signs.len() as u64) as usize;
    let (bi, board) = plan.signs[pick];
    let b = &plan.buildings[bi];
    let out = b.side.outward() as f32;
    let x = b.front_x() as f32 + out * 1.5;
    let half = board.size[2] * 0.5;
    // The door's cells, as a z span with a margin: the board may not land
    // across its own doorway.
    let door_lo = b.door_z as f32 - b.door_width as f32 * 0.5 - 0.6;
    let door_hi = b.door_z as f32 + b.door_width as f32 * 0.5 + 1.0 + 0.6;
    // Everything already standing on this boardwalk, as z spans with a
    // margin: barrels, crates, porch posts.
    let occupied: Vec<(f32, f32)> = plan
        .boxes
        .iter()
        .filter(|bx| (bx.centre[0] - x).abs() < 1.2 && bx.centre[1] < TOWN_GROUND as f32 + 3.0)
        .map(|bx| {
            (
                bx.centre[2] - bx.size[2] * 0.5 - 0.15,
                bx.centre[2] + bx.size[2] * 0.5 + 0.15,
            )
        })
        .collect();
    let fits = |z0: f32, z1: f32| -> bool {
        z0 >= WALK_Z0 as f32 - 1.0
            && z1 <= WALK_Z1 as f32 + 2.0
            && (z1 < door_lo || z0 > door_hi)
            && !occupied.iter().any(|&(a, c)| z0 < c && z1 > a)
    };
    // Near the door first, then further: a sign falls where it fell, and
    // the first place that keeps it out of the doorway wins.
    let mut placed = None;
    for d in [-3i32, 3, -4, 4, -5, 5, -6, 6, -7, 7, -8, 8] {
        let cz = b.door_z as f32 + d as f32;
        if fits(cz - half, cz + half) {
            placed = Some(cz);
            break;
        }
    }
    let Some(cz) = placed else {
        // Nowhere clean to lay it: the sign stays up. A town may have one
        // sign that never fell; that is weathering, not a bug.
        return;
    };
    // Off the false front...
    plan.boxes.retain(|bx| *bx != board);
    // ...and flat on the boardwalk, sunk a hair so it rests, not floats.
    plan.boxes.push(DetailBox {
        centre: [x, TOWN_GROUND as f32 + 1.05, cz],
        size: [0.9, 0.1, board.size[2]],
        material: board.material,
        rotation: 0,
    });
}

/// The corral rails sag between their posts, and some posts have settled
/// into the ground. The straight rails the builder laid are recorded on the
/// plan precisely so this pass can take them apart; the sag is seeded, and
/// the segments overlap at their joints so no gap opens.
fn sagging_corral(plan: &mut TownPlan, rng: &mut Rng) {
    let rails = std::mem::take(&mut plan.corral_rails);
    let posts = std::mem::take(&mut plan.corral_posts);
    for rail in rails {
        plan.boxes.retain(|bx| *bx != rail);
        let along_x = rail.size[0] >= rail.size[2];
        let (lo, hi) = if along_x {
            (
                rail.centre[0] - rail.size[0] * 0.5,
                rail.centre[0] + rail.size[0] * 0.5,
            )
        } else {
            (
                rail.centre[2] - rail.size[2] * 0.5,
                rail.centre[2] + rail.size[2] * 0.5,
            )
        };
        let n = if (hi - lo) > 8.0 { 3 } else { 2 };
        let sag: f32 = 0.04 + rng.unit() * 0.06;
        for i in 0..n {
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            // The joints overlap by a tenth of a segment, so the sag never
            // opens a gap and no two segment ends are coplanar.
            let ov = (hi - lo) / n as f32 * 0.1;
            let a = lo + (hi - lo) * t0 - if i > 0 { ov } else { 0.0 };
            let c = lo + (hi - lo) * t1 + if i < n - 1 { ov } else { 0.0 };
            // The middle of a run sags; the ends stay at the posts.
            let drop = if n == 2 {
                if i == 0 {
                    0.0
                } else {
                    sag
                }
            } else if i == 1 {
                sag
            } else {
                0.0
            };
            let y = rail.centre[1] - drop;
            let size = if along_x {
                [c - a, rail.size[1], rail.size[2]]
            } else {
                [rail.size[0], rail.size[1], c - a]
            };
            let centre = if along_x {
                [(a + c) * 0.5, y, rail.centre[2]]
            } else {
                [rail.centre[0], y, (a + c) * 0.5]
            };
            plan.boxes.push(DetailBox {
                centre,
                size,
                material: rail.material,
                rotation: 0,
            });
        }
    }
    for post in posts {
        if rng.unit() > 0.25 {
            continue;
        }
        let settle = 0.05 + rng.unit() * 0.1;
        if let Some(bx) = plan.boxes.iter_mut().find(|bx| **bx == post) {
            bx.size[1] -= settle;
            bx.centre[1] -= settle * 0.5; // the foot stays in the ground
        }
    }
}

/// The plank facades wear sun-bleach (D107) and the adobe facades wear sun-
/// chalk (D108), by one mechanism: the fade below is the zone fade, run once
/// per facade material. The plank pass runs first and consumes the stream
/// identically to D107, so the plank zones are byte-for-byte what D107
/// committed; the adobe pass runs after it.
fn sun_faded_facades(plan: &mut TownPlan, rng: &mut Rng) {
    fade_facades(plan, rng, block_id("plank"), block_id("bleached_wood"));
}

/// The adobe facades wear sun-chalk (D108, rule 5): the plaster of the
/// general store, the sheriff, the bank and the church has stood in the same
/// sun as the wood, and it weathers the way plaster weathers — the sun
/// chalks it pale. D107 measured the alternative and rejected it for this
/// gap: the tile's own crack-and-straw mottling is a 32 px feature and does
/// not survive the walk down the street, and per-cell speckle is the
/// patchwork read (D98). What reads at street distance is the **zone**, and
/// the zone mechanism is D107's: coherent patches grown from the world's
/// seed, swapped to a paler material of the same surface. The chalked
/// plaster is the adobe painter's own tile at a sun-faded hex — the same
/// cracks and straw showing through the fade — so the zone reads as the same
/// wall aged, not as a different building.
///
/// The route chosen for this unit was the material, not geometry (D87's
/// way): adobe weathering is a *surface* phenomenon, the box grammar cannot
/// express plaster spall without holeing the collision and the mesher, and
/// D107's measurement says sub-zone features do not read at street distance
/// anyway. The atlas stays painted from `materials.rs` and byte-reproducible
/// (guardrail 1): `bleached_adobe` is a painted material, measured by
/// `asset-gen check` like every other.
///
/// The stone base course is not chalked: bleach is what the sun does to a
/// pale surface, and a dark stone base wears by chip and stain, not fade —
/// if the close read shows it clean, that is its own unit, not a forced
/// second bleach material.
fn chalked_adobe_facades(plan: &mut TownPlan, rng: &mut Rng) {
    fade_facades(plan, rng, block_id("adobe"), block_id("bleached_adobe"));
}

/// The stone base courses wear water-stain (D109, rule 5). D108 closed the
/// facades with the sun's bleach and left this one open on the premise that
/// "dark stone wears by chip and stain, not fade" — the close read confirmed
/// it: the tile's own mottling reads "worn and soiled", but the stone-plank
/// junction is "intentionally regular", with no chip, no fracture, no stain.
/// So the base course gets the same zone mechanism D107/D108 proved, with the
/// surface the stain belongs to: a new `weathered_stone` material, the rock
/// painter's own tile at a darker, iron-run hex, swapped into coherent zones
/// grown from the world's seed.
///
/// The route is the material, not D87-style geometry, for the reason D108
/// measured and this box grammar has not changed since: stone spall on a flat
/// wall cannot be expressed without holeing the collision and the mesher, and
/// sub-zone features do not read at street distance anyway. The chip read is
/// carried by the rock painter's own crack network and dark runs; the stain
/// read is the hex step down (luminance 77 -> 57), as far as a dark stone
/// goes before the stain reads as a hole. The zones run on the base course
/// ring only — the joinery (window and door frames) does not wear by zones,
/// because a zone mechanism grows patches over a surface and a frame is one
/// block tall and ⅛ deep: D110 wears it frame by frame instead.
///
/// The pass runs after the two fades and consumes its own stream tail, so
/// the plank and adobe zones are byte-for-byte what D107 and D108 committed.
fn stained_stone_bases(plan: &mut TownPlan, rng: &mut Rng) {
    use std::collections::HashSet;
    let stone = block_id("dark_stone");
    let stained = block_id("weathered_stone");
    let mut stain: HashSet<(i32, i32, i32)> = HashSet::new();
    let ground = TOWN_GROUND + 1;
    // The candidate cells: the base course ring of every building whose base
    // is the dark stone, read off the effective blocks (last placement wins,
    // the way the mesher reads them) so a doorway the builder opened through
    // the course is air, never stain.
    let mut effective: std::collections::HashMap<(i32, i32, i32), u16> =
        std::collections::HashMap::new();
    for p in &plan.blocks {
        effective.insert((p.x, p.y, p.z), p.block);
    }
    for b in &plan.buildings {
        if b.base != stone {
            continue;
        }
        let mut cand: Vec<(i32, i32, i32)> = Vec::new();
        for z in b.z0..=b.z1 {
            for x in b.x0()..=b.x1() {
                let ring = x == b.x0() || x == b.x1() || z == b.z0 || z == b.z1;
                if !ring {
                    continue;
                }
                if effective.get(&(x, ground, z)).copied() == Some(stone) {
                    cand.push((x, ground, z));
                }
            }
        }
        // The plan's own order, not the hash map's: the same seed weathers
        // the same way every run (D87's contract).
        cand.sort_unstable();
        if cand.is_empty() {
            continue;
        }
        let cand_set: HashSet<(i32, i32, i32)> = cand.iter().copied().collect();
        // One or two zones per base course. The course is one block tall, so
        // a zone grows along the ring and wraps corners; the band D107 set
        // for walls (about half the surface, in patches) is the bar, scaled
        // to a course a few dozen cells long.
        let area = cand.len();
        let zones = 1 + rng.below(2);
        for _ in 0..zones {
            let base = area as f32 * 0.45 / zones as f32;
            let size = (base * (0.8 + 0.4 * rng.unit())) as usize;
            let size = size.clamp(8, 22);
            let start = cand[rng.below(cand.len() as u64) as usize];
            let mut blob: HashSet<(i32, i32, i32)> = HashSet::new();
            let mut frontier = vec![start];
            blob.insert(start);
            while blob.len() < size && !frontier.is_empty() {
                let i = rng.below(frontier.len() as u64) as usize;
                let (x, y, z) = frontier.swap_remove(i);
                for d in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)] {
                    let n = (x + d.0, y, z + d.2);
                    if blob.len() >= size {
                        break;
                    }
                    if cand_set.contains(&n) && blob.insert(n) {
                        frontier.push(n);
                    }
                }
            }
            // A stain of one or two cells is a drip, not weather; thin zones
            // are dropped, so every stained cell stands in a patch.
            if blob.len() >= 3 {
                stain.extend(blob);
            }
        }
    }
    for p in plan.blocks.iter_mut() {
        if p.block == stone && stain.contains(&(p.x, p.y, p.z)) {
            p.block = stained;
        }
    }
}

/// The joinery wears **frame by frame**, not member by member (D110): rule
/// 5's last facade piece. The window and door frames stand in dark stone,
/// the darkest board on the lot, and a close read of the street found them
/// uniformly clean against the faded walls and stained bases — the one
/// surface on the facade with no weather of its own.
///
/// The mechanism is the material, not geometry, for the reasons D108 and
/// D109 measured: a ⅛-block member cannot carry a chip that reads without
/// holeing its own silhouette, and sub-member features do not survive the
/// walk down the street. What reads is the frame's own tone stepping to the
/// stone the water and the years have already stained — the same
/// `weathered_stone` the base course wears (D109), because the joinery is
/// the same dark stone and wears by the same language: chip and stain, not
/// fade. One material, one wear story, no new tile.
///
/// The frame is the unit of coherence (D98's lesson): every member of a
/// frame wears together or none of it does, so a worn frame reads as a worn
/// frame, not as speckle down its jambs. Which frames wear is rolled from
/// the world's seed, one roll per frame, in the plan's own order — the same
/// world weathers the same way every time the server starts.
///
/// The pass runs last and consumes its own stream tail, so the plank, adobe
/// and stone zones are byte-for-byte what D107, D108 and D109 committed.
fn worn_joinery(plan: &mut TownPlan, rng: &mut Rng) {
    let worn = block_id("weathered_stone");
    // Roughly half the frames wear: a town where every frame is worn is as
    // uniform as a town where none is, and the mixed facade is the aged
    // read — some joinery sheltered, some exposed, all of it the same wood
    // and stone.
    const WEAR_SHARE: f32 = 0.45;
    for frame in &plan.joinery {
        if rng.unit() >= WEAR_SHARE {
            continue;
        }
        for bx in &frame.boxes {
            // The frame was recorded as built and nothing removes its
            // members (no earlier pass retains joinery), so every member is
            // found and worn whole.
            let found = plan.boxes.iter_mut().find(|b| **b == *bx);
            match found {
                Some(b) => b.material = worn,
                None => panic!(
                    "D110: joinery member of building {} missing from the plan",
                    frame.building
                ),
            }
        }
    }
}

/// The zone fade, parameterised by facade material: the tile's own fade is
/// a 32 px feature and does not survive the walk down the street, and the
/// position hash that picks the tile variants is per-block speckle — the
/// same mechanism that made the road read as a patchwork (D98) makes a wall
/// read as confetti, not as weather. What reads at street distance is a
/// **zone**: a patch of wall, blocks across, where the sun has faded the
/// surface pale. So the fade is stamped the way D98 stamped the road — grown
/// from its own neighbours, coherent by construction, from the world's seed.
///
/// The zones live on the wall ring and the parapet's front column, never on
/// the floor or the counters (the fade is what the street sees), and a
/// zone is a random walk over the wall's own cells, so it wraps corners and
/// stops at windows and doorways the way weather does. Every faded cell
/// grew from a faded neighbour: no speckle, ever.
fn fade_facades(plan: &mut TownPlan, rng: &mut Rng, wall: BlockId, chalk: BlockId) {
    use std::collections::HashSet;
    let mut bleach: HashSet<(i32, i32, i32)> = HashSet::new();
    for b in &plan.buildings {
        if b.wall != wall {
            continue;
        }
        // The candidate cells: the wall ring above the base course and the
        // parapet's front column, filtered to the cells the street actually
        // sees as the facade's own material. A wall cell can carry more than
        // one placement — a window or a doorway is laid over the wall after
        // the fact — and the last placement is the one that draws, so the
        // candidates are read off the effective blocks, last wins, the way
        // the mesher reads them. A zone walks around windows and doorways
        // instead of through them, fading the surface the eye can see.
        let ground = TOWN_GROUND + 1;
        let mut effective: std::collections::HashMap<(i32, i32, i32), u16> =
            std::collections::HashMap::new();
        for p in &plan.blocks {
            effective.insert((p.x, p.y, p.z), p.block);
        }
        let mut cand: Vec<(i32, i32, i32)> = Vec::new();
        for (&(x, y, z), &blk) in &effective {
            if blk != wall || y < ground {
                continue;
            }
            if x < b.x0() || x > b.x1() || z < b.z0 || z > b.z1 {
                continue;
            }
            let ring = x == b.x0() || x == b.x1() || z == b.z0 || z == b.z1;
            let parapet =
                b.parapet > 0 && x == b.front_x() && y > b.wall_top && y < b.roof_y + b.parapet;
            if ring || parapet {
                cand.push((x, y, z));
            }
        }
        // The candidate order is the plan's own, not the hash map's: the
        // origins are drawn by index, so an unstable order would make the
        // same seed weather differently on every run (D87's contract).
        cand.sort_unstable();
        if cand.is_empty() {
            continue;
        }
        let cand_set: HashSet<(i32, i32, i32)> = cand.iter().copied().collect();
        // One to two zones per facade, each sized to the facade it lands on:
        // together about half the wall, split between them, so a small office
        // does not wear the hotel's patches and the hotel does not wear
        // speckle. The D107 pass measured both ends and the middle: a zone of
        // a few cells reads as texture noise up close and vanishes at street
        // distance; the whole wall faded reads as a rebuilt facade; a few
        // large coherent zones covering about half the wall is the band that
        // reads as weather from both the doorstep and across the street.
        let area = cand.len();
        let zones = 1 + rng.below(2);
        for _ in 0..zones {
            let base = area as f32 * 0.5 / zones as f32;
            let size = (base * (0.8 + 0.4 * rng.unit())) as usize;
            let size = size.clamp(10, 60);
            let start = cand[rng.below(cand.len() as u64) as usize];
            let mut blob: HashSet<(i32, i32, i32)> = HashSet::new();
            let mut frontier = vec![start];
            blob.insert(start);
            while blob.len() < size && !frontier.is_empty() {
                let i = rng.below(frontier.len() as u64) as usize;
                let (x, y, z) = frontier.swap_remove(i);
                for d in [
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                    (0, 0, 1),
                    (0, 0, -1),
                ] {
                    let n = (x + d.0, y + d.1, z + d.2);
                    if blob.len() >= size {
                        break;
                    }
                    if cand_set.contains(&n) && blob.insert(n) {
                        frontier.push(n);
                    }
                }
            }
            // A zone of one or two cells is not weather, it is a stain — and
            // a cell hemmed in by a doorway, a window and the lamp above it
            // can grow no further at all. Thin zones are dropped, so every
            // faded cell stands in a patch.
            if blob.len() >= 3 {
                bleach.extend(blob);
            }
        }
    }
    for p in plan.blocks.iter_mut() {
        if p.block == wall && bleach.contains(&(p.x, p.y, p.z)) {
            p.block = chalk;
        }
    }
}

/// Boards heave out of the boardwalk where the ground under them has moved:
/// thin planks standing a hair proud of the walk, never in the doorway's
/// path and never on top of a barrel.
fn heaved_boards(plan: &mut TownPlan, rng: &mut Rng) {
    let plank = block_id("plank");
    let n = 2 + rng.below(2);
    let mut laid = 0;
    for _ in 0..n * 3 {
        if laid >= n {
            break;
        }
        let west = rng.below(2) == 0;
        let x = if west { 30.5f32 } else { 37.5 };
        let z = WALK_Z0 as f32 + 1.0 + rng.unit() * (WALK_Z1 - WALK_Z0 - 2) as f32;
        let clear = plan.boxes.iter().all(|bx| {
            (bx.centre[0] - x).abs() > 1.2
                || bx.centre[1] >= TOWN_GROUND as f32 + 3.0
                || (z + 0.6 < bx.centre[2] - bx.size[2] * 0.5 - 0.15)
                || (z - 0.6 > bx.centre[2] + bx.size[2] * 0.5 + 0.15)
        });
        if !clear {
            continue;
        }
        plan.boxes.push(DetailBox {
            centre: [x, TOWN_GROUND as f32 + 1.03, z],
            size: [0.9, 0.06, 0.24],
            material: plank,
            rotation: 0,
        });
        laid += 1;
    }
}
