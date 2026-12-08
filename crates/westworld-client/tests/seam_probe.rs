//! A diagnostic probe for the graphics loop's chunk-border question: mesh the
//! country chunks around a chunk corner and dump the **up-facing** quads in a
//! window that straddles the border, with their merge extent, atlas tile and
//! vertex light channels — so a large dark region measured in a top-down
//! picture can be attributed to the mesher's light (a seam), its tile choice
//! (albedo variants), or exonerated as terrain material.
//!
//! The seam question: the mesher pads a chunk by the sun's reach (40 blocks,
//! more than two chunks), so the light field is only continuous across a
//! chunk border if the store holds every chunk the padding reads. A systematic
//! jump in `sun`/`shadow` across the border at the same world position would
//! be a seam; per-block tile variation is D95's weathering, wanted.
//!
//! It is `#[ignore]`d because it is a tool, not a gate.
//!
//! Run with:
//!   cargo test -p westworld-client --test seam_probe -- --ignored --nocapture

use std::collections::BTreeMap;

use westworld_client::mesh::{mesh_chunk, Sun, VERTEX_FLOATS};
use westworld_client::world::ChunkStore;
use westworld_core::atlas::AtlasManifest;
use westworld_world::World;

/// One up-facing quad in the window: its height, its x extent, its sun and
/// shadow channels (uniform over the quad), its atlas tile, and whether the
/// light channels are uniform across it.
#[derive(Clone, Debug)]
struct UpQuad {
    y: f32,
    x0: f32,
    x1: f32,
    sun: f32,
    shadow: f32,
    tile: (f32, f32),
    uniform: bool,
}

#[test]
#[ignore]
fn seam_probe() {
    let json = include_str!("../../../assets/textures/atlas.json");
    let atlas: AtlasManifest = serde_json::from_str(json).unwrap();
    let mut world = World::new(westworld_core::DEFAULT_SEED);

    // The camera in the top-down shot stands at (24, 30); the chunk corner is
    // (32, 32). Fill the store wide enough that every padding read lands.
    let mut store = ChunkStore::new();
    for cx in 0..=6 {
        for cz in 0..=6 {
            let chunk = world.chunk(cx, cz);
            store.insert((*chunk).clone());
        }
    }

    let sun = Sun::default();
    // The window straddles both borders: x in 26..38 (border x=32), z in
    // 24..36 (border z=32).
    let (wx0, wx1, wz0, wz1) = (26.0f32, 38.0f32, 24.0f32, 36.0f32);
    let mut quads: Vec<UpQuad> = Vec::new();
    for (cx, cz) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
        let mesh = mesh_chunk(&store, cx, cz, &atlas, &sun);
        for q in 0..mesh.quads() {
            let idx = &mesh.indices[q * 6..q * 6 + 6];
            let verts: Vec<&[f32]> = idx
                .iter()
                .map(|&v| {
                    &mesh.vertices[v as usize * VERTEX_FLOATS..(v as usize + 1) * VERTEX_FLOATS]
                })
                .collect();
            // Up-facing: all four vertices share the same world y.
            let ys: Vec<f32> = verts.iter().map(|d| d[1]).collect();
            if !ys.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-3) {
                continue;
            }
            let xs: Vec<f32> = verts.iter().map(|d| d[0]).collect();
            let zs: Vec<f32> = verts.iter().map(|d| d[2]).collect();
            let (x0, x1) = (
                xs.iter().cloned().fold(f32::MAX, f32::min),
                xs.iter().cloned().fold(f32::MIN, f32::max),
            );
            let (z0, z1) = (
                zs.iter().cloned().fold(f32::MAX, f32::min),
                zs.iter().cloned().fold(f32::MIN, f32::max),
            );
            if x1 < wx0 || x0 > wx1 || z1 < wz0 || z0 > wz1 {
                continue;
            }
            let uniform = verts.windows(2).all(|w| {
                (w[0][7] - w[1][7]).abs() < 1e-4
                    && (w[0][8] - w[1][8]).abs() < 1e-4
                    && (w[0][9] - w[1][9]).abs() < 1e-4
                    && (w[0][10] - w[1][10]).abs() < 1e-4
            });
            quads.push(UpQuad {
                y: ys[0],
                x0,
                x1,
                sun: verts[0][7],
                shadow: verts[0][9],
                tile: (verts[0][5], verts[0][6]),
                uniform,
            });
        }
    }
    quads.sort_by(|a, b| {
        a.y.partial_cmp(&b.y)
            .unwrap()
            .then(a.x0.partial_cmp(&b.x0).unwrap())
    });

    println!(
        "UP QUADS in window x[{}..{}] z[{}..{}]: {}",
        wx0,
        wx1,
        wz0,
        wz1,
        quads.len()
    );

    // 1. Tile and shadow population: how much per-block variant variation is
    //    there, and is any of it cast shadow?
    let mut hist: BTreeMap<(i32, i32, bool), usize> = BTreeMap::new();
    for u in &quads {
        let key = (u.shadow as i32, u.tile.0 as i32, u.uniform);
        *hist.entry(key).or_default() += 1;
    }
    println!("(shadow, tileU, uniform) histogram:");
    for (k, n) in &hist {
        println!("  sh={} tileU={} uniform={} n={}", k.0, k.1, k.2, n);
    }

    // 2. The border itself: quads ending exactly at x=32 paired with quads
    //    starting exactly at x=32 at the same height — is the light the same?
    let mut left: BTreeMap<(i32, i32), (f32, f32)> = BTreeMap::new();
    let mut right: BTreeMap<(i32, i32), (f32, f32)> = BTreeMap::new();
    for u in &quads {
        if !u.uniform {
            continue;
        }
        let key = (u.shadow as i32, u.y as i32);
        if (u.x1 - 32.0).abs() < 1e-3 {
            left.entry(key).or_insert((u.sun, u.tile.0));
        }
        if (u.x0 - 32.0).abs() < 1e-3 {
            right.entry(key).or_insert((u.sun, u.tile.0));
        }
    }
    let mut worst = 0.0f32;
    let mut paired = 0;
    for (k, &(ls, lt)) in &left {
        if let Some(&(rs, rt)) = right.get(k) {
            let d = (ls - rs).abs();
            worst = worst.max(d);
            paired += 1;
            if d > 0.02 {
                println!(
                    "  JUMP at shadow {} y {}: sun {:.3} -> {:.3} (tileU {:.0} -> {:.0})",
                    k.0, k.1, ls, rs, lt, rt
                );
            }
        }
    }
    println!(
        "BORDER x=32: {} paired columns, worst sun jump {:.4}",
        paired, worst
    );

    // 3. A height row, printed: the light and tile run across the border.
    let mut heights: Vec<f32> = quads.iter().map(|u| u.y).collect();
    heights.sort_by(|a, b| b.partial_cmp(a).unwrap());
    heights.dedup();
    for &y in heights.iter().take(4) {
        let mut row: Vec<&UpQuad> = quads.iter().filter(|u| (u.y - y).abs() < 1e-3).collect();
        row.sort_by(|a, b| a.x0.partial_cmp(&b.x0).unwrap());
        let s: String = row
            .iter()
            .map(|u| {
                format!(
                    "[{:.0}..{:.0} sh {:.2} tile {:.0}]",
                    u.x0, u.x1, u.shadow, u.tile.0
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        println!("  y={y:.1}: {s}");
    }
}
