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

use westworld_core::{block_id, DetailBox};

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
