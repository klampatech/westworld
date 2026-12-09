//! The street's shadow decomposition, measured at the mesher's own
//! granularity — the cell-level half of D104's measurement.
//!
//! `tests/street_attribution.rs` decomposes the street *frame* by ablating
//! object classes out of the software renderer. This decomposes the street
//! *road* at the cells: every road cell's four top-face corners, ray-traced
//! toward the sun with the mesher's own shadow ray, and every shadowed corner
//! attributed to the box or block that blocked it. The frame's plum is not all
//! road — the wagon's own faces, the boardwalks and the facades read plum too
//! — so the road's share is measured here, where the cause can be named.
//!
//! This lives in `tests/`, not in the mesh module's unit tests, because the
//! `no-offline` proof keeps the client's `src` free of the world generator
//! (D13: the world lives on the server, the client is a view). The town is
//! built here, and the mesher's shadow ray is reached through its public
//! surface — `pad`, `corner_point`, `FACES` and `Padded::sunlit_blocker` — so
//! the measurement reads the geometry the player is actually shown.

use std::collections::BTreeMap;

use westworld_client::mesh::{corner_point, pad, Sun, FACES};
use westworld_client::world::ChunkStore;
use westworld_core::{DetailBox, DEFAULT_SEED};
use westworld_world::town::{POLE_X, STREET_X0, STREET_X1, TOWN_GROUND};
use westworld_world::World;

/// Name the caster of one shadowed road corner: the detail box whose AABB
/// holds the blocking cell, classified by where it stands, or the block
/// itself when no box is there.
fn name_blocker(cell: [i32; 3], boxes: &[DetailBox]) -> &'static str {
    let ground = TOWN_GROUND as f32;
    for b in boxes {
        let (ex, ez) = if matches!(b.rotation % 4, 1 | 3) {
            (b.size[2], b.size[0])
        } else {
            (b.size[0], b.size[2])
        };
        let lo = [
            b.centre[0] - ex * 0.5,
            b.centre[1] - b.size[1] * 0.5,
            b.centre[2] - ez * 0.5,
        ];
        let hi = [
            b.centre[0] + ex * 0.5,
            b.centre[1] + b.size[1] * 0.5,
            b.centre[2] + ez * 0.5,
        ];
        if (0..3).all(|a| lo[a] < cell[a] as f32 + 1.0 && hi[a] > cell[a] as f32) {
            let c = b.centre;
            if (c[0] - POLE_X).abs() < 0.6 && c[1] > ground + 2.0 {
                return "pole";
            }
            if c[0] > 36.3 && c[0] < 38.7 && c[2] > 52.5 && c[2] < 59.5 && c[1] < ground + 4.0 {
                return "wagon";
            }
            if c[0] > 38.4 && c[0] < 39.6 && c[2] > 52.4 && c[2] < 54.2 && c[1] < ground + 4.0 {
                return "cargo";
            }
            if c[2] > 88.0 {
                return "tower";
            }
            if c[1] < ground + 4.0 {
                return "prop";
            }
            return "building-box";
        }
    }
    if cell[0] < STREET_X0 {
        "block-west"
    } else if cell[0] > STREET_X1 {
        "block-east"
    } else {
        "block-terrain"
    }
}

#[test]
fn the_street_road_decomposes_its_shadow_by_caster() {
    let mut world = World::new(DEFAULT_SEED);
    let mut store = ChunkStore::new();
    let mut boxes: Vec<DetailBox> = Vec::new();
    for cz in 0..=6i32 {
        for cx in 1..=3i32 {
            let chunk = world.chunk(cx, cz);
            boxes.extend(chunk.boxes.iter().cloned());
            store.insert((*chunk).clone());
        }
    }
    let sun = Sun::default();
    // Two padded regions cover the street. The margin runs *toward the
    // sun* (the sun is west and north of the town, so a region pads 41
    // blocks west and north): chunk (2,0) pads to z -1..57 and chunk (2,3)
    // pads to z 47..105, together covering the street's z 12..90 with an
    // overlap at 47..57, and both pad west to x -9, so every road cell's
    // shadow ray reads the whole town. (Reading the margin the wrong way
    // round once measured the wagon's cells as open air: a region that
    // does not hold a chunk reads as sky, and a shadow ray through sky
    // comes back lit.)
    let pad_s = pad(&store, 2, 0, &sun);
    let pad_n = pad(&store, 2, 3, &sun);
    let top = FACES[0];

    let mut lit = 0usize;
    let mut shaded = 0usize;
    let mut causes: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut visible_causes: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut shaded_cells = 0usize;
    // Where a building's shadow lands across the road's width. The kerb-touch
    // (D94/D103) says every west-row shadow's edge is the west kerb, and D105
    // says the shadow is the box's own AABB, not its bounding cells: a
    // building's shadow may touch the kerb cell, but must never reach the
    // over-cast cell beyond it, and never rake across the road. Anything
    // past the kerb-touch is the wedge returning.
    let mut building_x_hist: BTreeMap<i32, usize> = BTreeMap::new();
    for x in STREET_X0..=STREET_X1 {
        for z in 12..=90i32 {
            let padded = if z <= 52 { &pad_s } else { &pad_n };
            let mut cell_shaded = false;
            for (cu, cv) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                let origin = corner_point([x, TOWN_GROUND, z], &top, cu, cv);
                let blocker = match padded.sunlit_blocker(origin, &sun, None) {
                    None => {
                        lit += 1;
                        continue;
                    }
                    Some(b) => b,
                };
                shaded += 1;
                cell_shaded = true;
                let cause = name_blocker(blocker, &boxes);
                *causes.entry(cause).or_default() += 1;
                if z >= 50 {
                    *visible_causes.entry(cause).or_default() += 1;
                }
                if matches!(cause, "building-box" | "block-west") {
                    *building_x_hist.entry(x).or_default() += 1;
                }
            }
            if cell_shaded {
                shaded_cells += 1;
            }
        }
    }

    let total = lit + shaded;
    let cells = (STREET_X1 - STREET_X0 + 1) * 79;
    println!(
        "road corners: {total}, lit {lit}, shaded {shaded} ({:.1}%)",
        shaded as f32 / total as f32 * 100.0
    );
    println!("causes (whole street): {causes:?}");
    let vis_total: usize = visible_causes.values().sum();
    println!("causes (z>=50, what the frame shows): {visible_causes:?} of {vis_total}");
    println!("shaded road cells: {shaded_cells} of {cells}");
    println!("building shadow by road cell x: {building_x_hist:?}");

    // The kerb-touch holds at the mesher's own granularity, not just in D94's
    // arithmetic. The analytic edge is the west kerb (32.4): the ray from a
    // corner past it clears the row's cornice and lands in the sun. Before
    // D105 the mesher's voxel grid over-cast the cornice by exactly one cell —
    // the rasteriser marks every cell a box's AABB touches, so the shadow
    // reached the kerb cell (32) and one beyond it (33). D105 tests the ray
    // against the boxes' own AABBs, so the over-cast is gone and the shadow
    // touches the kerb cell and stops. What must never come back is the wedge:
    // D94's rake laid shadow across cells 32–35, a quarter of the road in plum.
    let deepest = building_x_hist.keys().max().copied().unwrap_or(STREET_X0);
    assert!(
        deepest <= STREET_X0,
        "a building's shadow reaches road cell {deepest} (kerb is {STREET_X0}) — \
         the over-cast is back; the kerb-touch (D94/D103) plus the precise \
         shadow (D105) has broken"
    );
    // And the road stays mostly sunlit. The shadowed share is the pole bands
    // (the concept's signature), the kerb-touch strip, and the footprints of
    // the objects that stand on the road (the wagon, the tower) — a raking
    // band, never a trench.
    assert!(
        shaded as f32 / total as f32 <= 0.30,
        "the road's shadowed corners are {:.1}% — the wedge is back",
        shaded as f32 / total as f32 * 100.0
    );
}
